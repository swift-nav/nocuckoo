use clap::Parser;
use std::fs;
use std::path::PathBuf;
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
    // TODO: pass license directory via command line argument
    registry.register(Box::new(LicenseDetector::with_directory("assets")));
    registry.register(Box::new(CopyrightDetector::new()));

    // Create the filesystem interface
    let fs_interface = Box::new(DefaultFileSystemInterface::new());

    // Create the scanner with all registered detectors
    let detectors = registry
        .get_detectors()
        .into_iter()
        .map(|d| -> Box<dyn nocuckoo::detector::Detector> {
            if d.name() == "License Detector" {
                // TODO: pass license directory via command line argument
                Box::new(LicenseDetector::with_directory("assets"))
            } else {
                Box::new(CopyrightDetector::new())
            }
        })
        .collect();

    let scanner = ScannerCore::new(detectors, fs_interface);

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

    println!("Scan completed successfully!");
    println!("Files scanned: {}", results.total_files_scanned);
    println!("Licenses found: {}", results.total_licenses_found);
    println!(
        "Scan duration: {:.2} seconds",
        results.scan_duration_seconds
    );
}
