use std::error::Error;
use crate::detector::{Detector, LicenseDatabase};
use crate::models::{DetectionContext, DetectionResult};

/// Implementation of Detector that searches for license information
pub struct LicenseDetector {
    license_db: LicenseDatabase,
}

impl LicenseDetector {
    pub fn new() -> Self {
        Self {
            license_db: LicenseDatabase::new(),
        }
    }
}

impl Detector for LicenseDetector {
    fn detect(&self, _content: &str, _context: &DetectionContext) -> Result<DetectionResult, Box<dyn Error>> {
        // To be implemented
        Ok(DetectionResult {
            license_matches: Vec::new(),
            errors: Vec::new(),
        })
    }
    
    fn name(&self) -> String {
        "License Detector".to_string()
    }
    
    fn description(&self) -> String {
        "Detects software licenses in source code files".to_string()
    }
}