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
