//! Standard output report generator
//!
//! This module contains the implementation of the standard output report generator,
//! which formats license scan results as terminal-friendly text output. The report includes:
//!
//! - A summary section with overall scan statistics
//! - A list of non-compliant files with their detections
//! - Properly aligned text using tab formatting for improved readability
//!
//! The generated text is formatted for display in terminals and command-line interfaces,
//! with special attention to alignment and readability.

use crate::models::{OutputFormat, ScanResults};
use crate::report::ReportGenerator;
use std::error::Error;
use std::io::Write;
use tabwriter::TabWriter;

/// Report generator that formats scan results for terminal output
pub struct StdoutReportGenerator {}

impl StdoutReportGenerator {
    pub fn new() -> Self {
        Self {}
    }
}

impl ReportGenerator for StdoutReportGenerator {
    fn generate(&self, results: &ScanResults) -> Result<String, Box<dyn Error>> {
        let num_whitelisted_detections = results
            .results
            .iter()
            .flat_map(|result| result.detections.iter().filter(|det| det.whitelisted))
            .count();
        let mut output = format!(
            "Scan Results\n------------\n\
            Path:\t{}\n\
            Timestamp:\t{}\n\
            Files scanned:\t{}\n\
            Detections:\t{} ({} whitelisted)\n\
            Scan duration:\t{:.2} seconds\n\
            Whitelist:\t{}\n\
            Non-compliant files:\t{}\n\
            ------------\n\
            Files:\n",
            results.path,
            results.timestamp.to_rfc2822(),
            results.total_files_scanned,
            results.total_detections,
            num_whitelisted_detections,
            results.scan_duration_seconds,
            results.whitelist.join(", "),
            results.noncompliant_files,
        );

        for result in &results.results {
            if result.detections.is_empty() || result.detections.iter().all(|det| det.whitelisted) {
                // Skip printing for files without any detections or if all detections are whitelisted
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
                        .filter(|det| {
                            // Filter out whitelisted detections
                            !det.whitelisted
                        })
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
