use crate::models::{OutputFormat, ScanResults};
use crate::report::ReportGenerator;
use std::error::Error;
use std::io::Write;
use tabwriter::TabWriter;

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
            if result.detections.is_empty() {
                // Skip printing for files without any detections
                continue;
            }
            output.push_str(&format!("  {}\t", result.file_path,));
            if result.error_message.is_some() {
                output.push_str(&format!("{}\n", result.error_message.clone().unwrap()));
            } else {
                output.push_str(
                    &result
                        .detections
                        .iter()
                        .map(|det| format!("{}: {}", det.detector, det.message))
                        .collect::<Vec<String>>()
                        .join("\n\t"),
                );
                output.push_str("\n");
            }
        }

        let mut tw = TabWriter::new(vec![]);
        tw.write_all(output.as_bytes()).unwrap();
        let report = String::from_utf8(tw.into_inner().unwrap()).unwrap();

        Ok(report)
    }

    fn format_type(&self) -> OutputFormat {
        OutputFormat::Stdout
    }
}
