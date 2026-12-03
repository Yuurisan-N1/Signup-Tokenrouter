use std::time::Duration;

use crate::shared::log::text::{blank, clear_live, emit, live};

pub const G: &str = "\x1b[1;32m";
pub const Y: &str = "\x1b[1;33m";
pub const R: &str = "\x1b[1;31m";

pub fn lg(msg: &str) {
    emit(G, msg);
}

pub fn ly(msg: &str) {
    emit(Y, msg);
}

pub fn lr(msg: &str) {
    emit(R, msg);
}

pub fn gap() {
    blank();
}

pub fn status(msg: &str) {
    live(Y, msg);
}

pub fn clear_status() {
    clear_live();
}

pub fn squeeze(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut space = false;
    for ch in input.chars() {
        if ch.is_control() || ch == '\u{feff}' {
            if ch == '\n' || ch == '\r' || ch == '\t' {
                space = true;
            }
            continue;
        }
        if ch.is_whitespace() {
            space = true;
            continue;
        }
        if space && !out.is_empty() {
            out.push(' ');
        }
        space = false;
        out.push(ch);
    }
    out
}

pub fn clean_text(value: &str, fallback: &str) -> String {
    let mut text = String::with_capacity(value.len());
    for ch in value.chars() {
        if "[]|#!@$%^&*()-".contains(ch) {
            text.push(' ');
        } else {
            text.push(ch);
        }
    }
    let text = squeeze(&text);
    if text.is_empty() {
        fallback.to_string()
    } else {
        text
    }
}

pub fn clock(seconds: u64) -> String {
    let days = seconds / 86_400;
    let rest = seconds % 86_400;
    let hours = rest / 3_600;
    let minutes = (rest % 3_600) / 60;
    let secs = rest % 60;
    if days > 0 {
        format!("{}d {:02}:{:02}:{:02}", days, hours, minutes, secs)
    } else {
        format!("{:02}:{:02}:{:02}", hours, minutes, secs)
    }
}

pub fn plural(count: usize, single: &str, many: &str) -> String {
    if count == 1 {
        format!("{} {}", count, single)
    } else {
        format!("{} {}", count, many)
    }
}

pub fn mask_email(address: &str) -> String {
    let (head, tail) = match address.split_once('@') {
        Some(pair) => pair,
        None => return "***".to_string(),
    };
    let mark: String = head.chars().take(2).collect();
    format!("{}*****@{}", mark, tail)
}

pub fn mask_key(key: &str) -> String {
    let chars: Vec<char> = key.chars().collect();
    if chars.len() < 18 {
        return "*".repeat(chars.len().max(3));
    }
    let head: String = chars[..8].iter().collect();
    let tail: String = chars[chars.len() - 10..].iter().collect();
    format!("{}******{}", head, tail)
}

pub async fn countdown(seconds: u64, stop: &std::sync::atomic::AtomicBool) -> bool {
    use std::sync::atomic::Ordering;

    if seconds == 0 {
        return false;
    }
    if !std::io::IsTerminal::is_terminal(&std::io::stdout()) {
        let mut left = seconds;
        while left > 0 {
            if stop.load(Ordering::SeqCst) {
                return true;
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
            left -= 1;
        }
        return false;
    }
    let mut left = seconds;
    while left > 0 {
        if stop.load(Ordering::SeqCst) {
            clear_status();
            return true;
        }
        status(&format!("Next cycle starts in {}", clock(left)));
        tokio::time::sleep(Duration::from_secs(1)).await;
        left -= 1;
    }
    clear_status();
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_text_drops_banned_symbols() {
        assert_eq!(clean_text("Ad Task #1", "task"), "Ad Task 1");
        assert_eq!(clean_text("###", "task 7"), "task 7");
    }

    #[test]
    fn squeeze_drops_control_chars() {
        assert_eq!(squeeze("  task\tlist\nok  "), "task list ok");
    }

    #[test]
    fn clock_uses_two_shapes() {
        assert_eq!(clock(3_723), "01:02:03");
        assert_eq!(clock(90_061), "1d 01:01:01");
    }

    #[test]
    fn the_email_hides_the_local_part() {
        assert_eq!(mask_email("example@example.com"), "ex*****@example.com");
        assert_eq!(mask_email("nope"), "***");
    }

    #[test]
    fn the_key_keeps_both_ends() {
        let key = "sk-placeholder-1234567890";
        assert_eq!(mask_key(key), "sk-place******1234567890");
        assert_eq!(mask_key("abc"), "***");
    }

    #[test]
    fn one_item_reads_singular() {
        assert_eq!(plural(1, "account", "accounts"), "1 account");
        assert_eq!(plural(0, "account", "accounts"), "0 accounts");
    }
}
