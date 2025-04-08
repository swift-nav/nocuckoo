use std::error::Error;
use crate::models::{OutputFormat, ScanResults};
use crate::report::ReportGenerator;

/// Report generator that formats scan results for terminal output
pub struct StdoutReportGenerator;

impl StdoutReportGenerator {
    pub fn new() -> Self {
        Self {}
    }
}

impl ReportGenerator for StdoutReportGenerator {
    fn generate(&self, results: &ScanResults) -> Result<String, Box<dyn Error>> {
        // To be implemented: format results for terminal output
        let output = format!(
            "Scan Results\n------------\n\
            Files scanned: {}\n\
            Licenses found: {}\n\
            Scan duration: {:.2} seconds\n",
            results.total_files_scanned,
            results.total_licenses_found,
            results.scan_duration_seconds
        );
        
        Ok(output)
    }
    
    fn format_type(&self) -> OutputFormat {
        OutputFormat::Stdout
    }
}