//! HTML report generator
//!
//! This module contains the implementation of the HTML report generator,
//! which formats license scan results as a standalone HTML document with
//! styling. The HTML report includes:
//!
//! - A summary section with overall scan statistics
//! - A table of non-compliant files with their detections
//! - Styled output for improved readability
//!
//! The generated HTML is completely self-contained with inline CSS
//! and can be viewed in any modern web browser.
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
use std::error::Error;

/// Report generator that formats scan results as HTML
pub struct HtmlReportGenerator;

impl HtmlReportGenerator {
    pub fn new() -> Self {
        Self {}
    }
}

impl Default for HtmlReportGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl ReportGenerator for HtmlReportGenerator {
    fn generate(&self, results: &ScanResults) -> Result<String, Box<dyn Error>> {
        // Count whitelisted detections for the summary
        let num_whitelisted_detections = results
            .results
            .iter()
            .flat_map(|result| result.detections.iter().filter(|det| det.whitelisted))
            .count();

        // Build HTML table rows for file results
        let mut file_rows = String::new();

        for result in &results.results {
            // Skip files without any detections and errors or if all detections are whitelisted
            if result.error_message.is_none() && result.detections.iter().all(|det| det.whitelisted)
            {
                continue;
            }

            file_rows.push_str("<tr>");
            file_rows.push_str(&format!(
                "<td class=\"file-path\">{}</td>",
                result.file_path
            ));

            // Handle error message or detections
            if let Some(error_msg) = &result.error_message {
                file_rows.push_str(&format!("<td class=\"error\">{}</td>", error_msg));
            } else {
                // Filter out whitelisted detections and format the messages
                let detection_messages = result
                    .detections
                    .iter()
                    .filter(|det| !det.whitelisted)
                    .map(|det| {
                        format!(
                            "<div class=\"detection\"><span class=\"detector\">{}</span>: {}</div>",
                            det.detector, det.message
                        )
                    })
                    .collect::<Vec<String>>()
                    .join("");

                file_rows.push_str(&format!(
                    "<td class=\"detections\">{}</td>",
                    detection_messages
                ));
            }
            file_rows.push_str("</tr>");
        }

        // Generate complete HTML report
        let html = format!(
            r#"<!DOCTYPE html>
<html>
<head>
    <title>Nocuckoo License Scan Results</title>
    <style>
        body {{ font-family: Arial, sans-serif; margin: 20px; color: #333; }}
        h1 {{ color: #333; }}
        .summary {{ background-color: #f0f0f0; padding: 15px; border-radius: 5px; margin-bottom: 20px; }}
        .summary dl {{ display: grid; grid-template-columns: 200px auto; margin: 0; }}
        .summary dt {{ font-weight: bold; }}
        .summary dd {{ margin-left: 0; }}

        table {{ width: 100%; border-collapse: collapse; margin-top: 20px; }}
        th {{ background-color: #4CAF50; color: white; text-align: left; padding: 10px; }}
        td {{ padding: 8px; border-bottom: 1px solid #ddd; }}
        tr:nth-child(even) {{ background-color: #f9f9f9; }}
        tr:hover {{ background-color: #f1f1f1; }}

        .file-path {{ font-family: monospace; }}
        .detections {{ line-height: 1.4; }}
        .detection {{ margin: 5px 0; }}
        .detector {{ font-weight: bold; color: #4CAF50; }}
        .error {{ color: #e74c3c; }}

        footer {{ margin-top: 30px; font-size: 0.8em; color: #777; text-align: center; }}
    </style>
</head>
<body>
    <h1>License Scan Results</h1>
    <div class="summary">
        <dl>
            <dt>Path:</dt>
            <dd>{}</dd>

            <dt>Timestamp:</dt>
            <dd>{}</dd>

            <dt>Files scanned:</dt>
            <dd>{}</dd>

            <dt>Detections:</dt>
            <dd>{} ({} whitelisted)</dd>

            <dt>Scan duration:</dt>
            <dd>{:.2} seconds</dd>

            <dt>Whitelist:</dt>
            <dd>{}</dd>

            <dt>Non-compliant files:</dt>
            <dd>{}</dd>
        </dl>
    </div>

    <h2>Non-compliant Files</h2>
    <table>
        <thead>
            <tr>
                <th>File</th>
                <th>Detections</th>
            </tr>
        </thead>
        <tbody>
            {}
        </tbody>
    </table>

    <footer>
        Generated by Nocuckoo on {}
    </footer>
</body>
</html>"#,
            results.path,
            results.timestamp.to_rfc2822(),
            results.total_files_scanned,
            results.total_detections,
            num_whitelisted_detections,
            results.scan_duration_seconds,
            results.whitelist.join(", "),
            results.noncompliant_files,
            file_rows,
            chrono::Local::now().format("%Y-%m-%d %H:%M:%S")
        );

        Ok(html)
    }

    fn format_type(&self) -> OutputFormat {
        OutputFormat::Html
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{DetectionResult, ScanResult};
    use chrono::Utc;

    #[test]
    fn test_html_report_basic() {
        let generator = HtmlReportGenerator::new();

        let results = ScanResults {
            path: "/test/path".to_string(),
            timestamp: Utc::now(),
            total_files_scanned: 10,
            total_detections: 3,
            scan_duration_seconds: 1.5,
            whitelist: vec!["GPL-3.0".to_string()],
            noncompliant_files: 2,
            results: vec![
                ScanResult {
                    file_path: "src/main.rs".to_string(),
                    file_type: "rs".to_string(),
                    error_message: None,
                    detections: vec![DetectionResult {
                        detector: "License".to_string(),
                        message: "AGPL".to_string(),
                        whitelisted: false,
                    }],
                },
                ScanResult {
                    file_path: "src/lib.rs".to_string(),
                    file_type: "rs".to_string(),
                    error_message: None,
                    detections: vec![
                        DetectionResult {
                            detector: "License".to_string(),
                            message: "MIT".to_string(),
                            whitelisted: false,
                        },
                        DetectionResult {
                            detector: "Copyright".to_string(),
                            message: "John Doe".to_string(),
                            whitelisted: true,
                        },
                    ],
                },
            ],
        };

        let report = generator.generate(&results).unwrap();

        // Verify basic content
        assert!(report.contains("<title>Nocuckoo License Scan Results</title>"));
        assert!(report.contains("<td class=\"file-path\">src/main.rs</td>"));
        assert!(report.contains("<td class=\"file-path\">src/lib.rs</td>"));
        assert!(report.contains("AGPL"));
        assert!(report.contains("MIT"));
        assert!(!report.contains("John Doe")); // Whitelisted, shouldn't be in output
        assert!(report.contains("10")); // Files scanned
        assert!(report.contains("3")); // Total detections
    }

    #[test]
    fn test_html_report_empty_results() {
        let generator = HtmlReportGenerator::new();

        let results = ScanResults {
            path: "/empty/path".to_string(),
            timestamp: Utc::now(),
            total_files_scanned: 0,
            total_detections: 0,
            scan_duration_seconds: 0.1,
            whitelist: vec![],
            noncompliant_files: 0,
            results: vec![],
        };

        let report = generator.generate(&results).unwrap();

        // Verify basic structure is still there
        assert!(report.contains("<title>Nocuckoo License Scan Results</title>"));
        assert!(report.contains("<tbody>\n            \n        </tbody>")); // Empty table body
    }

    #[test]
    fn test_html_report_only_whitelisted() {
        let generator = HtmlReportGenerator::new();

        let results = ScanResults {
            path: "/whitelisted/path".to_string(),
            timestamp: Utc::now(),
            total_files_scanned: 5,
            total_detections: 2,
            scan_duration_seconds: 0.5,
            whitelist: vec![], // For testing purposes only, this is not consistent with the results below
            noncompliant_files: 0,
            results: vec![ScanResult {
                file_path: "src/allowed.rs".to_string(),
                file_type: "rs".to_string(),
                error_message: None,
                detections: vec![
                    DetectionResult {
                        detector: "License".to_string(),
                        message: "MIT".to_string(),
                        whitelisted: true,
                    },
                    DetectionResult {
                        detector: "Copyright".to_string(),
                        message: "John Doe".to_string(),
                        whitelisted: true,
                    },
                ],
            }],
        };

        let report = generator.generate(&results).unwrap();

        // Since all detections are whitelisted, the file shouldn't appear in the table
        assert!(!report.contains("src/allowed.rs"));
        assert!(!report.contains("MIT"));
        assert!(!report.contains("John Doe"));
    }

    #[test]
    fn test_html_report_with_error() {
        let generator = HtmlReportGenerator::new();

        let results = ScanResults {
            path: "/error/path".to_string(),
            timestamp: Utc::now(),
            total_files_scanned: 3,
            total_detections: 1,
            scan_duration_seconds: 0.3,
            whitelist: vec![],
            noncompliant_files: 2,
            results: vec![
                ScanResult {
                    file_path: "src/error_file.rs".to_string(),
                    file_type: "rs".to_string(),
                    error_message: Some("Failed to parse file".to_string()),
                    detections: vec![],
                },
                ScanResult {
                    file_path: "src/normal_file.rs".to_string(),
                    file_type: "rs".to_string(),
                    error_message: None,
                    detections: vec![DetectionResult {
                        detector: "License".to_string(),
                        message: "AGPL".to_string(),
                        whitelisted: false,
                    }],
                },
            ],
        };

        let report = generator.generate(&results).unwrap();

        // Error message should be displayed in the table
        assert!(report.contains("<td class=\"file-path\">src/error_file.rs</td>"));
        assert!(report.contains("<td class=\"error\">Failed to parse file</td>"));
        assert!(report.contains("<td class=\"file-path\">src/normal_file.rs</td>"));
    }
}
