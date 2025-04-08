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
            patterns: vec![r"(?:Copyright|\(c\)|©).*?(\d{4})(?:\s)*(.+?)(?:\n|$)".to_string()],
        }
    }
}

/// Implementation of Detector that searches for copyright notices
pub struct CopyrightDetector {
    pattern_db: PatternDatabase,
}

impl CopyrightDetector {
    pub fn new() -> Self {
        Self {
            pattern_db: PatternDatabase::new(),
        }
    }
}

impl Detector for CopyrightDetector {
    fn detect(
        &self,
        content: &str,
        context: &DetectionContext,
    ) -> Result<Option<DetectionResult>, Box<dyn Error>> {
        for pattern in &self.pattern_db.patterns {
            let regex = Regex::new(pattern)?;

            if let Some(captures) = regex.captures(content) {
                // If we have at least 3 captures (full match + year + holder)
                if captures.len() >= 3 {
                    let year = captures.get(1).map_or("", |m| m.as_str());
                    let holder = captures.get(2).map_or("", |m| m.as_str());

                    return Ok(Some(DetectionResult {
                        detection: format!("{} by {}", year, holder),
                        path: context.file_path.clone(),
                    }));
                } else {
                    // Simple match without capture groups
                    let matched_text = captures.get(0).map_or("", |m| m.as_str());
                    return Ok(Some(DetectionResult {
                        detection: matched_text.to_string(),
                        path: context.file_path.clone(),
                    }));
                }
            }
        }

        // No copyright notice found
        Ok(None)
    }

    fn name(&self) -> String {
        "Copyright Detector".to_string()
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
        assert!(result.is_some());
        let detection = result.unwrap();
        assert_eq!(detection.detection, "2023 by John Doe");
        assert_eq!(detection.path, PathBuf::from("test_file.txt"));
    }

    #[test]
    fn test_copyright_detection_with_c_symbol() {
        let detector = CopyrightDetector::new();
        let content = "This code is (c) 2022 Acme Corporation";
        let context = DetectionContext {
            file_path: PathBuf::from("test_file.txt"),
        };

        let result = detector.detect(content, &context).unwrap();
        assert!(result.is_some());
        let detection = result.unwrap();
        assert_eq!(detection.detection, "2022 by Acme Corporation");
    }

    #[test]
    fn test_copyright_detection_with_copyright_symbol() {
        let detector = CopyrightDetector::new();
        let content = "© 2021 Example Inc.";
        let context = DetectionContext {
            file_path: PathBuf::from("test_file.txt"),
        };

        let result = detector.detect(content, &context).unwrap();
        assert!(result.is_some());
        let detection = result.unwrap();
        assert_eq!(detection.detection, "2021 by Example Inc.");
    }

    #[test]
    fn test_no_copyright_detection() {
        let detector = CopyrightDetector::new();
        let content = "This is a file without any copyright notice";
        let context = DetectionContext {
            file_path: PathBuf::from("test_file.txt"),
        };

        let result = detector.detect(content, &context).unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_multiline_content_with_copyright() {
        let detector = CopyrightDetector::new();
        let content = "Line 1\nLine 2\nCopyright 2020 Multi Line Corp\nLine 4";
        let context = DetectionContext {
            file_path: PathBuf::from("test_file.txt"),
        };

        let result = detector.detect(content, &context).unwrap();
        assert!(result.is_some());
        let detection = result.unwrap();
        assert_eq!(detection.detection, "2020 by Multi Line Corp");
    }
}
