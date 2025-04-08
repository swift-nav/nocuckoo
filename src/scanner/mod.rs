use std::error::Error;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use crate::detector::Detector;
use crate::fs::FileSystemInterface;
use crate::models::{DetectionContext, DetectionResult, ScanResult, ScanResults, ScannerConfig};

/// The Scanner trait defines the interface for the scanning orchestrator
pub trait Scanner {
    /// Performs a scan based on the provided configuration
    fn scan(&self, config: &ScannerConfig) -> Result<ScanResults, Box<dyn Error>>;
}

/// Default implementation of the Scanner trait
pub struct ScannerCore {
    detectors: Vec<Box<dyn Detector>>,
    fs_interface: Box<dyn FileSystemInterface>,
}

impl ScannerCore {
    pub fn new(
        detectors: Vec<Box<dyn Detector>>,
        fs_interface: Box<dyn FileSystemInterface>,
    ) -> Self {
        Self {
            detectors,
            fs_interface,
        }
    }

    /// Process a single file with all registered detectors
    fn process_file(&self, file_path: &Path) -> Result<ScanResult, Box<dyn Error>> {
        // To be implemented
        let file_type = self
            .fs_interface
            .get_file_extension(file_path)
            .unwrap_or_else(|| "unknown".to_string());

        let _content = self.fs_interface.read_file_header(file_path)?;

        let _context = DetectionContext {
            file_path: file_path.to_path_buf(),
        };

        let scan_result = ScanResult {
            file_path: file_path.to_string_lossy().to_string(),
            detections: vec![],
            file_type,
            error_message: None,
        };

        Ok(scan_result)
    }
}

impl Scanner for ScannerCore {
    fn scan(&self, config: &ScannerConfig) -> Result<ScanResults, Box<dyn Error>> {
        let start_time = Instant::now();

        let files = self
            .fs_interface
            .get_files_to_scan(&config.path, &config.extensions)?;

        let results: Arc<Mutex<Vec<ScanResult>>> = Arc::new(Mutex::new(Vec::new()));
        let errors: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));

        // Determine the number of threads to use
        let num_threads = config.thread_count.unwrap_or_else(|| {
            std::thread::available_parallelism()
                .map(|p| p.get())
                .unwrap_or(4)
        });

        // Create a thread pool
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(num_threads)
            .build()
            .map_err(|e| Box::new(e) as Box<dyn Error>)?;

        // Process files in parallel using the thread pool
        pool.install(|| {
            use rayon::prelude::*;

            files.par_iter().for_each(|file_path| {
                match self.process_file(file_path) {
                    Ok(mut result) => {
                        // Process the file with all detectors
                        for detector in &self.detectors {
                            match self.fs_interface.read_file_header(file_path) {
                                Ok(content) => {
                                    let context = DetectionContext {
                                        file_path: file_path.to_path_buf(),
                                    };

                                    // Try to detect licenses with this detector
                                    match detector.detect(&content, &context) {
                                        Ok(Some(detection_result)) => {
                                            result.detections.push(detection_result);
                                        }
                                        Ok(None) => (), // No detection, continue
                                        Err(e) => {
                                            let mut errors_guard = errors.lock().unwrap();
                                            errors_guard.push(format!(
                                                "Error detecting license in {}: {}",
                                                file_path.display(),
                                                e
                                            ));
                                        }
                                    }
                                }
                                Err(e) => {
                                    let mut errors_guard = errors.lock().unwrap();
                                    errors_guard.push(format!(
                                        "Error reading file {}: {}",
                                        file_path.display(),
                                        e
                                    ));
                                }
                            }
                        }

                        // Add the result to the collected results
                        let mut results_guard = results.lock().unwrap();
                        results_guard.push(result);
                    }
                    Err(e) => {
                        let mut errors_guard = errors.lock().unwrap();
                        errors_guard.push(format!(
                            "Error processing file {}: {}",
                            file_path.display(),
                            e
                        ));
                    }
                }
            });
        });

        // Collect all results
        let all_results = results.lock().unwrap().clone();

        // Count total licenses found
        let total_licenses_found = all_results
            .iter()
            .map(|result| result.detections.len())
            .sum();

        let scan_duration = start_time.elapsed().as_secs_f64();

        Ok(ScanResults {
            results: all_results,
            total_files_scanned: files.len(),
            total_licenses_found,
            scan_duration_seconds: scan_duration,
        })
    }
}

/// Detector registry for managing detector implementations
pub struct DetectorRegistry {
    detectors: Vec<Box<dyn Detector>>,
}

impl DetectorRegistry {
    pub fn new() -> Self {
        Self {
            detectors: Vec::new(),
        }
    }

    pub fn register(&mut self, detector: Box<dyn Detector>) {
        self.detectors.push(detector);
    }

    pub fn get_detectors(&self) -> Vec<&dyn Detector> {
        self.detectors.iter().map(AsRef::as_ref).collect()
    }
}
