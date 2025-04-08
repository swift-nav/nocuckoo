# Nocuckoo Software Architecture

## Introduction and Goals

Nocuckoo is a command-line tool for scanning source code files to detect and extract license information. It helps developers and organizations maintain compliance by identifying licenses in their codebase.

### Requirements Overview

**Functional Requirements:**
- Scan source code files for license information
- Support recursive directory scanning
- Generate reports in multiple formats (stdout, JSON, HTML)
- Filter files by extension
- Save scan results to output files

**Non-Functional Requirements:**
- Perform scans with minimal performance impact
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
- Implemented in Rust for performance and safety
- Cross-platform support for Linux and macOS
- Uses Cargo for building and package management

**Development Conventions:**
- Follows Rust standard style guide with rustfmt
- Comprehensive test coverage (>80% goal)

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
        +detect(content: &str, context: &DetectionContext) -> DetectionResult
        +name() -> String
        +description() -> String
    }
    
    class LicenseDetector {
        +detect(content: &str, context: &DetectionContext) -> DetectionResult
        +name() -> String
        +description() -> String
        -licenseDB: LicenseDatabase
    }
    
    class CopyrightDetector {
        +detect(content: &str, context: &DetectionContext) -> DetectionResult
        +name() -> String
        +description() -> String
        -patternDB: PatternDatabase
    }
    
    class ReportGenerator {
        <<trait>>
        +generate(results: &ScanResults) -> String
        +format_type() -> OutputFormat
    }
    
    class StdoutReportGenerator {
        +generate(results: &ScanResults) -> String
        +format_type() -> OutputFormat
    }
    
    class JsonReportGenerator {
        +generate(results: &ScanResults) -> String
        +format_type() -> OutputFormat
    }
    
    class HtmlReportGenerator {
        +generate(results: &ScanResults) -> String
        +format_type() -> OutputFormat
    }
    
    class LicenseDatabase {
        +findMatch(text: &str) -> Option<License>
        +getAllLicenses() -> Vec<License>
    }
    
    Detector <|.. LicenseDetector
    Detector <|.. CopyrightDetector
    LicenseDetector --> LicenseDatabase
    ReportGenerator <|.. StdoutReportGenerator
    ReportGenerator <|.. JsonReportGenerator
    ReportGenerator <|.. HtmlReportGenerator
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
- Configuration Builder: Constructs scan configuration from parsed arguments
- User Output Handler: Manages user interaction and error reporting

**Scanner Core:**
- Scan Orchestrator: Coordinates the scanning process
- File Processor: Handles file reading and content preparation
- Detector Registry: Manages and dispatches to registered detector implementations
- Results Collector: Aggregates scan results from multiple files

**Detector System:**
- Detector Registry: Maintains registered detector implementations
- License Detector: Implements Detector trait for license identification
- Copyright Detector: Implements Detector trait for copyright holder identification
- License Database: Provides patterns and rules to detector implementations

**Report Generators:**
- Format Selector: Determines which generator to use based on output format
- Implementations: StdoutGenerator, JsonGenerator, HtmlGenerator

## Runtime View

### Basic File License Scanning

```mermaid
sequenceDiagram
    actor User
    participant CLI as CLI Interface
    participant Scanner as Scanner Core
    participant FileSystem as File System Interface
    participant DetectorRegistry as Detector Registry
    participant LicenseDetector as License Detector
    participant LicenseDB as License Database
    participant Report as Report Generator
    
    User->>CLI: Execute nocuckoo with file path
    CLI->>Scanner: scan(path, config)
    Scanner->>FileSystem: get_file(path)
    FileSystem-->>Scanner: file content
    Scanner->>DetectorRegistry: get_detectors()
    DetectorRegistry-->>Scanner: detector instances
    
    loop For each detector
        Scanner->>LicenseDetector: detect(content, context)
        LicenseDetector->>LicenseDB: findMatch(content)
        LicenseDB-->>LicenseDetector: license information
        LicenseDetector-->>Scanner: detection result
    end
    
    Scanner->>Report: generate_report(results, format)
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
        +type: LicenseType
        +text: String
        +url: String
    }
    
    class LicenseMatch {
        +license: License
        +confidence: float
        +startLine: int
        +endLine: int
        +matchedText: String
    }
    
    class ScanResult {
        +filePath: String
        +licenseMatches: LicenseMatch[]
        +fileType: String
        +errorMessage: String?
    }
    
    class Detector {
        <<trait>>
        +detect(content: &str) -> DetectionResult
    }
    
    ScanResult "1" o-- "*" LicenseMatch
    LicenseMatch --> "1" License
    Detector ..> LicenseMatch : produces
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

## Quality Requirements

**Primary Quality Scenarios:**

1. **License Detection Accuracy**: >80% accurate identification of common licenses
2. **Performance**: Process >10,000 files in under 60 seconds on standard hardware
3. **Error Handling**: Gracefully handle invalid files and paths with clear error messages
4. **Cross-Platform**: Consistent operation across Linux and macOS environments
5. **Extensibility**: New detectors and report generators can be added without modifying existing code

## Risks and Technical Debts

**High Priority Risks:**
- License detection accuracy for uncommon or modified licenses
- Performance on very large codebases
- Initial license database completeness

**Technical Debts:**
- Placeholder scanner logic needing implementation
- Limited initial detector implementations
- Limited initial file type support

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