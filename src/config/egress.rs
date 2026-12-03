use crate::shared::faults::{AppError, AppResult};

#[derive(Debug, Clone)]
pub struct Proxy {
    pub scheme: String,
    pub host: String,
    pub port: u16,
    pub user: Option<String>,
    pub pass: Option<String>,
}

impl Proxy {
    pub fn parse(line: &str) -> AppResult<Proxy> {
        let raw = line.trim();
        if raw.is_empty() {
            return Err(AppError::settings("proxy.txt holds an empty line"));
        }

        let (scheme, rest) = match raw.split_once("://") {
            Some((head, tail)) => (head.to_ascii_lowercase(), tail.to_string()),
            None => ("socks5".to_string(), raw.to_string()),
        };
        let known = ["socks5", "socks5h", "socks", "http", "https"];
        if !known.contains(&scheme.as_str()) {
            return Err(AppError::settings(format!(
                "proxy scheme {} is not supported",
                scheme
            )));
        }

        let (creds, hostport) = match rest.rsplit_once('@') {
            Some((head, tail)) => (Some(head.to_string()), tail.to_string()),
            None => (None, rest),
        };
        if hostport.is_empty() {
            return Err(AppError::settings("proxy.txt carries no host"));
        }

        let (host, port) = match hostport.rsplit_once(':') {
            Some((head, tail)) => {
                let port = tail
                    .parse::<u16>()
                    .map_err(|_| AppError::settings("the proxy port is not a number"))?;
                (head.to_string(), port)
            }
            None => (hostport, 1080),
        };
        if host.is_empty() {
            return Err(AppError::settings("proxy.txt carries no host"));
        }

        let (user, pass) = match creds {
            Some(text) => match text.split_once(':') {
                Some((head, tail)) => (Some(percent_decode(head)), Some(percent_decode(tail))),
                None => (Some(percent_decode(&text)), None),
            },
            None => (None, None),
        };

        Ok(Proxy {
            scheme,
            host,
            port,
            user,
            pass,
        })
    }

    pub fn url(&self) -> String {
        let scheme = match self.scheme.as_str() {
            "socks" | "socks5h" => "socks5",
            other => other,
        };
        match (&self.user, &self.pass) {
            (Some(user), Some(pass)) => format!(
                "{}://{}:{}@{}:{}",
                scheme,
                percent_encode(user),
                percent_encode(pass),
                self.host,
                self.port
            ),
            _ => format!("{}://{}:{}", scheme, self.host, self.port),
        }
    }

    pub fn masked(&self) -> String {
        let parts: Vec<&str> = self.host.split('.').collect();
        if parts.len() == 4 {
            return format!(
                "http://user:pass@{}{}{}:{}",
                parts[0], "*****", parts[3], self.port
            );
        }
        if self.host.chars().count() > 4 {
            let head: String = self.host.chars().take(2).collect();
            let tail: String = self
                .host
                .chars()
                .rev()
                .take(2)
                .collect::<Vec<char>>()
                .into_iter()
                .rev()
                .collect();
            return format!("http://user:pass@{}{}{}:{}", head, "*****", tail, self.port);
        }
        "http://user:pass@***:***".to_string()
    }

    pub fn read_file(text: &str) -> AppResult<Vec<Proxy>> {
        let mut list: Vec<Proxy> = Vec::new();
        for (index, line) in text.lines().enumerate() {
            let raw = line.trim();
            if raw.is_empty() || raw.starts_with('#') {
                continue;
            }
            let proxy = Proxy::parse(raw).map_err(|err| {
                AppError::settings(format!("proxy.txt line {} is bad: {}", index + 1, err))
            })?;
            list.push(proxy);
        }
        Ok(list)
    }
}

fn percent_encode(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for byte in raw.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(byte as char)
            }
            other => out.push_str(&format!("%{:02X}", other)),
        }
    }
    out
}

fn percent_decode(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut idx = 0usize;
    while idx < bytes.len() {
        if bytes[idx] == b'%' && idx + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[idx + 1..idx + 3]).unwrap_or("");
            if let Ok(value) = u8::from_str_radix(hex, 16) {
                out.push(value);
                idx += 3;
                continue;
            }
        }
        out.push(bytes[idx]);
        idx += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ipv4_host_shows_the_first_and_last_octet() {
        let proxy = Proxy::parse("http://user:pass@203.0.113.1:1080").unwrap();
        assert_eq!(proxy.masked(), "http://user:pass@203*****1:1080");
    }

    #[test]
    fn a_hostname_shows_two_letters_on_each_side() {
        let proxy = Proxy::parse("socks5://gateway.example.net:9050").unwrap();
        assert_eq!(proxy.masked(), "http://user:pass@ga*****et:9050");
    }

    #[test]
    fn a_short_host_falls_back_to_stars() {
        let proxy = Proxy::parse("socks5://abc:9050").unwrap();
        assert_eq!(proxy.masked(), "http://user:pass@***:***");
    }

    #[test]
    fn a_plain_host_becomes_socks5_on_the_default_port() {
        let proxy = Proxy::parse("127.0.0.1").unwrap();
        assert_eq!(proxy.scheme, "socks5");
        assert_eq!(proxy.port, 1080);
    }

    #[test]
    fn a_comment_line_is_skipped() {
        let list = Proxy::read_file("# direct\n\nhttp://1.2.3.4:8080\n").unwrap();
        assert_eq!(list.len(), 1);
    }
}
