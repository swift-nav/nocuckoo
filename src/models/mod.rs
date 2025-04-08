use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::PathBuf;

/// Represents a software license type
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum LicenseType {
    MIT,
    Apache2,
    GPL2,
    GPL3,
    BSD2Clause,
    BSD3Clause,
    MPL2,
    LGPL,
    ISC,
    CC0,
    Unlicense,
    PSFL2,
    Proprietary,
    Unknown,
    // Add other license types as needed
}

/// Represents information about a detected license
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct License {
    pub name: String,
    pub id: String,
    pub text: String,
    pub fingerprint: HashSet<String>,
}

/// Contains information about a matched license in a file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LicenseMatch {
    pub license: License,
    pub confidence: f32,
    pub start_line: usize,
    pub end_line: usize,
    pub matched_text: String,
}

/// Context provided to detectors during detection
#[derive(Debug, Clone)]
pub struct DetectionContext {
    pub file_path: PathBuf,
}

/// Result of a detection operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectionResult {
    pub detection: String,
    pub path: PathBuf,
}

/// Result of scanning a single file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanResult {
    pub file_path: String,
    pub license_matches: Vec<LicenseMatch>,
    pub file_type: String,
    pub error_message: Option<String>,
}

/// Collection of scan results for multiple files
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanResults {
    pub results: Vec<ScanResult>,
    pub total_files_scanned: usize,
    pub total_licenses_found: usize,
    pub scan_duration_seconds: f64,
}

/// Defines the available output formats
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OutputFormat {
    Stdout,
    Json,
    Html,
}

/// Configuration for the scanner
#[derive(Debug, Clone)]
pub struct ScannerConfig {
    pub path: PathBuf,
    pub licenses: PathBuf,
    pub extensions: Option<Vec<String>>,
    pub output_file: Option<PathBuf>,
    pub output_format: OutputFormat,
    pub thread_count: Option<usize>,
}
