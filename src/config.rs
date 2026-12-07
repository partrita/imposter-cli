use crate::cli::Args;
use crate::style::Style;
use crate::types::{Complexity, DevelopmentType, JargonLevel, Speed, Theme};
use std::fs;
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct Config {
    pub style: Style,
    pub theme: Theme,
    pub dev_type: DevelopmentType,
    pub jargon: JargonLevel,
    pub complexity: Complexity,
    pub duration: u64,
    pub alerts: bool,
    pub speed: Speed,
    pub model: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            style: Style::Claude,
            theme: Theme::Dark,
            dev_type: DevelopmentType::Backend,
            jargon: JargonLevel::Medium,
            complexity: Complexity::Medium,
            duration: 0,
            alerts: false,
            speed: Speed::default(),
            model: None,
        }
    }
}

impl Config {
    pub fn from_args(a: &Args) -> Self {
        Self {
            style: a.style,
            theme: a.theme,
            dev_type: a.dev_type,
            jargon: a.jargon,
            complexity: a.complexity,
            duration: a.duration,
            alerts: a.alerts,
            speed: a.speed,
            model: a.model.clone(),
        }
    }

    pub fn path() -> Option<PathBuf> {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
        Some(base.join("imposter").join("config.toml"))
    }

    /// Hand-rolled `key = value` parser. Saves ~10 crates versus serde + toml.
    pub fn load() -> Option<Self> {
        let text = fs::read_to_string(Self::path()?).ok()?;
        let mut cfg = Config::default();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let key = key.trim();
            let value = value.trim().trim_matches('"');
            match key {
                // `mode` is the pre-unification key; keep reading it so old
                // config files keep working.
                "mode" | "style" => {
                    cfg.style = Style::parse(value).unwrap_or(cfg.style);
                }
                "theme" => cfg.theme = Theme::parse(value).unwrap_or(cfg.theme),
                "dev_type" => cfg.dev_type = DevelopmentType::parse(value).unwrap_or(cfg.dev_type),
                "jargon" => cfg.jargon = JargonLevel::parse(value).unwrap_or(cfg.jargon),
                "complexity" => cfg.complexity = Complexity::parse(value).unwrap_or(cfg.complexity),
                "duration" => {
                    cfg.duration = value
                        .parse::<u64>()
                        .map(|n| n.min(crate::cli::MAX_MINUTES))
                        .unwrap_or(cfg.duration);
                }
                "alerts" => cfg.alerts = value == "true",
                "speed" => cfg.speed = Speed::parse(value).unwrap_or(cfg.speed),
                "model" => {
                    let m = value.trim();
                    if !m.is_empty() {
                        cfg.model = Some(m.to_string());
                    }
                }
                _ => {}
            }
        }
        Some(cfg)
    }

    pub fn save(&self) -> std::io::Result<PathBuf> {
        let path = Self::path().ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::NotFound, "no config directory")
        })?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let model_line = match &self.model {
            Some(m) if !m.trim().is_empty() => format!("model = \"{}\"\n", m.trim()),
            _ => String::new(),
        };
        let body = format!(
            "# imposter settings\n\
             style = {}\n\
             theme = {}\n\
             dev_type = {}\n\
             jargon = {}\n\
             complexity = {}\n\
             duration = {}\n\
             alerts = {}\n\
             speed = {}\n\
             {}",
            self.style.as_str(),
            self.theme.as_str(),
            self.dev_type.as_str(),
            self.jargon.as_str(),
            self.complexity.as_str(),
            self.duration,
            self.alerts,
            self.speed.format(),
            model_line,
        );
        fs::write(&path, body)?;
        Ok(path)
    }

    /// Reads the active default model from the local CLI's own config file when
    /// installed (`~/.codex/config.toml`, `~/.pi/agent/settings.json`, etc.).
    pub fn detect_default_model(style: Style) -> Option<String> {
        let home = home_dir()?;
        match style {
            Style::Codex => {
                let text = fs::read_to_string(home.join(".codex").join("config.toml")).ok()?;
                extract_toml_string(&text, "model")
            }
            Style::Pi => {
                let text = fs::read_to_string(home.join(".pi").join("agent").join("settings.json"))
                    .ok()?;
                extract_json_string(&text, "defaultModel")
            }
            Style::Claude => {
                let text = fs::read_to_string(home.join(".claude").join("settings.json")).ok()?;
                extract_json_string(&text, "model")
            }
            Style::Antigravity => {
                let text = fs::read_to_string(home.join(".gemini").join("settings.json")).ok()?;
                extract_json_string(&text, "model")
            }
            _ => None,
        }
    }

    #[cfg(test)]
    fn parse_str(text: &str) -> Self {
        let mut cfg = Config::default();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let key = key.trim();
            let value = value.trim().trim_matches('"');
            match key {
                "mode" | "style" => cfg.style = Style::parse(value).unwrap_or(cfg.style),
                "theme" => cfg.theme = Theme::parse(value).unwrap_or(cfg.theme),
                "dev_type" => cfg.dev_type = DevelopmentType::parse(value).unwrap_or(cfg.dev_type),
                "jargon" => cfg.jargon = JargonLevel::parse(value).unwrap_or(cfg.jargon),
                "complexity" => cfg.complexity = Complexity::parse(value).unwrap_or(cfg.complexity),
                "duration" => {
                    cfg.duration = value
                        .parse::<u64>()
                        .map(|n| n.min(crate::cli::MAX_MINUTES))
                        .unwrap_or(cfg.duration);
                }
                "alerts" => cfg.alerts = value == "true",
                "speed" => cfg.speed = Speed::parse(value).unwrap_or(cfg.speed),
                "model" => {
                    let m = value.trim();
                    if !m.is_empty() {
                        cfg.model = Some(m.to_string());
                    }
                }
                _ => {}
            }
        }
        cfg
    }
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

fn extract_toml_string(text: &str, key: &str) -> Option<String> {
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (k, v) = line.split_once('=')?;
        if k.trim() != key {
            continue;
        }
        let v = v.trim();
        if !(v.starts_with('"') && v.ends_with('"') && v.len() >= 2) {
            continue;
        }
        let inner = v[1..v.len() - 1].trim();
        if !inner.is_empty() {
            return Some(inner.to_string());
        }
    }
    None
}

fn extract_json_string(text: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let idx = text.find(&needle)?;
    let after_key = text[idx + needle.len()..].trim_start();
    let after_colon = after_key.strip_prefix(':')?.trim_start();
    let rest = after_colon.strip_prefix('"')?;
    let end = rest.find('"')?;
    let val = rest[..end].trim();
    if val.is_empty() {
        None
    } else {
        Some(val.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_parses_numeric_and_legacy_speeds() {
        let num = Config::parse_str("style = codex\ndev_type = data-science\nspeed = 1.5\n");
        assert_eq!(num.style, Style::Codex);
        assert_eq!(num.dev_type, DevelopmentType::DataScience);
        assert_eq!(num.speed, Speed::from_tenths(15));

        let legacy = Config::parse_str("speed = \"slow\"\n");
        assert_eq!(legacy.speed, Speed::from_tenths(5));
        assert_eq!(
            Config::parse_str("speed = turbo\n").speed,
            Speed::from_tenths(40)
        );
    }

    #[test]
    fn extract_toml_string_handles_comments_and_empty() {
        let toml = "# model = \"ignored\"\nmodel = \"gpt-6.1-sol\"\n";
        assert_eq!(
            extract_toml_string(toml, "model").as_deref(),
            Some("gpt-6.1-sol")
        );
        assert_eq!(extract_toml_string("model = \"   \"\n", "model"), None);
    }

    #[test]
    fn extract_json_string_handles_whitespace_and_non_strings() {
        let json = "{\n  \"defaultModel\": \"claude-sonnet-5-5\",\n  \"count\": 3\n}";
        assert_eq!(
            extract_json_string(json, "defaultModel").as_deref(),
            Some("claude-sonnet-5-5")
        );
        assert_eq!(extract_json_string("{\"model\": \"  \"}", "model"), None);
        assert_eq!(extract_json_string("{\"model\": 123}", "model"), None);
    }
}
