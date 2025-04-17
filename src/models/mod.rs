//! Copyright (C) 2025 Swift Navigation Inc.
//! Contact: Swift Navigation <dev@swiftnav.com>
//!
//! This source is subject to the license found in the file 'LICENSE' which must
//! be be distributed together with this source. All other rights reserved.
//!
//! THIS CODE AND INFORMATION IS PROVIDED "AS IS" WITHOUT WARRANTY OF ANY KIND,
//! EITHER EXPRESSED OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE IMPLIED
//! WARRANTIES OF MERCHANTABILITY AND/OR FITNESS FOR A PARTICULAR PURPOSE.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::PathBuf;

/// Represents information about a detected license
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct License {
    pub name: String,
    pub id: String,
    pub text: String,
    pub fingerprint: HashSet<String>,
}

/// Context provided to detectors during detection
#[derive(Debug, Clone)]
pub struct DetectionContext {
    pub file_path: PathBuf,
}

/// Result of a detection operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectionResult {
    pub message: String,
    pub detector: String,
    pub whitelisted: bool,
}

/// Result of scanning a single file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanResult {
    pub file_path: String,
    pub detections: Vec<DetectionResult>,
    pub file_type: String,
    pub error_message: Option<String>,
}

/// Collection of scan results for multiple files
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanResults {
    pub path: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub total_files_scanned: usize,
    pub total_detections: usize,
    pub scan_duration_seconds: f64,
    pub whitelist: Vec<String>,
    pub noncompliant_files: usize,
    pub results: Vec<ScanResult>,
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
    pub paths: Vec<PathBuf>,
    pub licenses: PathBuf,
    pub ignores: Vec<String>,
    pub extensions: Option<Vec<String>>,
    pub output_file: Option<PathBuf>,
    pub output_format: OutputFormat,
    pub whitelist: Vec<String>,
}
