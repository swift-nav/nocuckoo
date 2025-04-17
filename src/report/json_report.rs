//! JSON report generator
//!
//! This module provides a report generator that formats scan results as JSON.
//! It is agnostic to the actual scan results passed to it and will serialize
//! the results into a JSON string. The generated JSON is pretty-printed for
//! readability.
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

use crate::models::{OutputFormat, ScanResults};
use crate::report::ReportGenerator;
use serde_json;
use std::error::Error;

/// Report generator that formats scan results as JSON
pub struct JsonReportGenerator;

impl JsonReportGenerator {
    pub fn new() -> Self {
        Self {}
    }
}

impl Default for JsonReportGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl ReportGenerator for JsonReportGenerator {
    fn generate(&self, results: &ScanResults) -> Result<String, Box<dyn Error>> {
        // Serialize the results to JSON
        let json = serde_json::to_string_pretty(results)?;
        Ok(json)
    }

    fn format_type(&self) -> OutputFormat {
        OutputFormat::Json
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{DetectionResult, ScanResult};

    #[test]
    fn test_format_type() {
        let generator = JsonReportGenerator::new();
        assert_eq!(generator.format_type(), OutputFormat::Json);
    }

    #[test]
    fn test_generate_json() {
        let generator = JsonReportGenerator::new();
        let dummy_results = ScanResults {
            path: "mock/path".to_string(),
            timestamp: chrono::Utc::now(),
            total_files_scanned: 1,
            total_detections: 1,
            scan_duration_seconds: 0.5,
            whitelist: vec!["mock_whitelist".to_string()],
            noncompliant_files: 0,
            results: vec![ScanResult {
                file_path: "mock/file/path".to_string(),
                detections: vec![DetectionResult {
                    message: "mock_message".to_string(),
                    detector: "mock_detector".to_string(),
                    whitelisted: false,
                }],
                file_type: "mock_type".to_string(),
                error_message: None,
            }],
        };
        let json_output = generator.generate(&dummy_results).unwrap();
        assert!(json_output.contains("mock/file/path"));
        assert!(json_output.contains("mock/path"));
        assert!(json_output.contains("mock_message"));
    }
}
