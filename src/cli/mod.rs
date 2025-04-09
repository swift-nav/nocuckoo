//! Command-line interface module
//!
//! This module provides the command-line argument parsing and configuration
//! building functionality for the Nocuckoo license scanner tool. It uses the
//! `clap` crate for defining and parsing command-line arguments into a structured
//! format that can be used to configure the scanner.

use clap::Parser;
use std::error::Error;
use std::path::PathBuf;

use crate::models::{OutputFormat, ScannerConfig};

/// CLI argument parser for Nocuckoo
#[derive(Parser, Debug)]
#[command(
    author,
    version,
    about = "A command-line tool for scanning source code files to detect and extract license information"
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
