use serde_json::{json, Value};

use crate::config::endpoints::{GRAPH, ORIGIN, REFERER};
use crate::shared::faults::{AppError, AppResult};

const SEND: &str = r#"mutation MutationSendEmailVerificationCode($email:String!,$captchaKey:String!,$captchaPoint:String!,$purpose:EmailVerificationPurpose!){mutationSendEmailVerificationCode(email:$email,captchaKey:$captchaKey,captchaPoint:$captchaPoint,purpose:$purpose){result data}}"#;

const VERIFY: &str = r#"mutation MutationVerifyEmailVerificationCode($email:String,$verificationCode:String,$purpose:EmailVerificationPurpose!){mutationVerifyEmailVerificationCode(email:$email,verificationCode:$verificationCode,purpose:$purpose){result data}}"#;

pub async fn send_code(
    client: &reqwest::Client,
    email: &str,
    captcha_key: &str,
    captcha_point: &str,
) -> AppResult<String> {
    let variables = json!({
        "email": email,
        "captchaKey": captcha_key,
        "captchaPoint": captcha_point,
        "purpose": "REGISTER",
    });
    let data = call(client, SEND, &variables).await?;
    let result = data
        .pointer("/mutationSendEmailVerificationCode/result")
        .and_then(|item| item.as_str())
        .unwrap_or("")
        .to_string();
    if !result.to_ascii_lowercase().contains("success") {
        return Err(AppError::refused(format!(
            "the verification code was refused with result {}",
            result
        )));
    }
    Ok(result)
}

#[allow(dead_code)]
pub async fn verify_code(client: &reqwest::Client, email: &str, code: &str) -> AppResult<String> {
    let variables = json!({
        "email": email,
        "verificationCode": code,
        "purpose": "REGISTER",
    });
    let data = call(client, VERIFY, &variables).await?;
    let result = data
        .pointer("/mutationVerifyEmailVerificationCode/result")
        .and_then(|item| item.as_str())
        .unwrap_or("")
        .to_string();
    if !result.to_ascii_lowercase().contains("success") {
        return Err(AppError::refused(format!(
            "the email code was refused with result {}",
            result
        )));
    }
    Ok(result)
}

pub async fn call(client: &reqwest::Client, query: &str, variables: &Value) -> AppResult<Value> {
    let body = json!({ "query": query, "variables": variables }).to_string();
    let response = client
        .post(GRAPH)
        .header("origin", ORIGIN)
        .header("referer", REFERER)
        .body(body)
        .send()
        .await
        .map_err(|err| AppError::link(format!("the graph call did not complete: {}", err)))?;
    let status = response.status().as_u16();
    let text = response.text().await.unwrap_or_default();
    if status != 200 {
        return Err(AppError::refused(format!(
            "the graph endpoint answered with status {}",
            status
        )));
    }
    let reply: Value = serde_json::from_str(&text)
        .map_err(|_| AppError::refused("the graph reply could not be read"))?;
    if let Some(errors) = reply.get("errors").and_then(|item| item.as_array()) {
        if let Some(first) = errors.first() {
            let message = first
                .get("message")
                .and_then(|item| item.as_str())
                .unwrap_or("the graph call was refused");
            return Err(AppError::refused(message.to_string()));
        }
    }
    reply
        .get("data")
        .cloned()
        .ok_or_else(|| AppError::refused("the graph reply carried no data"))
}
