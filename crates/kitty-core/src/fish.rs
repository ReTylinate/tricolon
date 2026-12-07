//! Fish bookkeeping: versions, archive URLs, the stomach manifest.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::paths;

pub const ARCHIVE_ROOT: &str = "https://archive.archlinux.org/packages";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub created: u64,
    pub distro: String,
    pub fish_path: PathBuf,
    pub fish_version: String,
    pub fish_quiet: Vec<String>,
    pub owner: Option<String>,
    pub sha256: String,
    pub has_configs: bool,
    pub prior_shell: String,
    pub passwd_line: String,
    pub fish_installed_by_cat: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EatenFish {
    pub version: String,
    pub pkgrel: String,
    pub sha256: String,
    pub origin: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Ledger {
    pub fish: Vec<EatenFish>,
}

impl Ledger {
    pub fn path() -> PathBuf {
        paths::stomach().join("ledger.json")
    }

    pub fn load() -> Self {
        std::fs::read_to_string(Self::path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> std::io::Result<()> {
        let bytes = serde_json::to_vec_pretty(self).map_err(std::io::Error::other)?;
        paths::write_atomic(&Self::path(), &bytes)
    }
}

/// `fish` lives under a one-letter bucket in the archive.
pub fn archive_url(version: &str, pkgrel: &str) -> String {
    format!("{ARCHIVE_ROOT}/f/fish/fish-{version}-{pkgrel}-x86_64.pkg.tar.zst")
}

pub fn index_url() -> String {
    format!("{ARCHIVE_ROOT}/f/fish/")
}

/// Accept only plain version strings, no slashes or spaces.
pub fn valid_version(v: &str) -> bool {
    !v.is_empty()
        && v.len() <= 32
        && v.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '+' | '-'))
}

/// Pick the highest pkgrel for an exact version from an archive index page.
pub fn parse_index(html: &str, version: &str) -> Vec<String> {
    let needle = format!("fish-{version}-");
    let mut rels: Vec<String> = html
        .split('"')
        .filter_map(|chunk| {
            let start = chunk.find(&needle)?;
            let rest = &chunk[start + needle.len()..];
            let end = rest.find('-')?;
            let rel = &rest[..end];
            if rest[end..].starts_with("-x86_64.pkg.tar.zst")
                && rel.chars().all(|c| c.is_ascii_digit())
            {
                Some(rel.to_string())
            } else {
                None
            }
        })
        .collect();
    rels.sort_by_key(|r| r.parse::<u64>().unwrap_or(0));
    rels.dedup();
    rels
}

pub fn sha256_file(p: &Path) -> std::io::Result<String> {
    let out = std::process::Command::new("sha256sum").arg(p).output()?;
    let text = String::from_utf8_lossy(&out.stdout);
    Ok(text
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_string())
}

pub fn pacman_owner(path: &Path) -> Option<String> {
    let out = std::process::Command::new("pacman")
        .args(["-Qo"])
        .arg(path)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    text.split_once(" is owned by ")
        .and_then(|(_, rest)| rest.split_whitespace().next().map(|s| s.to_string()))
}

pub fn fish_quiet(fish: &Path) -> Vec<String> {
    std::process::Command::new(fish)
        .arg("-Q")
        .output()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

pub fn fish_version(fish: &Path) -> Option<String> {
    let out = std::process::Command::new(fish)
        .arg("--version")
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    text.strip_prefix("fish, version ").map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_versions() {
        assert!(valid_version("4.9.3"));
        assert!(valid_version("4.9.3-1"));
        assert!(!valid_version(""));
        assert!(!valid_version("../../etc"));
        assert!(!valid_version("4.9 3"));
    }

    #[test]
    fn parses_index_rels() {
        let html = r#"
<a href="fish-4.9.3-1-x86_64.pkg.tar.zst">fish-4.9.3-1-x86_64.pkg.tar.zst</a>
<a href="fish-4.9.3-2-x86_64.pkg.tar.zst">fish-4.9.3-2-x86_64.pkg.tar.zst</a>
<a href="fish-4.9.2-1-x86_64.pkg.tar.zst">fish-4.9.2-1-x86_64.pkg.tar.zst</a>
<a href="fish-4.9.3-2-x86_64.pkg.tar.zst.sig">sig</a>
"#;
        assert_eq!(parse_index(html, "4.9.3"), vec!["1", "2"]);
        assert!(parse_index(html, "9.9.9").is_empty());
    }

    #[test]
    fn archive_urls() {
        assert!(archive_url("4.9.3", "1").ends_with("/fish/fish-4.9.3-1-x86_64.pkg.tar.zst"));
        assert_eq!(
            index_url(),
            "https://archive.archlinux.org/packages/f/fish/"
        );
    }
}
