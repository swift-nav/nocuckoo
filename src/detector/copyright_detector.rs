//! Copyright Detector Module
//!
//! This module provides functionality for detecting copyright notices in source code files.
//! The implementation relies on regular expressions to identify copyright patterns.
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

use crate::detector::Detector;
use crate::models::{DetectionContext, DetectionResult};
use regex::Regex;
use std::error::Error;

/// A database of patterns for copyright detection
pub struct PatternDatabase {
    patterns: Vec<String>,
}

impl PatternDatabase {
    pub fn new() -> Self {
        Self {
            // Default initialization - will match most copyright notices with the year and holder in groups
            patterns: vec![r"(?:Copyright|\(c\)|©).*?(?:\b\d{4}\b)+.*$".to_string()],
        }
    }
}

/// Implementation of Detector that searches for copyright notices
pub struct CopyrightDetector {
    pattern_db: PatternDatabase,
    whitelist: Vec<String>,
}

impl CopyrightDetector {
    pub fn new() -> Self {
        Self {
            pattern_db: PatternDatabase::new(),
            whitelist: Vec::new(),
        }
    }

    pub fn add_whitelist(&mut self, whitelist: Vec<String>) {
        self.whitelist = whitelist;
    }
}

impl Default for CopyrightDetector {
    fn default() -> Self {
        Self::new()
    }
}

impl Detector for CopyrightDetector {
    fn detect(
        &self,
        content: &str,
        _context: &DetectionContext,
    ) -> Result<Vec<DetectionResult>, Box<dyn Error>> {
        let mut results: Vec<DetectionResult> = Vec::new();
        for pattern in &self.pattern_db.patterns {
            let regex = Regex::new(pattern)?;

            // Process content line by line to properly handle multiline files
            for line in content.lines() {
                if let Some(captures) = regex.captures(line) {
                    // Simple match without capture groups
                    for capture in captures.iter() {
                        let matched_text = capture.map_or("", |m| m.as_str());
                        results.push(DetectionResult {
                            message: matched_text.to_string(),
                            detector: self.name(),
                            // Allow for any whitelisted string to be contained in the copyright notice
                            whitelisted: self.whitelist.iter().any(|w| matched_text.contains(w)),
                        });
                    }
                }
            }
        }

        Ok(results)
    }

    fn name(&self) -> String {
        "Copyright".to_string()
    }

    fn description(&self) -> String {
        "Detects copyright notices in source code files".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_copyright_detection_with_year_and_holder() {
        let detector = CopyrightDetector::new();
        let content = "This is a file with Copyright 2023 John Doe";
        let context = DetectionContext {
            file_path: PathBuf::from("test_file.txt"),
        };

        let result = detector.detect(content, &context).unwrap();
        assert!(!result.is_empty());
        assert_eq!(result[0].message, "Copyright 2023 John Doe");
    }

    #[test]
    fn test_copyright_detection_with_c_symbol() {
        let detector = CopyrightDetector::new();
        let content = "This code is (c) 2022 Acme Corporation";
        let context = DetectionContext {
            file_path: PathBuf::from("test_file.txt"),
        };

        let result = detector.detect(content, &context).unwrap();
        assert!(!result.is_empty());
        assert_eq!(result[0].message, "(c) 2022 Acme Corporation");
    }

    #[test]
    fn test_copyright_detection_with_copyright_symbol() {
        let detector = CopyrightDetector::new();
        let content = "© 2021 Example Inc.";
        let context = DetectionContext {
            file_path: PathBuf::from("test_file.txt"),
        };

        let result = detector.detect(content, &context).unwrap();
        assert!(!result.is_empty());
        assert_eq!(result[0].message, "© 2021 Example Inc.");
    }

    #[test]
    fn test_no_copyright_detection() {
        let detector = CopyrightDetector::new();
        let content = "This is a file without any copyright notice";
        let context = DetectionContext {
            file_path: PathBuf::from("test_file.txt"),
        };

        let result = detector.detect(content, &context).unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn test_multiline_content_with_copyright() {
        let detector = CopyrightDetector::new();
        // Using a single line with copyright notice that should match the pattern
        let content = "Line 1\nLine 2\nCopyright 2020 Multi Line Corp\nLine 4";
        let context = DetectionContext {
            file_path: PathBuf::from("test_file.txt"),
        };

        // Let's print the content lines to debug
        println!("Content lines:");
        for (i, line) in content.lines().enumerate() {
            println!("Line {i}: {line}");
        }

        // Try to match the pattern manually for debugging
        let pattern = &detector.pattern_db.patterns[0];
        println!("Pattern: {pattern}");

        let regex = Regex::new(pattern).unwrap();
        for line in content.lines() {
            if regex.is_match(line) {
                println!("Matched line: {line}");
            }
        }

        let result = detector.detect(content, &context).unwrap();
        assert!(!result.is_empty());
        println!("Detected: {result:?}");
        assert_eq!(result[0].message, "Copyright 2020 Multi Line Corp");
    }

    #[test]
    fn test_whitelist_exact_match() {
        let mut detector = CopyrightDetector::new();
        detector.add_whitelist(vec!["Copyright 2023 John Doe".to_string()]);

        let content = "This is a file with Copyright 2023 John Doe";
        let context = DetectionContext {
            file_path: PathBuf::from("test_file.txt"),
        };

        let result = detector.detect(content, &context).unwrap();
        assert!(!result.is_empty());
        assert!(result[0].whitelisted);
    }

    #[test]
    fn test_whitelist_substring_match() {
        let mut detector = CopyrightDetector::new();
        detector.add_whitelist(vec!["John Doe".to_string()]);

        let content = "This is a file with Copyright 2023 John Doe Corporation";
        let context = DetectionContext {
            file_path: PathBuf::from("test_file.txt"),
        };

        let result = detector.detect(content, &context).unwrap();
        assert!(!result.is_empty());
        assert!(result[0].whitelisted);
    }

    #[test]
    fn test_whitelist_no_match() {
        let mut detector = CopyrightDetector::new();
        detector.add_whitelist(vec!["Jane Smith".to_string()]);

        let content = "This is a file with Copyright 2023 John Doe";
        let context = DetectionContext {
            file_path: PathBuf::from("test_file.txt"),
        };

        let result = detector.detect(content, &context).unwrap();
        assert!(!result.is_empty());
        assert!(!result[0].whitelisted);
    }

    #[test]
    fn test_whitelist_multiple_entries() {
        let mut detector = CopyrightDetector::new();
        detector.add_whitelist(vec![
            "Jane Smith".to_string(),
            "Acme Inc".to_string(),
            "John".to_string(),
        ]);

        let content = "This is a file with Copyright 2023 John Doe";
        let context = DetectionContext {
            file_path: PathBuf::from("test_file.txt"),
        };

        let result = detector.detect(content, &context).unwrap();
        assert!(!result.is_empty());
        assert!(
            result[0].whitelisted,
            "Should be whitelisted as it contains 'John'"
        );
    }

    #[test]
    fn test_whitelist_year_match() {
        let mut detector = CopyrightDetector::new();
        detector.add_whitelist(vec!["2022".to_string()]);

        let content = "This code is (c) 2022 Acme Corporation";
        let context = DetectionContext {
            file_path: PathBuf::from("test_file.txt"),
        };

        let result = detector.detect(content, &context).unwrap();
        assert!(!result.is_empty());
        assert!(
            result[0].whitelisted,
            "Should be whitelisted as it contains '2022'"
        );
    }
}
