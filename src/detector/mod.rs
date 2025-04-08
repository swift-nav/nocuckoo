mod license_detector;
mod copyright_detector;

use std::error::Error;
use crate::models::{DetectionContext, DetectionResult};

pub use license_detector::LicenseDetector;
pub use copyright_detector::CopyrightDetector;

/// The Detector trait is implemented by components that can detect license information
/// or other relevant patterns in source code files.
pub trait Detector: Send + Sync {
    /// Attempts to detect license information in the provided content
    fn detect(&self, content: &str, context: &DetectionContext) -> Result<DetectionResult, Box<dyn Error>>;
    
    /// Gets the name of this detector
    fn name(&self) -> String;
    
    /// Gets a description of this detector
    fn description(&self) -> String;
}

/// The LicenseDatabase provides access to license patterns and information
pub struct LicenseDatabase {
    // To be implemented
}

impl LicenseDatabase {
    pub fn new() -> Self {
        Self {}
    }
    
    pub fn find_match(&self, _text: &str) -> Option<crate::models::License> {
        // To be implemented
        None
    }
    
    pub fn get_all_licenses(&self) -> Vec<crate::models::License> {
        // To be implemented
        Vec::new()
    }
}