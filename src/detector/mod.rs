//! Detector Module
//!
//! This module provides functionality for detecting licenses, copyright notices, and
//! other relevant information source code files.
//!
//! Each detector implements the `Detector` trait which provides a common interface
//! for all detection mechanisms.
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
    ) -> Result<Vec<DetectionResult>, Box<dyn Error>>;

    /// Gets the name of this detector
    fn name(&self) -> String;

    /// Gets a description of this detector
    fn description(&self) -> String;
}
