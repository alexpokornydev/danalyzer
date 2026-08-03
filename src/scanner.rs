use std::fs;
use std::path::Path;

pub struct FileInfo{
    pub name: String,
    pub path: String,
    pub size: u64,
    pub is_dir: bool,
    pub extension: Option<String>,
}

pub fn scan(path: &Path) -> Vec<FileInfo> {
    let mut files: Vec<FileInfo> = Vec::new();

    let read_dir = fs::read_dir(path).unwrap();

    for entry in read_dir {
        let entry = entry.unwrap();
        let metadata = fs::metadata(entry.path()).unwrap();
        let size = metadata.len();

        files.push(FileInfo {
            name: entry.file_name().to_string_lossy().to_string(),
            path: entry.path().to_string_lossy().to_string(),
            size,
            is_dir: metadata.is_dir(),
            extension: entry.path().extension().map(|ext| ext.to_string_lossy().to_string()),
        });

        if metadata.is_dir() == true {
            let sub_files = scan(entry.path().as_path());
            files.extend(sub_files);
        } else {}
    }

    files
}

