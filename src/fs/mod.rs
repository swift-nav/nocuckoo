//! File System Module
//!
//! This module provides abstractions and implementations for file system operations.
//!
//! The module includes:
//! - `FileSystemInterface` trait that defines common file system operations
//! - `DefaultFileSystemInterface` that provides a standard implementation
//!
//! The functionality supports:
//! - Reading files from disk
//! - Recursive directory traversal with filtering options
//! - File extension handling

use std::error::Error;
use std::fs;
use std::io::{self, BufRead, BufReader};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// Interface for file system operations
pub trait FileSystemInterface: Send + Sync {
    /// Reads a file into a string
    fn read_file_header(&self, path: &Path) -> Result<String, Box<dyn Error>>;

    /// Gets a list of files to scan based on the provided path and file extensions
    fn get_files_to_scan(
        &self,
        path: &Path,
        extensions: &Option<Vec<String>>,
    ) -> Result<Vec<PathBuf>, Box<dyn Error>>;

    /// Gets the file extension for a path
    fn get_file_extension(&self, path: &Path) -> Option<String>;
}

/// Default implementation of FileSystemInterface
pub struct DefaultFileSystemInterface;

impl DefaultFileSystemInterface {
    pub fn new() -> Self {
        Self {}
    }

    fn read_n_lines<P: AsRef<Path>>(filename: P, n: usize) -> io::Result<String> {
        let file = fs::File::open(filename)?;
        let reader = BufReader::new(file);

        let lines: Result<Vec<String>, io::Error> = reader.lines().take(n).collect();

        // Join the lines with newlines to preserve the original format
        Ok(lines?.join("\n"))
    }
}

impl FileSystemInterface for DefaultFileSystemInterface {
    fn read_file_header(&self, path: &Path) -> Result<String, Box<dyn Error>> {
        match Self::read_n_lines(path, 20) {
            Ok(content) => Ok(content),
            Err(e) => Err(Box::new(e)),
        }
    }

    fn get_files_to_scan(
        &self,
        path: &Path,
        extensions: &Option<Vec<String>>,
    ) -> Result<Vec<PathBuf>, Box<dyn Error>> {
        let mut files = Vec::new();

        if path.is_file() {
            files.push(path.to_path_buf());
            return Ok(files);
        }

        for entry in WalkDir::new(path)
            .follow_links(true)
            .into_iter()
            .filter_map(Result::ok)
            .filter(|e| e.file_type().is_file())
        {
            let file_path = entry.path();

            // If extensions are provided, filter by them
            if let Some(exts) = extensions {
                if let Some(ext) = self.get_file_extension(file_path) {
                    if exts.iter().any(|e| e == &ext) {
                        files.push(file_path.to_path_buf());
                    }
                }
            } else {
                // If no extensions provided, include all files
                files.push(file_path.to_path_buf());
            }
        }

        Ok(files)
    }

    fn get_file_extension(&self, path: &Path) -> Option<String> {
        path.extension()
            .and_then(|ext| ext.to_str())
            .map(|s| s.to_lowercase())
    }
}
