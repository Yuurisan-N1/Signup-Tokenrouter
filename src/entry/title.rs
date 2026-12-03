pub const NAME: &str = "Token Router by : 佐賀県産 (YUURI)";

pub fn apply() {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn SetConsoleTitleW(name: *const u16) -> i32;
        }
        let wide: Vec<u16> = NAME.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            SetConsoleTitleW(wide.as_ptr());
        }
    }
    #[cfg(not(windows))]
    {
        print!("\x1b]2;{}\x07", NAME);
        std::io::Write::flush(&mut std::io::stdout()).ok();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_title_carries_the_project_name() {
        assert!(NAME.starts_with("Token Router by : "));
    }

    #[test]
    fn the_title_ends_with_the_author_mark() {
        assert!(NAME.ends_with("(YUURI)"));
    }
}
