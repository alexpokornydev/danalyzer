use std::collections::HashMap;

use crate::scanner::FileInfo;

pub struct AnalysisResult {
    pub file_count: usize,
    pub dir_count: usize,
    pub total_size: u64,
    pub extension_count: HashMap<String, usize>,
}

pub fn analyze(files: Vec<FileInfo>) -> AnalysisResult {
    let mut file_count = 0;
    let mut dir_count = 0;
    let mut total_size = 0;
    let mut extension_count = HashMap::new();

    for file in files {
        if file.is_dir {
            dir_count += 1;
        } else {
            file_count += 1;
            total_size += file.size;

            if let Some(extension) = file.extension {
                *extension_count.entry(extension).or_insert(0) += 1;
            }
        }
    }

    AnalysisResult { file_count, dir_count, total_size, extension_count}
}