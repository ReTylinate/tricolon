use std::collections::HashMap;
use std::path::{Path, PathBuf};

use kitty_core::report::Status;

use crate::analyze::{analyze, AnalyzeOptions};
use crate::render::Style;
use crate::walk::{walk, WalkOptions};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TreeArgs {
    pub depth: Option<usize>,
    pub all: bool,
    pub dirs_only: bool,
    pub full_path: bool,
    pub pattern: Option<String>,
    pub dirs_first: bool,
}

pub fn parse_tree_args(raw: &[String]) -> Result<TreeArgs, String> {
    let mut t = TreeArgs::default();
    let mut i = 0;
    while i < raw.len() {
        match raw[i].as_str() {
            "-L" => {
                i += 1;
                let v = raw.get(i).ok_or("-L needs a depth")?;
                t.depth = Some(v.parse().map_err(|_| format!("bad depth: {v}"))?);
            }
            "-a" => t.all = true,
            "-d" => t.dirs_only = true,
            "-f" => t.full_path = true,
            "-C" => {}
            "-I" => {
                i += 1;
                t.pattern = Some(raw.get(i).ok_or("-I needs a pattern")?.clone());
            }
            "--dirsfirst" => t.dirs_first = true,
            other if other.starts_with('-') => return Err(format!("invalid option: {other}")),
            other => return Err(format!("unexpected argument: {other}")),
        }
        i += 1;
    }
    Ok(t)
}

pub struct Tree<'a> {
    pub style: &'a Style,
    pub opts: AnalyzeOptions,
    cache: HashMap<PathBuf, Status>,
}

impl<'a> Tree<'a> {
    pub fn new(style: &'a Style, analyze_opts: AnalyzeOptions) -> Self {
        Self {
            style,
            opts: analyze_opts,
            cache: HashMap::new(),
        }
    }

    pub fn render(&mut self, root: &Path, args: &TreeArgs) -> (String, Counts) {
        let mut out = String::new();
        let mut counts = Counts::default();
        out.push_str(&format!("{}\n", root.display()));
        let opts = WalkOptions {
            max_depth: args.depth,
            all: args.all,
            dirs_only: args.dirs_only,
            pattern: args.pattern.clone(),
            dirs_first: args.dirs_first,
        };
        let _ = walk(root, &opts, |path, depth, is_dir| {
            let name = if args.full_path {
                path.display().to_string()
            } else {
                path.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string()
            };
            let indent = "    ".repeat(depth.saturating_sub(1));
            if is_dir {
                out.push_str(&format!("{indent}├── {name}\n"));
                counts.dirs += 1;
                return;
            }
            let status = self.status(path);
            match status {
                Status::Fail => counts.fail += 1,
                Status::Warn => counts.warn += 1,
                Status::Healthy => counts.healthy += 1,
                Status::Skipped => counts.skipped += 1,
            }
            let badge = self.style.paint_badge(status);
            out.push_str(&format!("{indent}├── [{badge}] {name}\n"));
        });
        out.push_str(&format!(
            "\n{} directories, {} files ({} ok, {} warn, {} fail, {} skipped)\n",
            counts.dirs,
            counts.ok_total(),
            counts.healthy,
            counts.warn,
            counts.fail,
            counts.skipped
        ));
        (out, counts)
    }

    fn status(&mut self, path: &Path) -> Status {
        if let Some(s) = self.cache.get(path) {
            return *s;
        }
        let status = analyze(path, &self.opts)
            .map(|r| r.status)
            .unwrap_or(Status::Skipped);
        self.cache.insert(path.to_path_buf(), status);
        status
    }
}

impl Style {
    fn paint_badge(&self, status: Status) -> String {
        let badge = status.badge(self.ascii);
        if self.color {
            format!("{}{}\x1b[0m", status.color(), badge)
        } else {
            badge.to_string()
        }
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Counts {
    pub dirs: usize,
    pub healthy: usize,
    pub warn: usize,
    pub fail: usize,
    pub skipped: usize,
}

impl Counts {
    pub fn ok_total(&self) -> usize {
        self.healthy + self.warn + self.fail + self.skipped
    }

    pub fn failed(&self) -> bool {
        self.fail > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sa(s: &[&str]) -> Result<TreeArgs, String> {
        parse_tree_args(&s.iter().map(|x| x.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn parses_supported_flags() {
        let t = sa(&["-L", "3", "-a", "--dirsfirst", "-I", "*.rs"]).unwrap();
        assert_eq!(t.depth, Some(3));
        assert!(t.all);
        assert!(t.dirs_first);
        assert_eq!(t.pattern.as_deref(), Some("*.rs"));
    }

    #[test]
    fn rejects_unknown() {
        assert!(sa(&["-J"]).unwrap_err().contains("invalid option"));
        assert!(sa(&["x"]).is_err());
        assert!(sa(&["-L"]).is_err());
    }

    #[test]
    fn renders_badges() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("ok.rs"), "fn a() {}").unwrap();
        std::fs::write(dir.path().join("bad.rs"), "fn a( {").unwrap();
        let style = Style {
            color: false,
            ascii: true,
        };
        let mut tree = Tree::new(&style, AnalyzeOptions { no_clippy: true });
        let (text, counts) = tree.render(dir.path(), &TreeArgs::default());
        assert!(text.contains("[+] ok.rs"));
        assert!(text.contains("[x] bad.rs"));
        assert_eq!(counts.fail, 1);
        assert!(counts.failed());
    }
}
