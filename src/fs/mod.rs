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
//! - Respecting .gitignore rules

use ignore::{WalkBuilder, types};
use std::error::Error;
use std::fs;
use std::io::{self, BufRead, BufReader};
use std::path::{Path, PathBuf};

use crate::NUM_FILE_HEADER_CHARS;

/// Interface for file system operations
pub trait FileSystemInterface: Send + Sync {
    /// Reads a file into a string
    fn read_file_header(&self, path: &Path) -> Result<String, Box<dyn Error>>;

    /// Gets a list of files to scan based on the provided path and file extensions
    fn get_files_to_scan(
        &self,
        path: &Path,
        extensions: &Option<Vec<String>>,
        ignores: Vec<String>,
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

    fn read_n_chars<P: AsRef<Path>>(filename: P, n: usize) -> io::Result<String> {
        let file = fs::File::open(filename)?;
        let mut reader = BufReader::new(file);

        let mut buffer = String::new();
        let mut chars_read = 0;

        // Read chunks until we have at least n characters or reach EOF
        while chars_read < n {
            let bytes_read = reader.read_line(&mut buffer)?;
            if bytes_read == 0 {
                // End of file reached
                break;
            }
            chars_read = buffer.chars().count();
        }

        // Trim to the first n characters if we read more
        if chars_read > n {
            buffer = buffer.chars().take(n).collect();
        }

        Ok(buffer)
    }
}

impl FileSystemInterface for DefaultFileSystemInterface {
    fn read_file_header(&self, path: &Path) -> Result<String, Box<dyn Error>> {
        match Self::read_n_chars(path, NUM_FILE_HEADER_CHARS) {
            Ok(content) => Ok(content),
            Err(e) => Err(Box::new(e)),
        }
    }

    fn get_files_to_scan(
        &self,
        path: &Path,
        extensions: &Option<Vec<String>>,
        ignores: Vec<String>,
    ) -> Result<Vec<PathBuf>, Box<dyn Error>> {
        let mut files = Vec::new();

        if path.is_file() {
            files.push(path.to_path_buf());
            return Ok(files);
        }

        // Create a WalkBuilder with the base configuration
        let mut walker_builder = WalkBuilder::new(path);
        walker_builder
            .hidden(false) // Process hidden files/directories
            .git_global(true) // Use global gitignore file
            .git_ignore(true) // Use .gitignore files
            .git_exclude(true) // Use .git/info/exclude file
            .follow_links(true);

        // Apply extension filtering if provided
        if let Some(exts) = extensions {
            // Create a types::Types filter for extensions
            let mut type_builder = types::TypesBuilder::new();

            // Define a custom type that matches the specified extensions
            type_builder.add_defaults();

            // Register extensions with a custom type name
            let type_name = "custom";
            for ext in exts {
                type_builder.add(type_name, &format!("*.{}", ext))?;
            }

            let matcher = type_builder.select(type_name).build()?;

            // Apply the type matcher to the walker
            walker_builder.types(matcher);
        }

        walker_builder.filter_entry(move |entry| {
            let path_str = entry.path().to_string_lossy();
            !ignores.iter().any(|pattern| path_str.contains(pattern))
        });

        let walker = walker_builder.build();

        for result in walker {
            match result {
                Ok(entry) => {
                    if entry.file_type().map_or(false, |ft| ft.is_file()) {
                        files.push(entry.path().to_path_buf());
                    }
                }
                Err(err) => {
                    // Log the error but continue processing
                    eprintln!("Error walking directory: {}", err);
                }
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
