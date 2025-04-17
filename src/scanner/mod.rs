//! Scanner module
//!
//! This module provides the core scanning functionality for detecting licenses in files.
//! It includes:
//!
//! - The `Scanner` trait defining the interface for license scanning
//! - The `ScannerCore` implementation which orchestrates the scanning process
//! - Parallel file processing using a thread pool for improved performance
//! - A `DetectorRegistry` for managing detector implementations
//!
//! The scanner handles traversing the file system, applying detectors to file content,
//! and aggregating results into a comprehensive scan report.
//!
//! Copyright (C) 2025 Swift Navigation Inc.
//! Contact: Swift Navigation <dev@swiftnav.com>
//!
//! This source is subject to the license found in the file 'LICENSE' which must
//! be be distributed together with this source. All other rights reserved.
//!
//! THIS CODE AND INFORMATION IS PROVIDED "AS IS" WITHOUT WARRANTY OF ANY KIND,
//! EITHER EXPRESSED OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE IMPLIED
//! WARRANTIES OF MERCHANTABILITY AND/OR FITNESS FOR A PARTICULAR PURPOSE.

use std::error::Error;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use crate::detector::Detector;
use crate::fs::FileSystemInterface;
use crate::models::{DetectionContext, ScanResult, ScanResults, ScannerConfig};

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
    fn process_file(&self, file_path: &Path) -> ScanResult {
        let file_type = self
            .fs_interface
            .get_file_extension(file_path)
            .unwrap_or_else(|| "unknown".to_string());

        // Read file content
        match self.fs_interface.read_file_header(file_path) {
            Ok(content) => {
                // Initialize the scan result with file info
                let mut scan_result = ScanResult {
                    file_path: file_path.to_string_lossy().to_string(),
                    detections: vec![],
                    file_type,
                    error_message: None,
                };
                // Check if the file is empty
                if !content.is_empty() {
                    let context = DetectionContext {
                        file_path: file_path.to_path_buf(),
                    };

                    // Process the file with all detectors
                    for detector in &self.detectors {
                        // Try to detect licenses with this detector
                        match detector.detect(&content, &context) {
                            Ok(detection_result) => {
                                scan_result.detections.extend(detection_result);
                            }
                            Err(e) => {
                                scan_result.error_message = Some(format!("Detector error: {}", e));
                            }
                        }
                    }
                }
                scan_result
            }
            Err(e) => ScanResult {
                file_path: file_path.to_string_lossy().to_string(),
                detections: vec![],
                file_type,
                error_message: Some(format!("Error reading file: {}", e)),
            },
        }
    }
}

impl Scanner for ScannerCore {
    fn scan(&self, config: &ScannerConfig) -> Result<ScanResults, Box<dyn Error>> {
        let start_time = Instant::now();

        // Collect files from all provided paths with proper error handling
        let files: Result<Vec<std::path::PathBuf>, Box<dyn Error>> =
            config.paths.iter().try_fold(Vec::new(), |mut acc, path| {
                // Get files for this path and handle potential errors
                let path_files = self.fs_interface.get_files_to_scan(
                    path,
                    &config.extensions,
                    config.ignores.clone(),
                )?;
                acc.extend(path_files);
                Ok(acc)
            });

        // Unwrap the result or return the error
        let files = files?;

        let results: Arc<Mutex<Vec<ScanResult>>> = Arc::new(Mutex::new(Vec::new()));

        // Determine the number of threads to use
        let num_threads = std::thread::available_parallelism()
            .map(|p| p.get())
            .unwrap_or(8);

        // Create a thread pool
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(num_threads)
            .build()
            .map_err(|e| Box::new(e) as Box<dyn Error>)?;

        // Process files in parallel using the thread pool
        pool.install(|| {
            use rayon::prelude::*;

            files.par_iter().for_each(|file_path| {
                // Add the result to the collected results
                let mut results_guard = results.lock().unwrap();
                let mut scan_result = self.process_file(file_path);

                // Strip the base paths from the file path
                for base in &config.paths {
                    if let Ok(relative) = file_path.strip_prefix(base) {
                        scan_result.file_path = relative.to_string_lossy().into_owned();
                        break;
                    }
                }

                results_guard.push(scan_result);
            });
        });

        // Collect all results
        let all_results = results.lock().unwrap().clone();

        // Count total licenses found
        let total_detections = all_results
            .iter()
            .map(|result| result.detections.len())
            .sum();

        let noncompliant_files = all_results
            .iter()
            .filter(|result| result.detections.iter().any(|det| !det.whitelisted))
            .count();

        let scan_duration = start_time.elapsed().as_secs_f64();

        Ok(ScanResults {
            path: config
                .paths
                .iter()
                .map(|p| p.to_string_lossy().to_string())
                .collect::<Vec<String>>()
                .join(", "),
            timestamp: chrono::Utc::now(),
            results: all_results,
            total_files_scanned: files.len(),
            total_detections,
            scan_duration_seconds: scan_duration,
            whitelist: config.whitelist.clone(),
            noncompliant_files,
        })
    }
}

/// Detector registry for managing detector implementations
pub struct DetectorRegistry {
    pub detectors: Vec<Box<dyn Detector>>,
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
}

impl Default for DetectorRegistry {
    fn default() -> Self {
        Self::new()
    }
}
