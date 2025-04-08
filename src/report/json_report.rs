use std::error::Error;
use serde_json;
use crate::models::{OutputFormat, ScanResults};
use crate::report::ReportGenerator;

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