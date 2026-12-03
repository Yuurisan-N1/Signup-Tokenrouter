use rand::rngs::OsRng;
use rand::RngCore;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub user_agent: String,
    pub device_id: String,
    pub platform: String,
    pub locale: String,
    pub timezone: String,
    pub screen: String,
    pub browser: String,
}

const AGENTS: [&str; 5] = [
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Safari/537.36",
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:133.0) Gecko/20100101 Firefox/133.0",
];

const PLATFORMS: [&str; 3] = ["Win32", "MacIntel", "Linux x86_64"];
const LOCALES: [&str; 4] = ["en-US", "en-GB", "id-ID", "de-DE"];
const ZONES: [&str; 4] = [
    "Asia/Jakarta",
    "Asia/Singapore",
    "Europe/Berlin",
    "America/New_York",
];
const SCREENS: [&str; 4] = ["1920x1080", "1536x864", "1440x900", "1366x768"];

impl Profile {
    pub fn make() -> Profile {
        let mut rng = OsRng;
        let agent = AGENTS[(rng.next_u32() as usize) % AGENTS.len()].to_string();
        Profile {
            browser: browser_of(&agent),
            user_agent: agent,
            device_id: random_hex(&mut rng, 16),
            platform: PLATFORMS[(rng.next_u32() as usize) % PLATFORMS.len()].to_string(),
            locale: LOCALES[(rng.next_u32() as usize) % LOCALES.len()].to_string(),
            timezone: ZONES[(rng.next_u32() as usize) % ZONES.len()].to_string(),
            screen: SCREENS[(rng.next_u32() as usize) % SCREENS.len()].to_string(),
        }
    }
}

fn browser_of(agent: &str) -> String {
    if agent.contains("Firefox") {
        return "firefox".to_string();
    }
    if agent.contains("Safari") && !agent.contains("Chrome") {
        return "safari".to_string();
    }
    "chrome".to_string()
}

fn random_hex<R: RngCore>(rng: &mut R, size: usize) -> String {
    let mut out = String::with_capacity(size * 2);
    for _ in 0..size {
        out.push_str(&format!("{:02x}", (rng.next_u32() & 0xff) as u8));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_profile_has_a_full_record() {
        let profile = Profile::make();
        assert!(!profile.user_agent.is_empty());
        assert_eq!(profile.device_id.len(), 32);
        assert!(!profile.locale.is_empty());
        assert!(!profile.timezone.is_empty());
        assert!(!profile.screen.is_empty());
        assert!(!profile.platform.is_empty());
        assert!(!profile.browser.is_empty());
    }

    #[test]
    fn two_profiles_differ_by_identifier() {
        assert_ne!(Profile::make().device_id, Profile::make().device_id);
    }

    #[test]
    fn the_browser_follows_the_agent() {
        assert_eq!(browser_of("Firefox/133.0"), "firefox");
        assert_eq!(browser_of("Chrome/131.0"), "chrome");
    }
}
