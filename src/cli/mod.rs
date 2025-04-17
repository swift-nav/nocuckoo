//! Command-line interface module
//!
//! This module provides the command-line argument parsing and configuration
//! building functionality for the Nocuckoo license scanner tool. It uses the
//! `clap` crate for defining and parsing command-line arguments into a structured
//! format that can be used to configure the scanner.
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

use clap::Parser;
use std::error::Error;
use std::path::PathBuf;

use crate::models::{OutputFormat, ScannerConfig};

/// CLI argument parser for Nocuckoo
#[derive(Parser, Debug)]
#[command(
    author,
    version,
    about = "A command-line tool for scanning source code files for license information and check compliance"
)]
pub struct Args {
    /// Paths to scan
    #[arg(required = true)]
    pub paths: Vec<PathBuf>,

    /// Path to the license database (directory of SPDX JSON files)
    #[arg(short, long, required = true)]
    pub licenses: PathBuf,

    /// Ignore patterns for files or directories (comma-separated)
    #[arg(short, long)]
    pub ignore: Option<String>,

    /// File extensions to scan (comma-separated)
    #[arg(short, long, default_value = "rs,go,py,js,ts,java,cpp,cc,h,hpp")]
    pub extensions: Option<String>,

    /// Output file path (optional, default: stdout)
    #[arg(short, long)]
    pub output_file: Option<PathBuf>,

    /// List of whitelisted detections, e.g. licenses (SPDX IDs) or copyright notices (comma-separated).
    /// Example: "MIT,Apache-2.0,Copyright (c) 2023 John Doe"
    #[arg(short, long)]
    pub whitelist: Option<String>,
}

/// Configuration builder that converts CLI args into scanner configuration
pub struct ConfigBuilder;

fn comma_separated_string_to_vec(input: &str) -> Vec<String> {
    input.split(',').map(|s| s.trim().to_string()).collect()
}

impl ConfigBuilder {
    /// Builds a ScannerConfig from CLI arguments
    pub fn build_from_args(args: Args) -> Result<ScannerConfig, Box<dyn Error>> {
        // Process extensions if provided
        let extensions = args
            .extensions
            .map(|ext_string| comma_separated_string_to_vec(&ext_string));

        let whitelist = match args.whitelist {
            Some(whitelist_string) if !whitelist_string.trim().is_empty() => {
                comma_separated_string_to_vec(&whitelist_string)
            }
            _ => Vec::new(),
        };

        let ignore_list = match args.ignore {
            Some(ignore_string) if !ignore_string.trim().is_empty() => {
                comma_separated_string_to_vec(&ignore_string)
            }
            _ => Vec::new(),
        };

        // Determine output format from file extension or default to stdout
        let output_format = if let Some(path) = &args.output_file {
            match path.extension().and_then(|ext| ext.to_str()) {
                Some("json") => OutputFormat::Json,
                Some("html") | Some("htm") => OutputFormat::Html,
                _ => return Err("Output file must have .json or .html extension".into()),
            }
        } else {
            OutputFormat::Stdout
        };

        Ok(ScannerConfig {
            paths: args.paths,
            licenses: args.licenses,
            ignores: ignore_list,
            extensions,
            output_file: args.output_file,
            output_format,
            whitelist,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_args_parsing() {
        // Test basic arguments parsing
        let args = Args::parse_from([
            "nocuckoo",
            "/path/to/scan",
            "--licenses",
            "/path/to/licenses",
        ]);

        assert_eq!(args.paths, vec![PathBuf::from("/path/to/scan")]);
        assert_eq!(args.licenses, PathBuf::from("/path/to/licenses"));
        assert_eq!(args.extensions.unwrap(), "rs,go,py,js,ts,java,cpp,cc,h,hpp");
        assert!(args.ignore.is_none());
        assert!(args.output_file.is_none());
        assert!(args.whitelist.is_none());
    }

    #[test]
    fn test_complex_config_creation() {
        // Test building a complete configuration with all options
        let args = Args {
            paths: vec![PathBuf::from("/test/path")],
            licenses: PathBuf::from("/test/licenses"),
            ignore: Some("node_modules,target".to_string()),
            extensions: Some("rs,go".to_string()),
            output_file: Some(PathBuf::from("output.json")),
            whitelist: Some("MIT,Apache-2.0".to_string()),
        };

        let config = ConfigBuilder::build_from_args(args).unwrap();

        // Verify all configuration components
        assert_eq!(config.paths, vec![PathBuf::from("/test/path")]);
        assert_eq!(config.licenses, PathBuf::from("/test/licenses"));
        assert_eq!(
            config.ignores,
            vec!["node_modules".to_string(), "target".to_string()]
        );
        assert_eq!(
            config.extensions.unwrap(),
            vec!["rs".to_string(), "go".to_string()]
        );
        assert_eq!(config.output_file.unwrap(), PathBuf::from("output.json"));
        assert_eq!(config.output_format, OutputFormat::Json);
        assert_eq!(
            config.whitelist,
            vec!["MIT".to_string(), "Apache-2.0".to_string()]
        );

        // Test HTML output format as well
        let args_html = Args {
            paths: vec![PathBuf::from("/test/path")],
            licenses: PathBuf::from("/test/licenses"),
            ignore: None,
            extensions: None,
            output_file: Some(PathBuf::from("output.html")),
            whitelist: None,
        };

        let config_html = ConfigBuilder::build_from_args(args_html).unwrap();
        assert_eq!(config_html.output_format, OutputFormat::Html);

        // Test empty strings in options
        let args_empty = Args {
            paths: vec![PathBuf::from("/test/path")],
            licenses: PathBuf::from("/test/licenses"),
            ignore: Some("".to_string()),
            extensions: None,
            output_file: None,
            whitelist: Some("".to_string()),
        };

        let config_empty = ConfigBuilder::build_from_args(args_empty).unwrap();
        assert!(config_empty.ignores.is_empty());
        assert!(config_empty.whitelist.is_empty());
        assert_eq!(config_empty.output_format, OutputFormat::Stdout);
    }

    #[test]
    fn test_error_handling() {
        // Test invalid output format error
        let args = Args {
            paths: vec![PathBuf::from("/test/path")],
            licenses: PathBuf::from("/test/licenses"),
            ignore: None,
            extensions: None,
            output_file: Some(PathBuf::from("output.txt")),
            whitelist: None,
        };

        let result = ConfigBuilder::build_from_args(args);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("extension"));
    }
}
