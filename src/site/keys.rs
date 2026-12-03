use serde_json::{json, Value};

use crate::config::endpoints::{KEYS, KEY_NAME, LOGIN, ORIGIN, REFERER};
use crate::shared::faults::{AppError, AppResult};

const EXPIRY_SECONDS: i64 = 2_592_000;
const MODELS: &str = "deepseek/deepseek-v4.1-flash-1017-free";

pub struct Issued {
    pub id: String,
    pub secret: String,
    pub session: String,
    pub account_number: String,
}

pub async fn create(client: &reqwest::Client, token: &str, account: &str) -> AppResult<Issued> {
    let login = json!({ "token": token, "userId": account });
    let response = client
        .post(LOGIN)
        .header("origin", ORIGIN)
        .header("referer", REFERER)
        .body(login.to_string())
        .send()
        .await
        .map_err(|err| AppError::link(format!("the login request did not complete: {}", err)))?;
    let status = response.status().as_u16();
    let text = response.text().await.unwrap_or_default();
    if status != 200 {
        return Err(AppError::refused(format!(
            "the login endpoint answered with status {}",
            status
        )));
    }
    let reply: Value = serde_json::from_str(&text)
        .map_err(|_| AppError::refused("the login reply could not be read"))?;
    if reply.get("success").and_then(|item| item.as_bool()) != Some(true) {
        let message = reply
            .get("message")
            .and_then(|item| item.as_str())
            .unwrap_or("the login request was refused");
        return Err(AppError::refused(message.to_string()));
    }
    let block = reply
        .get("data")
        .ok_or_else(|| AppError::refused("the login reply carried no payload"))?;
    let bearer = block
        .get("pbdToken")
        .and_then(|item| item.as_str())
        .unwrap_or("")
        .to_string();
    if bearer.is_empty() {
        return Err(AppError::refused("the login reply carried no token"));
    }
    let session = block
        .get("cliToken")
        .and_then(|item| item.as_str())
        .unwrap_or("")
        .to_string();
    let account_number = block
        .get("id")
        .map(|item| item.to_string().trim_matches('"').to_string())
        .unwrap_or_default();

    let payload = json!({
        "name": KEY_NAME,
        "remain_quota": 0,
        "remain_quota_dollar": 0,
        "expired_time": chrono::Utc::now().timestamp() + EXPIRY_SECONDS,
        "unlimited_quota": true,
        "model_limits_enabled": true,
        "model_limits": MODELS,
        "allow_ips": "",
        "group": "",
        "cross_group_retry": false,
    });
    let response = client
        .post(KEYS)
        .header("authorization", format!("Bearer {}", bearer))
        .header("tokenrouter-user", &account_number)
        .header("cookie", format!("session={}", session))
        .header("origin", ORIGIN)
        .header("referer", REFERER)
        .body(payload.to_string())
        .send()
        .await
        .map_err(|err| AppError::link(format!("the key request did not complete: {}", err)))?;
    let status = response.status().as_u16();
    let text = response.text().await.unwrap_or_default();
    if status != 200 {
        return Err(AppError::refused(format!(
            "the key endpoint answered with status {}",
            status
        )));
    }
    let reply: Value = serde_json::from_str(&text)
        .map_err(|_| AppError::refused("the key reply could not be read"))?;
    if reply.get("success").and_then(|item| item.as_bool()) != Some(true) {
        let message = reply
            .get("message")
            .and_then(|item| item.as_str())
            .unwrap_or("the key request was refused");
        return Err(AppError::refused(message.to_string()));
    }
    let secret = reply
        .pointer("/data/key")
        .and_then(|item| item.as_str())
        .unwrap_or("")
        .to_string();
    if secret.is_empty() {
        return Err(AppError::refused("the key reply carried no secret"));
    }
    let id = reply
        .pointer("/data/id")
        .map(|item| item.to_string().trim_matches('"').to_string())
        .unwrap_or_default();
    Ok(Issued {
        id,
        secret,
        session,
        account_number,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_reply_reads_the_secret() {
        let reply = json!({ "success": true, "data": { "id": 7, "key": "sk-test" } });
        assert_eq!(reply.pointer("/data/key").unwrap(), "sk-test");
        assert_eq!(reply.pointer("/data/id").unwrap().to_string(), "7");
    }
}
