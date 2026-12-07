use std::path::PathBuf;

use crate::walk_tree;

pub const HELP: &str = r#" /\_/\
( o.o )  :3 — The con-cat-enated command suite
 > ^ <

The all-purpose feline command interface.
Inspect code, explore directories, test networks, or
sacrifice your productivity to the cat gods.

USAGE:
  :3 [FLAGS] [ARGS]

CORE MODES:
  :3                       Scan the current directory and report
                           whether your code works.

  :3 (file)                Scan the specified file and report
                           whether its code works.

  --tree [TREE_ARGS]       Run `tree` with live code health
                           badges on every file.
                           Supports standard tree arguments.

UNCAT MODES:
  -c, --uncat [URL]        Test network speed and latency.

                           Without a URL:
                             Test major websites, frequently
                             visited domains, and package mirrors.

                           With a URL:
                             Test ONLY the specified domain.
                             No other domains are contacted.

  --mirrors                Include package mirror diagnostics.
                           Only applicable without a specific URL.

  --history                Include historical test results.

USELESS MODES:
  -u, --useless            Pure cat chaos. ASCII cats, meows,
                           and absolutely zero productivity.

  -ul, --uselessless       Describe code health in an excessively
                           convoluted and dramatic manner.

  :3 -ul (file)            Scan the specified file and describe
                           its code health dramatically.

                           Does not scan the current directory.

  NOTE:
    -u takes priority over -ul when both are specified.

CHAOS COMBINATIONS:
  -c -u                    Replace every L and R with W visually
                           on your next command.
                           The actual command remains unchanged.

  -c -u -p                 Permanently enable the L/R -> W filter.
  --permanent              Alias for -p. Requires -c -u.

  -c -ul                   Render an ASCII :3 face scaled to
                           your current network signal bars.

  -c -ul (URL)             Test connectivity to ONLY the
                           specified domain and render an ASCII
                           :3 face scaled to the measured
                           network signal.

                           No other domains are tested.

EXAMPLES:
  :3
  :3 main.lua
  :3 --tree -L 3

  :3 -ul
  :3 -ul main.lua

  :3 -c
  :3 -c example.com
  :3 -c https://example.com

  :3 -c -ul
  :3 -c -ul example.com
  :3 -c -ul https://example.com

  :3 -u
  :3 -c -u
  :3 -c -u -p

  :3 -c --mirrors --history

ARGUMENT NOTES:
  (file)                   A file to inspect for code health.
  (URL)                    A network destination to test.
                           When supplied, network testing is
                           restricted to that destination.

MISC:
  --help                   Display this help message.
  --version                Display command version.

Made with 0% productivity and 100% cat.
"#;

pub const VERSION: &str = concat!(":3 ", env!("CARGO_PKG_VERSION"));

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
    Help,
    Version,
    Filter,
    Scan(Option<PathBuf>),
    Tree(Vec<String>),
    Net(NetArgs),
    Useless,
    Dramatic(Option<PathBuf>),
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NetArgs {
    pub url: Option<String>,
    pub mirrors: bool,
    pub history: bool,
    pub dramatic: bool,
    pub arm_filter: bool,
    pub permanent: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    pub mode: Mode,
    pub json: bool,
    pub no_color: bool,
    pub no_history: bool,
    pub offline: bool,
    pub ascii: bool,
    pub no_clippy: bool,
    pub fake_net: Option<String>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageError(pub String);

impl std::fmt::Display for UsageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

pub fn parse<I: IntoIterator<Item = String>>(argv: I) -> Result<Args, UsageError> {
    let argv: Vec<String> = argv.into_iter().collect();
    let mut args = Args {
        mode: Mode::Scan(None),
        json: false,
        no_color: false,
        no_history: false,
        offline: false,
        ascii: false,
        no_clippy: false,
        fake_net: None,
        notes: Vec::new(),
    };

    let mut net = false;
    let mut useless = false;
    let mut dramatic = false;
    let mut permanent = false;
    let mut mirrors = false;
    let mut history = false;
    let mut positional: Option<String> = None;
    let mut tree_args: Option<Vec<String>> = None;
    let mut i = 0;

    while i < argv.len() {
        let a = argv[i].clone();
        if let Some(list) = &mut tree_args {
            list.push(a);
            i += 1;
            continue;
        }
        match a.as_str() {
            "--help" => return Ok(with_mode(args, Mode::Help)),
            "--version" => return Ok(with_mode(args, Mode::Version)),
            "--filter" => return Ok(with_mode(args, Mode::Filter)),
            "-c" | "--uncat" => net = true,
            "-u" | "--useless" => useless = true,
            "-ul" | "--uselessless" => dramatic = true,
            "-p" | "--permanent" => permanent = true,
            "--mirrors" => {
                if !net {
                    return Err(UsageError("--mirrors requires -c".into()));
                }
                mirrors = true;
            }
            "--history" => {
                if !net {
                    return Err(UsageError("--history requires -c".into()));
                }
                history = true;
            }
            "--json" => args.json = true,
            "--no-color" => args.no_color = true,
            "--no-history" => args.no_history = true,
            "--offline" => args.offline = true,
            "--ascii" => args.ascii = true,
            "--no-clippy" => args.no_clippy = true,
            "--tree" => tree_args = Some(Vec::new()),
            _ if a.starts_with("--fake-net=") => {
                args.fake_net = Some(a["--fake-net=".len()..].to_string())
            }
            _ if a.starts_with('-') && a != "-" => {
                return Err(UsageError(format!("unknown option: {a}")))
            }
            _ => {
                if positional.is_some() {
                    return Err(UsageError(format!("unexpected argument: {a}")));
                }
                positional = Some(a);
            }
        }
        i += 1;
    }

    // Mode resolution, with the conflict matrix.
    if let Some(raw) = tree_args {
        if positional.is_some() {
            return Err(UsageError("file cannot be combined with --tree".into()));
        }
        if net || useless || dramatic {
            return Err(UsageError(
                "--tree cannot be combined with -c, -u or -ul".into(),
            ));
        }
        walk_tree::parse_tree_args(&raw).map_err(UsageError)?;
        return Ok(with_mode(args, Mode::Tree(raw)));
    }

    if net {
        let n = NetArgs {
            url: positional,
            mirrors,
            history,
            dramatic,
            arm_filter: useless && !dramatic,
            permanent,
        };
        if n.url.is_some() && n.mirrors {
            return Err(UsageError(
                "--mirrors is not applicable to a specific URL".into(),
            ));
        }
        if permanent && !(useless && !dramatic) {
            return Err(UsageError("--permanent requires -c -u".into()));
        }
        if useless && !dramatic {
            return Ok(with_mode(args, Mode::Net(n)));
        }
        return Ok(with_mode(args, Mode::Net(n)));
    }

    if permanent {
        return Err(UsageError("--permanent requires -c -u".into()));
    }

    if useless && dramatic {
        args.notes.push("both -u and -ul given; -u wins".into());
    }
    if useless {
        if positional.is_some() {
            return Err(UsageError("file cannot be combined with -u".into()));
        }
        return Ok(with_mode(args, Mode::Useless));
    }
    if dramatic {
        return Ok(with_mode(
            args,
            Mode::Dramatic(positional.map(PathBuf::from)),
        ));
    }
    Ok(with_mode(args, Mode::Scan(positional.map(PathBuf::from))))
}

fn with_mode(mut a: Args, m: Mode) -> Args {
    a.mode = m;
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> Result<Args, UsageError> {
        parse(s.split_whitespace().map(str::to_string))
    }

    #[test]
    fn bare_scans_cwd() {
        assert_eq!(p("").unwrap().mode, Mode::Scan(None));
    }

    #[test]
    fn file_argument() {
        assert_eq!(
            p("main.lua").unwrap().mode,
            Mode::Scan(Some("main.lua".into()))
        );
    }

    #[test]
    fn help_and_version_win() {
        assert_eq!(p("--help").unwrap().mode, Mode::Help);
        assert_eq!(p("--version").unwrap().mode, Mode::Version);
        assert_eq!(p("-c --help").unwrap().mode, Mode::Help);
    }

    #[test]
    fn useless_beats_dramatic() {
        let a = p("-ul -u").unwrap();
        assert_eq!(a.mode, Mode::Useless);
        assert!(a.notes[0].contains("-u wins"));
    }

    #[test]
    fn conflict_matrix() {
        assert!(p("-c example.com --mirrors").is_err());
        assert!(p("--permanent").unwrap_err().0.contains("-c -u"));
        assert!(p("--permanent a.rs").is_err());
        for bad in ["--tree x", "-u --tree", "-ul --tree", "-c --tree"] {
            assert!(p(bad).is_err(), "{bad} should fail");
        }
        assert!(p("a.rs b.rs").is_err());
        assert!(p("--mirrors").is_err());
        assert!(p("--history").is_err());
    }

    #[test]
    fn net_modes() {
        let a = p("-c").unwrap();
        assert!(matches!(a.mode, Mode::Net(_)));
        let a = p("-c example.com").unwrap();
        match a.mode {
            Mode::Net(n) => assert_eq!(n.url.as_deref(), Some("example.com")),
            _ => panic!(),
        }
        let a = p("-c -u").unwrap();
        match a.mode {
            Mode::Net(n) => {
                assert!(n.arm_filter);
                assert!(!n.dramatic);
            }
            _ => panic!(),
        }
        let a = p("-c -ul http://x.test").unwrap();
        match a.mode {
            Mode::Net(n) => {
                assert!(n.dramatic);
                assert_eq!(n.url.as_deref(), Some("http://x.test"));
            }
            _ => panic!(),
        }
    }

    #[test]
    fn permanent_needs_the_pair() {
        assert!(p("-c -u -p").is_ok());
        assert!(p("-c -u --permanent").is_ok());
        assert!(p("-c -ul -p").is_err());
    }

    #[test]
    fn tree_slurps_rest() {
        match p("--tree -L 3 --dirsfirst").unwrap().mode {
            Mode::Tree(t) => assert_eq!(t, vec!["-L", "3", "--dirsfirst"]),
            _ => panic!(),
        }
    }

    #[test]
    fn unknown_flag() {
        assert!(p("--nope").unwrap_err().0.contains("unknown option"));
    }

    #[test]
    fn filter_mode() {
        assert_eq!(p("--filter").unwrap().mode, Mode::Filter);
    }
}
