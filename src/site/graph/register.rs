use serde_json::json;

use crate::shared::faults::{AppError, AppResult};
use crate::site::graph::auth::call;

const REGISTER: &str = r#"mutation EmailRegister($email:String!,$password:String!,$verificationCode:String!,$captchaToken:String!){emailRegister(email:$email,password:$password,verificationCode:$verificationCode,captchaToken:$captchaToken){result status data}}"#;

pub struct Token {
    pub value: String,
    pub account: String,
}

pub async fn email_register(
    client: &reqwest::Client,
    email: &str,
    password: &str,
    code: &str,
    captcha_token: &str,
) -> AppResult<Token> {
    let variables = json!({
        "email": email,
        "password": password,
        "verificationCode": code,
        "captchaToken": captcha_token,
    });
    let data = call(client, REGISTER, &variables).await?;
    if std::env::var("REG_DEBUG").is_ok() {
        eprintln!("REGDBG {}", data);
    }
    let block = data
        .get("emailRegister")
        .ok_or_else(|| AppError::refused("the register reply carried no payload"))?;

    let result = block
        .get("result")
        .and_then(|item| item.as_str())
        .unwrap_or("");
    if !result.to_ascii_lowercase().contains("success") {
        let status = block
            .get("status")
            .and_then(|item| item.as_str())
            .unwrap_or("");
        return Err(AppError::refused(format!(
            "the register step was refused with {} {}",
            result, status
        )));
    }

    let value = block
        .pointer("/data/token")
        .and_then(|item| item.as_str())
        .unwrap_or("")
        .to_string();
    if value.is_empty() {
        return Err(AppError::refused("the register reply carried no token"));
    }
    let account = block
        .pointer("/data/userId")
        .map(|item| item.to_string().trim_matches('"').to_string())
        .filter(|item| !item.is_empty())
        .unwrap_or_else(|| tail_of(&value));

    Ok(Token { value, account })
}

fn tail_of(token: &str) -> String {
    let chars: Vec<char> = token.chars().collect();
    let start = chars.len().saturating_sub(12);
    chars[start..].iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tail_is_twelve_characters() {
        assert_eq!(tail_of("abcdefghijklmnop"), "efghijklmnop");
    }

    #[test]
    fn a_short_token_is_taken_whole() {
        assert_eq!(tail_of("abc"), "abc");
    }

    #[test]
    fn a_success_block_reads_the_token() {
        let block = json!({ "result": "SUCCESS", "data": { "token": "jwt", "userId": "42" } });
        let token = block
            .pointer("/data/token")
            .and_then(|item| item.as_str())
            .unwrap();
        assert_eq!(token, "jwt");
        assert_eq!(block.pointer("/data/userId").unwrap(), "42");
    }
}
