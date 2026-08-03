use crate::analyzer::AnalysisResult;

pub fn help() {
    println!("DAnalyzer - Filesystem Analyzer");
    println!();
    println!("USAGE:");
    println!("    analyzer --<COMMAND> [PATH]");
    println!();
    println!("COMMANDS:");
    println!("    scan       Scan a directory");
    println!("    help       Show help information");
    println!("    version    Show version information");
}

pub fn version() {
    println!("Version: 0.0.1");
    println!("Author: Alex Pokorny");
}

pub fn error(message: &str) {
    println!("Error: {message}");
}

pub fn display(result: AnalysisResult) {
    let mut total_size = result.total_size as f64;
    let unit: &str;

    if result.total_size < 1024 {
        unit = "B";
    } else if result.total_size < 1024 * 1024 {
        total_size /= 1024.0;
        unit = "KB";
    } else if result.total_size < 1024 * 1024 * 1024 {
        total_size /= 1024.0 * 1024.0;
        unit = "MB";
    } else if result.total_size < 1024 * 1024 * 1024 * 1024 {
        total_size /= 1024.0 * 1024.0 * 1024.0;
        unit = "GB";
    } else {
        total_size /= 1024.0 * 1024.0 * 1024.0 * 1024.0;
        unit = "TB";
    }

    println!("DAnalyzer - Filesystem Analyzer");
    println!();
    println!("Results:");
    println!("    Files: {}", result.file_count);
    println!("    Directories: {}", result.dir_count);
    println!("    Total size: {:.2} {}", total_size, unit);
    println!();

    println!("File Extensions:");

    let mut extensions: Vec<_> = result.extension_count.iter().collect();

    extensions.sort_by(|a, b| b.1.cmp(a.1));

    for (extension, count) in extensions {
        println!("    .{:<10} {}", extension, count);
    }
}