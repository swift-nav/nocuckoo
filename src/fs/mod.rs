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

use ignore::{WalkBuilder, types};
use std::error::Error;
use std::fs;
use std::io::{self, BufRead, BufReader};
use std::path::{Path, PathBuf};

use crate::constants::NUM_FILE_HEADER_CHARS;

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

impl Default for DefaultFileSystemInterface {
    fn default() -> Self {
        Self::new()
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
            .git_global(false) // Use global gitignore file
            .git_ignore(true) // Use .gitignore files
            .git_exclude(true) // Use .git/info/exclude file
            .follow_links(false);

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
                    if entry.file_type().is_some_and(|ft| ft.is_file()) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use tempfile::tempdir;

    #[test]
    fn test_get_files_to_scan() {
        let temp_dir = tempdir().unwrap();
        let dir_path = temp_dir.path();

        // Create files with different extensions
        let rs_file_path = dir_path.join("test.rs");
        let rs_file = File::create(&rs_file_path).unwrap();
        drop(rs_file);

        let py_file_path = dir_path.join("test.py");
        let py_file = File::create(&py_file_path).unwrap();
        drop(py_file);

        let txt_file_path = dir_path.join("test.txt");
        let txt_file = File::create(&txt_file_path).unwrap();
        drop(txt_file);

        // Create a nested directory with a file to ignore
        let nested_dir = dir_path.join("node_modules");
        fs::create_dir(&nested_dir).unwrap();
        let ignored_file_path = nested_dir.join("ignored.js");
        let ignored_file = File::create(&ignored_file_path).unwrap();
        drop(ignored_file);

        let fs_interface = DefaultFileSystemInterface::new();

        // Test with extension filtering
        let extensions = Some(vec!["rs".to_string(), "py".to_string()]);
        let result = fs_interface
            .get_files_to_scan(dir_path, &extensions, Vec::new())
            .unwrap();

        // Should find exactly 2 files (.rs and .py)
        assert_eq!(result.len(), 2);
        let has_rs = result.iter().any(|p| p.to_str().unwrap().ends_with(".rs"));
        let has_py = result.iter().any(|p| p.to_str().unwrap().ends_with(".py"));
        assert!(has_rs, "Expected to find .rs file");
        assert!(has_py, "Expected to find .py file");

        // Test with ignore patterns
        let all_extensions = None;
        let ignores = vec!["node_modules".to_string()];
        let result = fs_interface
            .get_files_to_scan(dir_path, &all_extensions, ignores)
            .unwrap();

        // Should find files without going into node_modules
        assert!(
            result
                .iter()
                .all(|p| !p.to_str().unwrap().contains("node_modules")),
            "Should not include files from ignored directories"
        );
    }

    #[test]
    fn test_get_file_extension() {
        let fs_interface = DefaultFileSystemInterface::new();

        // Test with various paths
        let rust_path = Path::new("/path/to/file.rs");
        assert_eq!(
            fs_interface.get_file_extension(rust_path),
            Some("rs".to_string())
        );

        let no_ext_path = Path::new("/path/to/file");
        assert_eq!(fs_interface.get_file_extension(no_ext_path), None);

        let uppercase_ext_path = Path::new("/path/to/file.RS");
        assert_eq!(
            fs_interface.get_file_extension(uppercase_ext_path),
            Some("rs".to_string())
        );

        let hidden_file_path = Path::new("/.gitignore");
        assert_eq!(fs_interface.get_file_extension(hidden_file_path), None);

        let multi_dot_path = Path::new("/path/to/archive.tar.gz");
        assert_eq!(
            fs_interface.get_file_extension(multi_dot_path),
            Some("gz".to_string())
        );
    }
}
