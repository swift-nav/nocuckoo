pub mod cli;
pub mod constants;
pub mod detector;
pub mod fs;
pub mod models;
pub mod report;
pub mod scanner;

// Re-export main components for easier access
pub use constants::NUM_FILE_HEADER_CHARS;
pub use detector::Detector;
pub use report::ReportGenerator;
pub use scanner::Scanner;
