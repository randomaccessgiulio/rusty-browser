use std::collections::HashMap;
use std::env;
use std::fs;
use std::net::IpAddr;
use std::path::PathBuf;

const DEFAULT_TRACKER_DOMAINS: &[&str] = &[
    "doubleclick.net",
    "google-analytics.com",
    "googletagmanager.com",
    "googlesyndication.com",
    "facebook.net",
    "connect.facebook.net",
    "analytics.twitter.com",
    "ads-twitter.com",
    "scorecardresearch.com",
    "hotjar.com",
    "mixpanel.com",
    "segment.io",
    "segment.com",
    "amplitude.com",
    "clarity.ms",
    "adnxs.com",
    "taboola.com",
    "outbrain.com",
    "quantserve.com",
    "criteo.com",
    "bat.bing.com",
    "adsrvr.org",
    "rubiconproject.com",
    "pubmatic.com",
    "demdex.net",
    "tealiumiq.com",
];

/// Tracker rules built into Haumea Browser plus optional per-user overrides.
///
/// Local rules are read once at startup from `trackers.txt`. A line containing
/// a domain adds a block rule; prefixing it with `!` exempts that domain from
/// the built-in list. More specific rules take precedence over parent domains.
pub(crate) struct TrackerRules {
    overrides: HashMap<String, bool>,
    config_path: Option<PathBuf>,
    loaded_rules: usize,
    ignored_rules: usize,
    read_error: Option<String>,
}

impl TrackerRules {
    pub(crate) fn load() -> Self {
        let Some(config_path) = config_file_path() else {
            return Self {
                overrides: HashMap::new(),
                config_path: None,
                loaded_rules: 0,
                ignored_rules: 0,
                read_error: None,
            };
        };

        let contents = match fs::read_to_string(&config_path) {
            Ok(contents) => contents,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Self {
                    overrides: HashMap::new(),
                    config_path: Some(config_path),
                    loaded_rules: 0,
                    ignored_rules: 0,
                    read_error: None,
                };
            }
            Err(error) => {
                return Self {
                    overrides: HashMap::new(),
                    config_path: Some(config_path),
                    loaded_rules: 0,
                    ignored_rules: 0,
                    read_error: Some(error.to_string()),
                };
            }
        };

        let mut overrides = HashMap::new();
        let mut loaded_rules = 0;
        let mut ignored_rules = 0;
        for line in contents.lines() {
            let line = line.split('#').next().unwrap_or_default().trim();
            if line.is_empty() {
                continue;
            }

            let (blocked, domain) = if let Some(domain) = line.strip_prefix('!') {
                (false, domain.trim())
            } else {
                (true, line)
            };
            let Some(domain) = normalize_domain(domain) else {
                ignored_rules += 1;
                continue;
            };

            // The last occurrence of a domain wins. During matching, a rule
            // for a subdomain takes precedence over one for its parent.
            overrides.insert(domain, blocked);
            loaded_rules += 1;
        }

        Self {
            overrides,
            config_path: Some(config_path),
            loaded_rules,
            ignored_rules,
            read_error: None,
        }
    }

    pub(crate) fn blocks_host(&self, host: &str) -> bool {
        let host = host.trim_end_matches('.').to_ascii_lowercase();
        let mut candidate = host.as_str();
        loop {
            if let Some(blocked) = self.overrides.get(candidate) {
                return *blocked;
            }
            let Some((_, parent)) = candidate.split_once('.') else {
                break;
            };
            candidate = parent;
        }

        DEFAULT_TRACKER_DOMAINS
            .iter()
            .any(|domain| host_matches_domain(&host, domain))
    }

    pub(crate) fn startup_message(&self) -> Option<String> {
        let path = self.config_path.as_ref()?;
        if let Some(error) = &self.read_error {
            return Some(format!(
                "Impossibile leggere la blocklist locale ({}): {error}; uso quella integrata",
                path.display()
            ));
        }

        if self.loaded_rules == 0 && self.ignored_rules == 0 {
            return Some(format!(
                "Blocklist integrata attiva; puoi personalizzarla in {}",
                path.display()
            ));
        }

        let ignored = if self.ignored_rules == 0 {
            String::new()
        } else {
            format!(", {} righe non valide ignorate", self.ignored_rules)
        };
        Some(format!(
            "Blocklist locale: {} regole caricate{ignored} da {}",
            self.loaded_rules,
            path.display()
        ))
    }
}

fn config_file_path() -> Option<PathBuf> {
    let config_home = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;

    let current = config_home.join("haumea-browser").join("trackers.txt");
    let legacy = config_home.join("rusty-browser").join("trackers.txt");
    if current.exists() || !legacy.exists() {
        Some(current)
    } else {
        Some(legacy)
    }
}

fn normalize_domain(domain: &str) -> Option<String> {
    let domain = domain.trim().trim_end_matches('.').to_ascii_lowercase();
    if domain.is_empty()
        || domain.len() > 253
        || !domain.is_ascii()
        || domain.parse::<IpAddr>().is_ok()
    {
        return None;
    }

    let labels: Vec<&str> = domain.split('.').collect();
    if labels.len() < 2
        || labels.iter().any(|label| {
            label.is_empty()
                || label.len() > 63
                || label.starts_with('-')
                || label.ends_with('-')
                || !label
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        })
    {
        return None;
    }

    Some(domain)
}

fn host_matches_domain(host: &str, domain: &str) -> bool {
    host == domain
        || host
            .strip_suffix(domain)
            .is_some_and(|prefix| prefix.ends_with('.'))
}
