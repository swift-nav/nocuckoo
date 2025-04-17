//! Copyright (C) 2025 Swift Navigation Inc.
//! Contact: Swift Navigation <dev@swiftnav.com>
//!
//! This source is subject to the license found in the file 'LICENSE' which must
//! be be distributed together with this source. All other rights reserved.
//!
//! THIS CODE AND INFORMATION IS PROVIDED "AS IS" WITHOUT WARRANTY OF ANY KIND,
//! EITHER EXPRESSED OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE IMPLIED
//! WARRANTIES OF MERCHANTABILITY AND/OR FITNESS FOR A PARTICULAR PURPOSE.

mod html_report;
mod json_report;
mod stdout_report;

use crate::models::{OutputFormat, ScanResults};
use std::error::Error;

pub use html_report::HtmlReportGenerator;
pub use json_report::JsonReportGenerator;
pub use stdout_report::StdoutReportGenerator;

/// The ReportGenerator trait is implemented by components that can format scan results
/// into different output formats.
pub trait ReportGenerator {
    /// Generates a formatted report from the scan results
    fn generate(&self, results: &ScanResults) -> Result<String, Box<dyn Error>>;

    /// Gets the type of format this generator produces
    fn format_type(&self) -> OutputFormat;
}

/// Factory for creating report generators based on the desired output format
pub struct ReportGeneratorFactory;

impl ReportGeneratorFactory {
    pub fn create(format: OutputFormat) -> Box<dyn ReportGenerator> {
        match format {
            OutputFormat::Stdout => Box::new(StdoutReportGenerator::new()),
            OutputFormat::Json => Box::new(JsonReportGenerator::new()),
            OutputFormat::Html => Box::new(HtmlReportGenerator::new()),
        }
    }
}
