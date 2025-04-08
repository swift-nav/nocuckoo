use std::error::Error;
use std::path::{Path, PathBuf};
use std::fs;
use walkdir::WalkDir;

/// Interface for file system operations
pub trait FileSystemInterface: Send + Sync {
    /// Reads a file into a string
    fn read_file(&self, path: &Path) -> Result<String, Box<dyn Error>>;
    
    /// Gets a list of files to scan based on the provided path and file extensions
    fn get_files_to_scan(
        &self, 
        path: &Path, 
        extensions: &Option<Vec<String>>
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
}

impl FileSystemInterface for DefaultFileSystemInterface {
    fn read_file(&self, path: &Path) -> Result<String, Box<dyn Error>> {
        let content = fs::read_to_string(path)?;
        Ok(content)
    }
    
    fn get_files_to_scan(
        &self, 
        path: &Path, 
        extensions: &Option<Vec<String>>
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
            .filter(|e| e.file_type().is_file()) {
                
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