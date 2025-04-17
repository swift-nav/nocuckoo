//! License Detector Module
//!
//! This module provides functionality for identifying software licenses.
//! It requires a license database, consisting of a directory containing SPDX json license files to match aginst.
//! The algorithm for license matching consists of two parts:
//! 1. Fingerprinting: A unique fingerprint is generated for each license in the database and for each file header.
//! 2. Jaccard Similarity: The Jaccard similarity index is used to compare the fingerprints.
//!
//! As soon as a good enough match is found, the algorithm early exits.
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

use crate::constants::LICENSE_JACCARD_THRESHODLD;
use crate::constants::NUM_FILE_HEADER_CHARS;
use crate::detector::Detector;
use crate::models::{DetectionContext, DetectionResult, License};
use serde_json::Value;
use std::collections::HashSet;
use std::error::Error;
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;

/// The LicenseDatabase provides access to license patterns and information
pub struct LicenseDatabase {
    licenses: Vec<License>,
}

impl LicenseDatabase {
    /// Create a new LicenseDatabase with the default "assets" directory
    pub fn new() -> Self {
        Self::with_directory("assets")
    }

    /// Create a new LicenseDatabase with a specified license directory
    pub fn with_directory<P: AsRef<Path>>(license_dir: P) -> Self {
        let license_dir = license_dir.as_ref().to_path_buf();
        let licenses = Self::load_licenses_from_directory(&license_dir).unwrap_or_else(|e| {
            eprintln!(
                "Warning: Failed to load licenses from {}: {}",
                license_dir.display(),
                e
            );
            Vec::new()
        });

        Self { licenses }
    }

    /// Load licenses from JSON files in the specified directory
    fn load_licenses_from_directory(dir_path: &Path) -> Result<Vec<License>, Box<dyn Error>> {
        let mut licenses = Vec::new();

        if !dir_path.exists() {
            return Err(format!("License directory '{}' not found", dir_path.display()).into());
        }

        for entry in fs::read_dir(dir_path)? {
            let entry = entry?;
            let path = entry.path();

            // Only process JSON files
            if path.extension().map_or(false, |ext| ext == "json") {
                match Self::parse_license_file(&path) {
                    Ok(license) => licenses.push(license),
                    Err(e) => eprintln!("Error parsing license file {}: {}", path.display(), e),
                }
            }
        }

        Ok(licenses)
    }

    /// Parse a single JSON license file into a License struct
    fn parse_license_file(file_path: &Path) -> Result<License, Box<dyn Error>> {
        let mut file = File::open(file_path)?;
        let mut contents = String::new();
        file.read_to_string(&mut contents)?;

        let json: Value = serde_json::from_str(&contents)?;

        // Extract the required fields from the JSON
        let license_id = json
            .get("licenseId")
            .and_then(|v| v.as_str())
            .ok_or("Missing or invalid licenseId field")?;

        let name = json
            .get("name")
            .and_then(|v| v.as_str())
            .ok_or("Missing or invalid name field")?;

        let license_text = json
            .get("licenseText")
            .and_then(|v| v.as_str())
            .ok_or("Missing or invalid licenseText field")?;

        Ok(License {
            id: license_id.to_string(),
            name: name.to_string(),
            text: license_text.to_string(),
            fingerprint: Self::generate_fingerprint(
                &license_text
                    .chars()
                    .take(NUM_FILE_HEADER_CHARS)
                    .collect::<String>(),
            ),
        })
    }

    /// Generate a fingerprint from license text
    fn generate_fingerprint(text: &str) -> HashSet<String> {
        // Extract meaningful words (filtering out common words)
        let common_words = ["the", "and", "or", "to", "in", "a", "of", "for"];

        text.to_lowercase()
            .split_whitespace()
            .filter(|word| word.len() > 3 && !common_words.contains(word))
            .map(|s| s.to_string())
            .collect()
    }

    pub fn _get_all_licenses(&self) -> Vec<License> {
        self.licenses.clone()
    }
}

/// Implementation of Detector that searches for license information
pub struct LicenseDetector {
    license_db: LicenseDatabase,
    whitelist: Vec<String>,
}

impl LicenseDetector {
    pub fn new() -> Self {
        Self {
            license_db: LicenseDatabase::new(),
            whitelist: Vec::new(),
        }
    }

    /// Create a new LicenseDetector with a specified license directory
    pub fn with_directory<P: AsRef<Path>>(license_dir: P) -> Self {
        Self {
            license_db: LicenseDatabase::with_directory(license_dir),
            whitelist: Vec::new(),
        }
    }

    pub fn add_whitelist(&mut self, whitelist: Vec<String>) {
        self.whitelist = whitelist;
    }

    /// Compare two fingerprints and return similarity score (0.0-1.0)
    fn compare_fingerprints(fp1: &HashSet<String>, fp2: &HashSet<String>) -> f32 {
        if fp1.is_empty() || fp2.is_empty() {
            return 0.0;
        }

        // Calculate Jaccard similarity index
        let intersection_size = fp1.intersection(fp2).count();
        let union_size = fp1.union(fp2).count();

        intersection_size as f32 / union_size as f32
    }

    fn find_match(&self, text: &str) -> Option<License> {
        // Simple implementation for now - can be enhanced with more sophisticated matching
        let text_fingerprint = LicenseDatabase::generate_fingerprint(text);
        for license in &self.license_db.licenses {
            // Compare fingerprints
            let similarity = Self::compare_fingerprints(&license.fingerprint, &text_fingerprint);
            // fast exit if we find a strong match
            if similarity > LICENSE_JACCARD_THRESHODLD {
                return Some(license.clone());
            }
        }
        None
    }
}

impl Detector for LicenseDetector {
    fn detect(
        &self,
        content: &str,
        _context: &DetectionContext,
    ) -> Result<Vec<DetectionResult>, Box<dyn Error>> {
        // Look for a license match in the content
        if let Some(license) = self.find_match(content) {
            return Ok(vec![DetectionResult {
                message: license.id.clone(),
                detector: self.name(),
                whitelisted: self.whitelist.iter().any(|w| license.id.contains(w)),
            }]);
        }

        // No license found
        Ok(vec![])
    }

    fn name(&self) -> String {
        "License".to_string()
    }

    fn description(&self) -> String {
        "Detects software licenses in source code files".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_license_database_loads_licenses() {
        let db = LicenseDatabase::new();
        let licenses = db._get_all_licenses();

        // We should have at least some licenses loaded
        assert!(
            !licenses.is_empty(),
            "No licenses were loaded from assets directory"
        );

        // Verify some common licenses exist in the database
        let has_mit = licenses.iter().any(|license| license.id == "MIT");
        let has_apache = licenses.iter().any(|license| license.id == "Apache-2.0");
        let has_gpl = licenses
            .iter()
            .any(|license| license.id == "GPL-3.0" || license.id == "GPL-2.0");

        // Print the count for debugging purposes
        println!("Loaded {} licenses", licenses.len());

        // We expect at least some of these common licenses to be present
        assert!(
            has_mit || has_apache || has_gpl,
            "None of the common licenses were found"
        );
    }

    #[test]
    fn test_license_database_with_custom_directory() {
        // This test just makes sure the with_directory method doesn't panic
        // when given an existing directory (which may not contain licenses)
        let db = LicenseDatabase::with_directory(".");

        // This should not panic even if no licenses are found
        let _licenses = db._get_all_licenses();
    }

    #[test]
    fn test_empty_license_detection() {
        let detector = LicenseDetector::new();
        let context = DetectionContext {
            file_path: PathBuf::from("test_file.txt"),
        };

        // This is a simplified test that depends on the actual licenses loaded
        // In a real test, you might want to use a mock database with known content

        // Test with an empty file - should find no license
        let result = detector.detect("", &context).unwrap();
        assert!(result.is_empty(), "Found a license in empty content");
    }

    #[test]
    fn test_license_detection() {
        let mut detector = LicenseDetector::new();
        let context = DetectionContext {
            file_path: PathBuf::from("test_file.txt"),
        };
        detector.license_db.licenses = vec![
            License {
                id: "MIT".to_string(),
                name: "MIT License".to_string(),
                text: "This is a mock MIT license for testing purposes only. It is supposed to contain some text.".to_string(),
                fingerprint: LicenseDatabase::generate_fingerprint("This is a mock MIT license for testing purposes only. It is supposed to contain some text."),
            }
        ];

        let license_snippet = "This is a mock MIT license for testing purposes only. It is supposed to contain some text. And some additional text.";
        let result = detector.detect(license_snippet, &context).unwrap();
        assert!(result.len() > 0, "Failed to detect known license text");
    }

    #[test]
    fn test_whitelist_exact_match() {
        let mut detector = LicenseDetector::new();
        let context = DetectionContext {
            file_path: PathBuf::from("test_file.txt"),
        };
        detector.license_db.licenses = vec![License {
            id: "MIT".to_string(),
            name: "MIT License".to_string(),
            text: "MIT license text for testing".to_string(),
            fingerprint: LicenseDatabase::generate_fingerprint("MIT license text for testing"),
        }];
        detector.add_whitelist(vec!["MIT".to_string()]);

        let result = detector
            .detect("MIT license text for testing", &context)
            .unwrap();
        assert!(result.len() > 0, "Failed to detect license");
        assert!(result[0].whitelisted, "License should be whitelisted");
    }

    #[test]
    fn test_whitelist_substring_match() {
        let mut detector = LicenseDetector::new();
        let context = DetectionContext {
            file_path: PathBuf::from("test_file.txt"),
        };
        detector.license_db.licenses = vec![License {
            id: "Apache-2.0".to_string(),
            name: "Apache License 2.0".to_string(),
            text: "Apache license text for testing".to_string(),
            fingerprint: LicenseDatabase::generate_fingerprint("Apache license text for testing"),
        }];
        detector.add_whitelist(vec!["Apache".to_string()]);

        let result = detector
            .detect("Apache license text for testing", &context)
            .unwrap();
        assert!(result.len() > 0, "Failed to detect license");
        assert!(
            result[0].whitelisted,
            "License should be whitelisted as it contains 'Apache'"
        );
    }

    #[test]
    fn test_whitelist_no_match() {
        let mut detector = LicenseDetector::new();
        let context = DetectionContext {
            file_path: PathBuf::from("test_file.txt"),
        };
        detector.license_db.licenses = vec![License {
            id: "GPL-3.0".to_string(),
            name: "GNU General Public License v3.0".to_string(),
            text: "GPL license text for testing".to_string(),
            fingerprint: LicenseDatabase::generate_fingerprint("GPL license text for testing"),
        }];
        detector.add_whitelist(vec!["MIT".to_string(), "Apache".to_string()]);

        let result = detector
            .detect("GPL license text for testing", &context)
            .unwrap();
        assert!(result.len() > 0, "Failed to detect license");
        assert!(!result[0].whitelisted, "License should not be whitelisted");
    }

    #[test]
    fn test_whitelist_multiple_entries() {
        let mut detector = LicenseDetector::new();
        let context = DetectionContext {
            file_path: PathBuf::from("test_file.txt"),
        };
        detector.license_db.licenses = vec![License {
            id: "BSD-3-Clause".to_string(),
            name: "BSD 3-Clause License".to_string(),
            text: "BSD license text for testing".to_string(),
            fingerprint: LicenseDatabase::generate_fingerprint("BSD license text for testing"),
        }];
        detector.add_whitelist(vec![
            "MIT".to_string(),
            "Apache".to_string(),
            "BSD".to_string(),
        ]);

        let result = detector
            .detect("BSD license text for testing", &context)
            .unwrap();
        assert!(result.len() > 0, "Failed to detect license");
        assert!(
            result[0].whitelisted,
            "License should be whitelisted as it contains 'BSD'"
        );
    }
}
