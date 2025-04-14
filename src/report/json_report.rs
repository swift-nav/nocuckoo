//! JSON report generator
//!
//! This module provides a report generator that formats scan results as JSON.
//! It is agnostic to the actual scan results passed to it and will serialize
//! the results into a JSON string. The generated JSON is pretty-printed for
//! readability.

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
