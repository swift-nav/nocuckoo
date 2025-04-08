# nocuckoo

<center>

![nocuckoo](docs/nocuckoo.png)

</center>

A command-line tool for scanning source code files to detect and extract license information. This tool helps developers and organizations maintain compliance by identifying licenses in their codebase.

The name is inspired by the cuckoo bird, a brood parasite that lays its eggs in other birds' nests. Similarly, developers want to avoid incorporating foreign work into their products unknowingly. The name also refers to avoiding being "cuckoo" (foolish) by monitoring third-party license usage across a codebase.

## Features

- Scan source code files for license information
- Support for multiple output formats:
  - Standard output (stdout) for human-readable results
  - JSON output for programmatic processing
  - HTML output for web-based viewing and sharing
- Recursive directory scanning
- Configurable file extensions and patterns
- Support for common license formats and headers

## Installation

```bash
# Clone the repository
git clone https://github.com/yourusername/nocuckoo.git
cd nocuckoo

# Build the project
cargo build --release
```

## Usage

Basic usage:
```bash
nocuckoo [path] [options]
```

### Options

- `--output-format`: Choose output format (stdout, json, html)
- `--recursive`: Scan directories recursively
- `--extensions`: Specify file extensions to scan (comma-separated)
- `--output-file`: Save output to a file

### Examples

Scan a single file:
```bash
nocuckoo path/to/file.rs
```

Scan a directory recursively with JSON output:
```bash
nocuckoo path/to/directory --recursive --output-format json
```

Generate HTML report:
```bash
nocuckoo path/to/directory --output-format html --output-file report.html
```

## Output Formats

### Standard Output
```
File: example.py
License: MIT License
Location: Lines 1-20
```

### JSON Output
```json
{
  "files": [
    {
      "path": "example.py",
      "license": "MIT License",
      "location": {
        "start_line": 1,
        "end_line": 20
      }
    }
  ]
}
```

### HTML Output
Generates a formatted HTML report with:
- File listing
- License information
- Search and filter capabilities
- Export options

## License

TBD

## Attribution

This software is using the license database from [SPDX](https://github.com/spdx/license-list-data).