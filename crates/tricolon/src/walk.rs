use std::path::{Path, PathBuf};

pub const IGNORED: &[&str] = &[
    ".git",
    "target",
    "node_modules",
    "vendor",
    ".venv",
    "venv",
    "__pycache__",
    "dist",
    "build",
    ".next",
    ".cache",
    "pkg",
];

#[derive(Debug, Clone, Default)]
pub struct WalkOptions {
    pub max_depth: Option<usize>,
    pub all: bool,
    pub dirs_only: bool,
    pub pattern: Option<String>,
    pub dirs_first: bool,
}

pub struct Walker<'a> {
    opts: &'a WalkOptions,
    files_seen: usize,
    max_files: usize,
}

/// Deterministic, non-symlink-following walk. Calls `cb` for every kept entry.
pub fn walk<F: FnMut(&Path, usize, bool)>(
    root: &Path,
    opts: &WalkOptions,
    mut cb: F,
) -> std::io::Result<usize> {
    let mut w = Walker {
        opts,
        files_seen: 0,
        max_files: 5000,
    };
    w.visit(root, root, 0, &mut cb)
}

impl<'a> Walker<'a> {
    fn visit<F: FnMut(&Path, usize, bool)>(
        &mut self,
        root: &Path,
        dir: &Path,
        depth: usize,
        cb: &mut F,
    ) -> std::io::Result<usize> {
        if let Some(max) = self.opts.max_depth {
            if depth > max {
                return Ok(0);
            }
        }
        let mut entries: Vec<_> = std::fs::read_dir(dir)?.filter_map(|e| e.ok()).collect();
        entries.sort_by_key(|e| (!self.opts.dirs_first || !e.path().is_dir(), e.file_name()));
        let mut count = 0;
        for entry in entries {
            if self.files_seen >= self.max_files {
                break;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            let path = entry.path();
            let meta = match entry.metadata() {
                Ok(m) => m,
                Err(_) => continue,
            };
            if meta.is_dir() {
                if IGNORED.contains(&name.as_str()) || (!self.opts.all && name.starts_with('.')) {
                    continue;
                }
                // makepkg's cloned copies under packaging/<pkg>/src are duplicates.
                if name == "src" && path.to_string_lossy().contains("/packaging/") {
                    continue;
                }
                if let Some(pat) = &self.opts.pattern {
                    if !glob_match(pat, &name) {
                        continue;
                    }
                }
                count += 1;
                cb(&path, depth + 1, true);
                count += self.visit(root, &path, depth + 1, cb)?;
            } else if meta.is_file() {
                self.files_seen += 1;
                if self.opts.dirs_only {
                    continue;
                }
                if !self.opts.all && name.starts_with('.') {
                    continue;
                }
                if let Some(pat) = &self.opts.pattern {
                    if !glob_match(pat, &name) {
                        continue;
                    }
                }
                count += 1;
                cb(&path, depth + 1, false);
            }
            let _ = root;
        }
        Ok(count)
    }
}

pub fn collect_files(root: &Path, opts: &WalkOptions) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let _ = walk(root, opts, |p, _, is_dir| {
        if !is_dir {
            out.push(p.to_path_buf());
        }
    });
    out
}

/// Tiny glob: `*`, `?` and `{a,b}`. Enough for `tree -I` habits.
pub fn glob_match(pat: &str, name: &str) -> bool {
    let alternatives = expand_braces(pat);
    alternatives
        .iter()
        .any(|p| wildcard(p.as_bytes(), name.as_bytes()))
}

fn expand_braces(pat: &str) -> Vec<String> {
    if let (Some(open), Some(close)) = (pat.find('{'), pat.rfind('}')) {
        if open < close {
            let prefix = &pat[..open];
            let suffix = &pat[close + 1..];
            return pat[open + 1..close]
                .split(',')
                .map(|piece| format!("{prefix}{piece}{suffix}"))
                .collect();
        }
    }
    vec![pat.to_string()]
}

fn wildcard(pat: &[u8], s: &[u8]) -> bool {
    if pat.is_empty() {
        return s.is_empty();
    }
    match pat[0] {
        b'*' => wildcard(&pat[1..], s) || (!s.is_empty() && wildcard(pat, &s[1..])),
        b'?' => !s.is_empty() && wildcard(&pat[1..], &s[1..]),
        c => !s.is_empty() && c == s[0] && wildcard(&pat[1..], &s[1..]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn globs() {
        assert!(glob_match("*.rs", "main.rs"));
        assert!(!glob_match("*.rs", "main.py"));
        assert!(glob_match("*.{rs,py}", "a.py"));
        assert!(glob_match("a?c", "abc"));
        assert!(!glob_match("a?c", "ac"));
    }

    #[test]
    fn walks_and_ignores() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("target")).unwrap();
        std::fs::write(dir.path().join("target/x.rs"), "fn x() {}").unwrap();
        std::fs::write(dir.path().join("main.rs"), "fn main() {}").unwrap();
        std::fs::write(dir.path().join(".hidden"), "x").unwrap();
        let files = collect_files(dir.path(), &WalkOptions::default());
        assert_eq!(files, vec![dir.path().join("main.rs")]);
    }

    #[test]
    fn depth_limit() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("a/b")).unwrap();
        std::fs::write(dir.path().join("a/b/c.rs"), "x").unwrap();
        let files = collect_files(
            dir.path(),
            &WalkOptions {
                max_depth: Some(1),
                ..Default::default()
            },
        );
        assert!(files.is_empty());
    }
}
