use crate::models::{OutputFormat, ScanResults};
use crate::report::ReportGenerator;
use std::error::Error;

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
        let mut output = format!(
            "Scan Results\n------------\n\
            Files scanned:\t{}\n\
            Detections:\t{}\n\
            Scan duration:\t{:.2} seconds\n\
            ------------\n\
            Files:\n",
            results.total_files_scanned,
            results.total_licenses_found,
            results.scan_duration_seconds,
        );

        for result in &results.results {
            output.push_str(&format!("  {}\t", result.file_path,));
            if result.error_message.is_some() {
                output.push_str(&format!("{}\n", result.error_message.clone().unwrap()));
            } else {
                output.push_str(
                    &result
                        .detections
                        .iter()
                        .map(|det| format!("{} ({})", det.message, det.detector))
                        .collect::<Vec<String>>()
                        .join("\n\t"),
                );
                output.push_str("\n");
            }
        }

        Ok(output)
    }

    fn format_type(&self) -> OutputFormat {
        OutputFormat::Stdout
    }
}
