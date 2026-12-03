use std::path::Path;

use crate::shared::faults::{AppError, AppResult};

pub const FILE: &str = "solver/solver.yaml";
pub const GATE: &str = "/gocaptcha";

pub struct Oracle {
    base: String,
}

impl Oracle {
    pub fn url(&self) -> &str {
        &self.base
    }

    pub fn gate(&self) -> String {
        let root = self.base.trim_end_matches('/');
        if root.ends_with(GATE) {
            return root.to_string();
        }
        format!("{}{}", root, GATE)
    }

    pub fn read(root: &Path) -> AppResult<Oracle> {
        let path = root.join(FILE);
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                return Err(AppError::settings(format!(
                    "{} is missing so the solver address is unknown",
                    FILE
                )))
            }
            Err(err) => {
                return Err(AppError::settings(format!(
                    "{} could not be read: {}",
                    FILE, err
                )))
            }
        };
        Oracle::parse(&text)
    }

    pub fn parse(text: &str) -> AppResult<Oracle> {
        let mut url = String::new();
        let mut in_block = false;
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if !line.starts_with(' ') && !line.starts_with('\t') {
                in_block = trimmed == "solver:";
                continue;
            }
            if !in_block {
                continue;
            }
            let (key, rest) = match trimmed.split_once(':') {
                Some(pair) => pair,
                None => continue,
            };
            if key.trim() == "url" {
                url = rest
                    .trim()
                    .trim_matches('"')
                    .trim_matches('\'')
                    .trim_end_matches('/')
                    .to_string();
            }
        }
        if url.is_empty() {
            return Err(AppError::settings(format!(
                "{} carries no solver url so the run cannot start",
                FILE
            )));
        }
        Ok(Oracle { base: url })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_address_is_read_from_the_block() {
        let oracle = Oracle::parse("solver:\n  url: https://example.test/gocaptcha\n").unwrap();
        assert_eq!(oracle.url(), "https://example.test/gocaptcha");
    }

    #[test]
    fn a_trailing_slash_is_dropped() {
        let oracle = Oracle::parse("solver:\n  url: https://example.test/gocaptcha/\n").unwrap();
        assert_eq!(oracle.url(), "https://example.test/gocaptcha");
    }

    #[test]
    fn an_empty_block_is_refused() {
        assert!(Oracle::parse("solver:\n  url: \n").is_err());
        assert!(Oracle::parse("other:\n  url: https://example.test\n").is_err());
    }
}
