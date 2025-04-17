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
use std::fs;
use std::process;

use nocuckoo::cli::{Args, ConfigBuilder};
use nocuckoo::detector::{CopyrightDetector, LicenseDetector};
use nocuckoo::fs::DefaultFileSystemInterface;
use nocuckoo::report::ReportGeneratorFactory;
use nocuckoo::scanner::{DetectorRegistry, Scanner, ScannerCore};

fn main() {
    let args = Args::parse();

    // Convert CLI args to scanner configuration
    let config = match ConfigBuilder::build_from_args(args) {
        Ok(config) => config,
        Err(e) => {
            eprintln!("Error: {}", e);
            process::exit(1);
        }
    };

    // Create and register detectors
    let mut registry = DetectorRegistry::new();

    // Initialize LicenseDetector with whitelist
    let mut license_detector = LicenseDetector::with_directory(&config.licenses);
    license_detector.add_whitelist(config.whitelist.clone());
    registry.register(Box::new(license_detector));

    // Initialize CopyrightDetector with whitelist
    let mut copyright_detector = CopyrightDetector::new();
    copyright_detector.add_whitelist(config.whitelist.clone());
    registry.register(Box::new(copyright_detector));

    // Create the filesystem interface
    let fs_interface = Box::new(DefaultFileSystemInterface::new());

    let scanner = ScannerCore::new(registry.detectors, fs_interface);

    // Run the scan
    let results = match scanner.scan(&config) {
        Ok(results) => results,
        Err(e) => {
            eprintln!("Error during scan: {}", e);
            process::exit(1);
        }
    };

    // Generate the report
    let report_generator = ReportGeneratorFactory::create(config.output_format);
    let report = match report_generator.generate(&results) {
        Ok(report) => report,
        Err(e) => {
            eprintln!("Error generating report: {}", e);
            process::exit(1);
        }
    };

    // Output the report
    match config.output_file {
        Some(path) => {
            if let Err(e) = fs::write(path, report) {
                eprintln!("Error writing to output file: {}", e);
                process::exit(1);
            }
        }
        None => println!("{}", report),
    }

    println!(
        "Scan completed successfully in {:.2} seconds",
        results.scan_duration_seconds,
    );

    if results.noncompliant_files > 0 {
        std::process::exit(1);
    }
}
