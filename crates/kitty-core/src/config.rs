use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::paths;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PromptMode {
    Fish,
    Short,
    Full,
}

impl PromptMode {
    pub fn next(self) -> Self {
        match self {
            PromptMode::Fish => PromptMode::Short,
            PromptMode::Short => PromptMode::Full,
            PromptMode::Full => PromptMode::Fish,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub prompt_mode: PromptMode,
    pub nap_secs: u64,
    pub hunter: bool,
    pub filter_permanent: bool,
    pub fish_pin: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            prompt_mode: PromptMode::Fish,
            nap_secs: 90,
            hunter: true,
            filter_permanent: false,
            fish_pin: None,
        }
    }
}

impl Config {
    pub fn path() -> std::path::PathBuf {
        paths::config_dir().join("config.toml")
    }

    pub fn load() -> Self {
        std::fs::read_to_string(Self::path())
            .ok()
            .and_then(|s| toml::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> std::io::Result<()> {
        let text = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        paths::write_atomic(&Self::path(), text.as_bytes())
    }

    /// Set the permanent filter flag, preserving everything else.
    pub fn set_permanent_filter(flag: bool) -> std::io::Result<()> {
        let mut cfg = Self::load();
        cfg.filter_permanent = flag;
        cfg.save()
    }
}

pub fn ensure_tree() -> std::io::Result<()> {
    paths::ensure_dir(&paths::config_dir())?;
    paths::ensure_dir(&paths::state_dir())?;
    paths::ensure_dir(&paths::data_dir())?;
    Ok(())
}

pub fn exists(p: &Path) -> bool {
    p.exists()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prompt_modes_cycle() {
        assert_eq!(PromptMode::Fish.next(), PromptMode::Short);
        assert_eq!(PromptMode::Short.next(), PromptMode::Full);
        assert_eq!(PromptMode::Full.next(), PromptMode::Fish);
    }

    #[test]
    fn defaults_are_sane() {
        let c = Config::default();
        assert_eq!(c.prompt_mode, PromptMode::Fish);
        assert!(c.hunter);
        assert!(!c.filter_permanent);
        assert_eq!(c.nap_secs, 90);
    }

    #[test]
    fn roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        std::env::set_var("CAT_CONFIG_DIR", dir.path());
        let c = Config {
            nap_secs: 5,
            ..Default::default()
        };
        c.save().unwrap();
        assert_eq!(Config::load().nap_secs, 5);
        Config::set_permanent_filter(true).unwrap();
        assert!(Config::load().filter_permanent);
    }
}
