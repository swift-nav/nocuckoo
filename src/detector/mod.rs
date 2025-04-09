//! Detector Module
//!
//! This module provides functionality for detecting licenses, copyright notices, and
//! other relevant information source code files.
//!
//! Each detector implements the `Detector` trait which provides a common interface
//! for all detection mechanisms.

mod copyright_detector;
mod license_detector;

use crate::models::{DetectionContext, DetectionResult};
use std::error::Error;

pub use copyright_detector::CopyrightDetector;
pub use license_detector::LicenseDetector;

/// The Detector trait is implemented by components that can detect license information
/// or other relevant patterns in source code files.
pub trait Detector: Send + Sync {
    /// Attempts to detect license information in the provided content
    fn detect(
        &self,
        content: &str,
        context: &DetectionContext,
    ) -> Result<Option<Vec<DetectionResult>>, Box<dyn Error>>;

    /// Gets the name of this detector
    fn name(&self) -> String;

    /// Gets a description of this detector
    fn description(&self) -> String;
}
