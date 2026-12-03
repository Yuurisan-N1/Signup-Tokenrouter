use std::path::Path;
use std::sync::OnceLock;

use chrono::Utc;
use serde::{Deserialize, Serialize};

use crate::shared::faults::{AppError, AppResult};
use crate::site::profile::Profile;

pub const FILE: &str = "session.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub email: String,
    pub password: String,
    pub account_id: String,
    pub apikey: String,
    pub apikey_id: String,
    #[serde(default)]
    pub account_number: String,
    #[serde(default)]
    pub session: String,
    pub created_at: String,
    pub profile: Profile,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Vault {
    pub accounts: Vec<Account>,
}

static GUARD: OnceLock<std::sync::Mutex<()>> = OnceLock::new();

pub fn load(root: &Path) -> Vault {
    match std::fs::read_to_string(root.join(FILE)) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
        Err(_) => Vault::default(),
    }
}

pub fn add(root: &Path, account: Account) -> AppResult<()> {
    let guard = GUARD.get_or_init(|| std::sync::Mutex::new(()));
    let _held = guard.lock().unwrap_or_else(|err| err.into_inner());

    let mut vault = load(root);
    vault.accounts.push(account);
    let text = serde_json::to_string_pretty(&vault)
        .map_err(|_| AppError::settings("session.json could not be built"))?;
    std::fs::write(root.join(FILE), text)
        .map_err(|err| AppError::settings(format!("session.json could not be written: {}", err)))
}

pub fn stamp() -> String {
    Utc::now().to_rfc3339()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile() -> Profile {
        Profile {
            user_agent: "agent".to_string(),
            device_id: "aa".to_string(),
            platform: "Win32".to_string(),
            locale: "en-US".to_string(),
            timezone: "Asia/Jakarta".to_string(),
            screen: "1920x1080".to_string(),
            browser: "chrome".to_string(),
        }
    }

    #[test]
    fn two_accounts_are_kept_in_order() {
        let dir = std::env::temp_dir().join(format!("tokenrouter-session-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::remove_file(dir.join(FILE));

        add(
            &dir,
            Account {
                email: "one@example.com".to_string(),
                password: "first-placeholder".to_string(),
                account_id: "1".to_string(),
                apikey: "sk-one".to_string(),
                apikey_id: "1".to_string(),
                account_number: "1".to_string(),
                session: "s".to_string(),
                created_at: stamp(),
                profile: profile(),
            },
        )
        .unwrap();
        add(
            &dir,
            Account {
                email: "two@example.com".to_string(),
                password: "second-placeholder".to_string(),
                account_id: "2".to_string(),
                apikey: "sk-two".to_string(),
                apikey_id: "2".to_string(),
                account_number: "2".to_string(),
                session: "s".to_string(),
                created_at: stamp(),
                profile: profile(),
            },
        )
        .unwrap();

        let vault = load(&dir);
        assert_eq!(vault.accounts.len(), 2);
        assert_eq!(vault.accounts[0].email, "one@example.com");
        assert_eq!(vault.accounts[1].apikey, "sk-two");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_empty_folder_reads_an_empty_vault() {
        let dir = std::env::temp_dir().join(format!("tokenrouter-empty-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::remove_file(dir.join(FILE));
        assert_eq!(load(&dir).accounts.len(), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
