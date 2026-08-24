# danalyzer

**danalyzer** is a fast CLI filesystem analyzer written in Rust.

It recursively scans directories and provides useful information about the filesystem, including file count, directory count, total size, and file extension statistics.

## Features

* Recursive directory scanning
* File and directory detection
* File count
* Directory count
* Total filesystem size
* File extension statistics
* Extension statistics sorted by occurrence
* Human-readable size units (`B`, `KB`, `MB`, `GB`, `TB`)
* Simple CLI interface
* Built with Rust

## Installation

### From source

Clone the repository:

```bash
git clone https://github.com/alexpokornydev/danalyzer.git
cd danalyzer
```

Build the release version:

```bash
cargo build --release
```

The binary will be available at:

```text
target/release/danalyzer
```

You can optionally install it system-wide:

```bash
sudo cp target/release/danalyzer /usr/local/bin/danalyzer
```

### Arch Linux / AUR

An Arch Linux package is planned.

Once available, danalyzer will be installable using:

```bash
yay -S danalyzer
```

## Usage

### Help

```bash
danalyzer --help
```

### Version

```bash
danalyzer --version
```

### Scan a directory

```bash
danalyzer --scan .
```

You can also specify another path:

```bash
danalyzer --scan ./src
```

## Example

```text
Analyzer - Filesystem Analyzer

Results:
    Files: 28222
    Directories: 2435
    Total size: 809.56 MB

File Extensions:
    .js         10993
    .map         5916
    .ts          3444
    .mjs         2811
    .md          1044
    .json         907
    .cjs          251
```

## Project Structure

```text
src/
├── main.rs
├── scanner.rs
├── analyzer.rs
└── output.rs
```

### `scanner.rs`

Responsible for filesystem traversal and collecting information about files and directories.

### `analyzer.rs`

Processes the collected `FileInfo` data and calculates statistics such as file count, directory count, total size, and extension frequency.

### `output.rs`

Handles CLI output, help/version information, errors, and formatted analysis results.

### `main.rs`

Handles CLI arguments and connects the scanner, analyzer, and output modules.

## Tech Stack

* **Rust**
* `std::fs`
* `std::path`
* `HashMap`
* Cargo

## Development

Clone the repository:

```bash
git clone https://github.com/YOUR_USERNAME/danalyzer.git
cd danalyzer
```

Run in development mode:

```bash
cargo run -- --scan .
```

Check the project:

```bash
cargo check
```

Build a release:

```bash
cargo build --release
```

## Roadmap

* [x] Basic filesystem scanning
* [x] Recursive directory scanning
* [x] File and directory counting
* [x] Total size calculation
* [x] File extension statistics
* [x] Human-readable output
* [x] Sorted extension statistics
* [ ] Better error handling
* [ ] More CLI options
* [ ] Improved output formatting
* [ ] Arch Linux package
* [ ] AUR package

## License

This project is licensed under the MIT License.
