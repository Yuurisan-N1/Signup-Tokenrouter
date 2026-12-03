#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Run,
    Create { count: usize },
    Probe,
    Captcha,
    Selftest,
    Help,
}

pub fn parse(raw: &[String]) -> Command {
    let head = raw.first().map(|value| value.as_str()).unwrap_or("run");
    match head {
        "run" => Command::Run,
        "probe" => Command::Probe,
        "captcha" => Command::Captcha,
        "selftest" => Command::Selftest,
        "help" => Command::Help,
        "create" => Command::Create {
            count: number(raw.get(1), 1),
        },
        _ => Command::Help,
    }
}

fn number(raw: Option<&String>, fallback: usize) -> usize {
    raw.and_then(|value| value.parse::<usize>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(fallback)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(items: &[&str]) -> Vec<String> {
        items.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn no_argument_means_run() {
        assert_eq!(parse(&[]), Command::Run);
    }

    #[test]
    fn create_reads_the_count() {
        assert_eq!(
            parse(&words(&["create", "3"])),
            Command::Create { count: 3 }
        );
    }

    #[test]
    fn a_broken_count_falls_back() {
        assert_eq!(
            parse(&words(&["create", "zero"])),
            Command::Create { count: 1 }
        );
    }

    #[test]
    fn an_unknown_word_asks_for_help() {
        assert_eq!(parse(&words(&["wat"])), Command::Help);
    }
}
