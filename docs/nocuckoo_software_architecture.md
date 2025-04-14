# Nocuckoo Software Architecture

## Introduction and Goals

Nocuckoo is a command-line tool for scanning source code files to detect and extract license information. It helps developers and organizations maintain compliance by identifying licenses in their codebase.

### Requirements Overview

**Functional Requirements:**
- Scan source code files for license information
- Highly configurable file extensions and ignore patterns
- Whitelist support for accepted licenses
- Generate reports in multiple formats (stdout, JSON, HTML)
- Save scan results to output files

**Non-Functional Requirements:**
- Performance focused (scans 10,000 files in < 30s)
- Support cross-platform operation (primarily Linux, macOS)
- Integrate easily with CI/CD pipelines

### Quality Goals

1. **Accuracy** - Correctly identify license information in source files
2. **Performance** - Process large codebases efficiently
3. **Usability** - Intuitive command-line interface
4. **Extensibility** - Easy to add new license patterns and output formats
5. **Integration** - Seamlessly integrate with CI/CD and other tools

## Architecture Constraints

**Technical Constraints:**
- Implemented in Rust for performance and correctness
- Cross-platform support for Linux and macOS
- Uses Cargo for building and package management

**Development Conventions:**
- Follows Rust standard style guide with rustfmt
- Comprehensive test coverage (>90% goal)

## Context and Scope

### Business Context

```mermaid
flowchart TD
    User([Users]) -->|provides paths to scan| NoCuckoo[nocuckoo]
    NoCuckoo -->|generates reports| User
    SourceCode[(Source Code Files)] -->|are scanned by| NoCuckoo
    CI([CI/CD Pipeline]) -->|automated scanning| NoCuckoo
    NoCuckoo -->|compliance reports| CI
    LicenseDB[(License Pattern Database)] -->|provides patterns| Detectors[Detector Implementations]
    Detectors -->|used by| NoCuckoo
```

### Technical Context

Nocuckoo operates as a command-line tool interfacing with the file system and producing output in various formats (stdout, JSON, HTML) through trait-based abstractions.

## Solution Strategy

### Core Trait Design

Nocuckoo implements a trait-based design to embrace the open-closed principle:

```mermaid
classDiagram
    class Detector {
        <<trait>>
        +detect(content: &str, context: &DetectionContext) -> Result<Vec<DetectionResult>, Error>
        +name() -> String
        +description() -> String
    }
    
    class LicenseDetector {
        +detect(content: &str, context: &DetectionContext) -> Result<Vec<DetectionResult>, Error>
        +name() -> String
        +description() -> String
        -licenses: HashMap<String, License>
    }
    
    class CopyrightDetector {
        +detect(content: &str, context: &DetectionContext) -> Result<Vec<DetectionResult>, Error>
        +name() -> String
        +description() -> String
        -patterns: Vec<Regex>
    }
    
    class ReportGenerator {
        <<trait>>
        +generate(results: &ScanResults) -> Result<String, Error>
        +format_type() -> OutputFormat
    }
    
    class StdoutReportGenerator {
        +generate(results: &ScanResults) -> Result<String, Error>
        +format_type() -> OutputFormat
    }
    
    class JsonReportGenerator {
        +generate(results: &ScanResults) -> Result<String, Error>
        +format_type() -> OutputFormat
    }
    
    class HtmlReportGenerator {
        +generate(results: &ScanResults) -> Result<String, Error>
        +format_type() -> OutputFormat
    }
    
    class FileSystemInterface {
        <<trait>>
        +read_file_header(&self, path: &Path) -> Result<String, Error>
        +get_files_to_scan(&self, path: &Path, extensions: &Option<Vec<String>>, ignores: Vec<String>) -> Result<Vec<PathBuf>, Error>
        +get_file_extension(&self, path: &Path) -> Option<String>
    }
    
    class Scanner {
        <<trait>>
        +scan(&self, config: &ScannerConfig) -> Result<ScanResults, Error>
    }
    
    Detector <|.. LicenseDetector
    Detector <|.. CopyrightDetector
    ReportGenerator <|.. StdoutReportGenerator
    ReportGenerator <|.. JsonReportGenerator
    ReportGenerator <|.. HtmlReportGenerator
    Scanner --> Detector : uses
    Scanner --> FileSystemInterface : uses
    Scanner --> ReportGenerator : uses
```

### Top-Level Decomposition

1. **CLI Interface Layer**: Handles command-line arguments and user interaction
2. **Scanner Core**: Manages the scanning process and coordinates components through trait interfaces
3. **Detector System**: Implements detection logic through the `Detector` trait with concrete implementations
4. **File System Interface**: Abstracts file system operations and traversal
5. **Report Generation System**: Transforms scan results through the `ReportGenerator` trait

## Building Block View

### Overall System

```mermaid
graph TD
    subgraph "Nocuckoo System"
        CLI[CLI Interface]
        Scanner[Scanner Core]
        FSI[File System Interface]
        DetectorSystem[Detector System]
        ReportGen[Report Generators]
        
        CLI --> Scanner
        Scanner --> FSI
        Scanner --> DetectorSystem
        Scanner --> ReportGen
    end

    User((User)) --> CLI
    FSI --> Files[(Source Files)]
    ReportGen --> Reports[(Reports)]
    LicenseDB[(License Database)] --> DetectorSystem
```

### Key Components

**CLI Interface:**
- Argument Parser: Parses command line arguments using Clap framework
- Configuration Builder: Constructs ScannerConfig from parsed arguments
- User Output Handler: Manages user interaction and error reporting

**Scanner Core:**
- ScannerCore: Implements the Scanner trait to coordinate the scanning process
- DetectorRegistry: Manages registered detector implementations
- Parallel Processing: Uses rayon thread pool for concurrent file processing
- Results Collector: Aggregates scan results from multiple files

**Detector System:**
- Detector trait: Defines the interface for all detector implementations
- LicenseDetector: Implements license pattern matching using fingerprints
- CopyrightDetector: Implements copyright notice detection using regex patterns

**File System Interface:**
- FileSystemInterface trait: Abstracts file system operations
- DefaultFileSystemInterface: Standard implementation for file system operations 
- File Traversal: Uses the ignore crate for .gitignore-aware directory walking
- File Content Reading: Efficiently reads file headers for analysis

**Report Generators:**
- ReportGenerator trait: Defines the interface for all report generators
- ReportGeneratorFactory: Creates appropriate generator based on OutputFormat
- StdoutReportGenerator: Command-line output formatting
- JsonReportGenerator: JSON output formatting for machine consumption
- HtmlReportGenerator: HTML report formatting for human readability

## Runtime View

### Basic File License Scanning

```mermaid
sequenceDiagram
    actor User
    participant CLI as CLI Interface
    participant Scanner as Scanner Core
    participant FileSystem as File System Interface
    participant DetectorRegistry as Detector Registry
    participant Detector as Detector Implementation
    participant Report as Report Generator
    
    User->>CLI: Execute nocuckoo with file path
    CLI->>Scanner: scan(paths, config)
    Scanner->>FileSystem: get_files_to_scan(path, extensions, ignores)
    FileSystem-->>Scanner: list of file paths
    
    loop For each file
        Scanner->>FileSystem: read_file_header(path)
        FileSystem-->>Scanner: file content
        
        loop For each detector
            Scanner->>Detector: detect(content, context)
            Detector-->>Scanner: detection results
        end
        
        Scanner->>Scanner: aggregate results
    end
    
    Scanner->>Report: generate(results)
    Report-->>Scanner: formatted report
    Scanner-->>CLI: scan results
    CLI-->>User: Display results
```

### Recursive Directory Scanning

For directories, the system iterates through each file, applying the detection process to each one before aggregating results and generating a comprehensive report.

## Deployment View

Nocuckoo is deployed as a standalone command-line tool in two primary contexts:
1. **Local Developer Environment**: For individual developers to check license compliance
2. **CI/CD Pipeline**: For automated checks during the build process

```mermaid
flowchart TD
    subgraph "CI/CD Environment"
        BuildJob[Build Job]
        NoCuckoo[nocuckoo binary]
        SourceCode[(Repository Checkout)]
        ReportStorage[(Artifact Storage)]
    end
    
    BuildJob -->|executes| NoCuckoo
    NoCuckoo -->|scans| SourceCode
    NoCuckoo -->|generates| ReportStorage
    NoCuckoo -->|status code| BuildJob
```

## Cross-cutting Concepts

### Domain Concepts

**License Detection:**
```mermaid
classDiagram
    class License {
        +name: String
        +id: String
        +text: String
        +fingerprint: HashSet<String>
    }
    
    class DetectionResult {
        +message: String
        +detector: String
        +whitelisted: boolean
    }
    
    class ScanResult {
        +filePath: String
        +detections: DetectionResult[]
        +fileType: String
        +errorMessage: String?
    }
    
    class ScanResults {
        +path: String
        +timestamp: DateTime
        +totalFilesScanned: int
        +totalDetections: int
        +scanDurationSeconds: float
        +whitelist: String[]
        +noncompliantFiles: int
        +results: ScanResult[]
    }
    
    class Detector {
        <<trait>>
        +detect(content: &str, context: &DetectionContext) -> Result<Vec<DetectionResult>, Error>
        +name() -> String
        +description() -> String
    }
    
    ScanResults "1" o-- "*" ScanResult
    ScanResult "1" o-- "*" DetectionResult
    Detector ..> DetectionResult : produces
```

### Technical Concepts

**Error Handling:**
- Uses Rust's Result and Option types for comprehensive error handling
- Errors are propagated up the call stack and converted to user-friendly messages

**Concurrency Model:**
- Employs a thread pool for processing files in parallel
- Thread count optimized based on available CPU cores
- Detector implementations are required to be thread-safe

## Key Architecture Decisions

1. **Rust Programming Language**: Chosen for performance, memory safety, and cross-platform capabilities
2. **Trait-based Design**: Uses traits for detectors and report generators to enable extensibility following the open-closed principle
3. **Hybrid Pattern Matching**: Combines optimized pattern matching with sophisticated analysis for edge cases in detector implementations
4. **Work Stealing Thread Pool**: Implements parallel processing for large codebases

## Glossary

| Term | Definition |
|------|------------|
| Detector | A component implementing the Detector trait that identifies specific aspects in source code |
| License Detection | The automated process of identifying and extracting license information from source code files |
| License Pattern | A template or signature used to identify a specific license type |
| Report Generator | A component implementing the ReportGenerator trait that formats scan results |
| False Positive | Incorrectly identifying a license where none exists |
| False Negative | Failing to identify a license that is present in the code |
| Open-Closed Principle | Software entities should be open for extension but closed for modification |