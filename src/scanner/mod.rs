use std::error::Error;
use std::time::Instant;
use std::sync::{Arc, Mutex};
use std::path::Path;

use crate::models::{ScannerConfig, ScanResults, ScanResult, DetectionContext};
use crate::detector::Detector;
use crate::fs::FileSystemInterface;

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
        fs_interface: Box<dyn FileSystemInterface>
    ) -> Self {
        Self {
            detectors,
            fs_interface,
        }
    }

    /// Process a single file with all registered detectors
    fn process_file(&self, file_path: &Path) -> Result<ScanResult, Box<dyn Error>> {
        // To be implemented
        let file_type = self.fs_interface.get_file_extension(file_path)
            .unwrap_or_else(|| "unknown".to_string());
        
        let _content = self.fs_interface.read_file(file_path)?;
        
        let _context = DetectionContext {
            file_path: file_path.to_path_buf(),
            file_type: file_type.clone(),
        };
        
        let scan_result = ScanResult {
            file_path: file_path.to_string_lossy().to_string(),
            license_matches: vec![],
            file_type,
            error_message: None,
        };
        
        Ok(scan_result)
    }
}

impl Scanner for ScannerCore {
    fn scan(&self, config: &ScannerConfig) -> Result<ScanResults, Box<dyn Error>> {
        let start_time = Instant::now();
        
        let files = self.fs_interface.get_files_to_scan(&config.path, &config.extensions)?;
        
        let results: Arc<Mutex<Vec<ScanResult>>> = Arc::new(Mutex::new(Vec::new()));
        let errors: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        
        // To be implemented: process files in parallel using a thread pool
        
        let scan_duration = start_time.elapsed().as_secs_f64();
        
        Ok(ScanResults {
            results: vec![],
            total_files_scanned: files.len(),
            total_licenses_found: 0,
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