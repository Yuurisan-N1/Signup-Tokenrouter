use std::path::Path;

use crate::shared::faults::{AppError, AppResult};

pub const FILE: &str = "Apikey.txt";

pub fn append(root: &Path, secret: &str) -> AppResult<()> {
    let path = root.join(FILE);
    let mut text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(err) => {
            return Err(AppError::settings(format!(
                "Apikey.txt could not be read: {}",
                err
            )))
        }
    };
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(secret);
    text.push('\n');
    std::fs::write(&path, text)
        .map_err(|err| AppError::settings(format!("Apikey.txt could not be written: {}", err)))
}

pub fn read(root: &Path) -> Vec<String> {
    match std::fs::read_to_string(root.join(FILE)) {
        Ok(text) => text
            .lines()
            .map(|line| line.trim().to_string())
            .filter(|line| !line.is_empty())
            .collect(),
        Err(_) => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("tokenrouter-key-{}-{}", std::process::id(), name));
        let _ = std::fs::create_dir_all(&dir);
        dir
    }

    #[test]
    fn two_keys_land_on_two_lines() {
        let dir = scratch("append");
        let _ = std::fs::remove_file(dir.join(FILE));
        append(&dir, "first-placeholder").unwrap();
        append(&dir, "second-placeholder").unwrap();
        let lines = read(&dir);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[1], "second-placeholder");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_missing_file_reads_empty() {
        let dir = scratch("missing");
        let _ = std::fs::remove_file(dir.join(FILE));
        assert!(read(&dir).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
