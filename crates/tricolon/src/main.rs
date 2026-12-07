mod analyze;
mod cli;
mod history;
mod net;
mod render;
mod walk;
mod walk_tree;

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use kitty_core::ansi;
use kitty_core::face;
use kitty_core::paths;
use kitty_core::report::{Report, Status};
use kitty_core::satiety::Hunger;

use analyze::{analyze, AnalyzeOptions};
use cli::{Args, Mode};
use render::Style;

fn main() -> ExitCode {
    ExitCode::from(run() as u8)
}

fn run() -> i32 {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let args = match cli::parse(argv) {
        Ok(a) => a,
        Err(e) => {
            eprintln!(":3: {e}");
            return 2;
        }
    };
    for note in &args.notes {
        eprintln!(":3: note: {note}");
    }
    let style = Style {
        color: color_enabled(&args),
        ascii: args.ascii || !utf8_locale(),
    };
    let analyze_opts = AnalyzeOptions {
        no_clippy: args.no_clippy,
    };

    match &args.mode {
        Mode::Help => {
            print!("{}", cli::HELP);
            0
        }
        Mode::Version => {
            println!("{}", cli::VERSION);
            let _ = Hunger::load();
            0
        }
        Mode::Filter => {
            let mut input = String::new();
            if std::io::stdin().read_to_string(&mut input).is_err() {
                return 1;
            }
            print!("{}", ansi::filt(&input));
            0
        }
        Mode::Useless => {
            let tty = is_tty(1);
            let (text, _) = render::render_useless(seed(), tty);
            print!("{text}");
            0
        }
        Mode::Dramatic(file) => match scan(
            file.clone().or(Some(PathBuf::from("."))).as_deref(),
            &analyze_opts,
        ) {
            Ok(report) => {
                let text = render::render_dramatic(&report, &style);
                if args.json {
                    print_json(&report);
                } else {
                    print!("{text}");
                }
                verdict_code(&report)
            }
            Err(code) => code,
        },
        Mode::Scan(file) => {
            let target = file.clone().unwrap_or_else(|| PathBuf::from("."));
            match scan(Some(&target), &analyze_opts) {
                Ok(report) => {
                    let code = verdict_code(&report);
                    if args.json {
                        print_json(&report);
                    } else {
                        print!("{}", render::render_report(&report, &style));
                    }
                    code
                }
                Err(code) => code,
            }
        }
        Mode::Tree(raw) => {
            let targs = match walk_tree::parse_tree_args(raw) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!(":3: tree: {e}");
                    return 2;
                }
            };
            let mut tree = walk_tree::Tree::new(&style, analyze_opts);
            let (text, counts) = tree.render(Path::new("."), &targs);
            print!("{text}");
            if counts.failed() {
                1
            } else {
                0
            }
        }
        Mode::Net(n) => run_net(&args, n),
    }
}

fn run_net(args: &Args, n: &cli::NetArgs) -> i32 {
    if n.arm_filter {
        if n.permanent {
            if let Err(e) = kitty_core::config::Config::set_permanent_filter(true) {
                eprintln!(":3: {e}");
                return 1;
            }
            println!("filter: permanent. every letter flattens.");
        } else {
            if let Err(e) = paths::write_atomic(&paths::filter_state(), b"1") {
                eprintln!(":3: {e}");
                return 1;
            }
            println!("filter: armed for the next command.");
        }
        if n.permanent {
            return 0;
        }
    } else if kitty_core::config::Config::load().filter_permanent {
        // permanent filter is applied by the shell, nothing to arm
    }

    let mut prober = net::Prober::new(args.offline, args.fake_net.as_deref());
    let targets = match &n.url {
        Some(u) => match net::parse_target(u) {
            Ok(t) => vec![t],
            Err(e) => {
                eprintln!(":3: {e}");
                return 2;
            }
        },
        None => {
            let mut v = net::default_targets(n.mirrors);
            for host in history::frequent(3) {
                if !v.iter().any(|t| t.host == host) && !v.len() >= 8 {
                    if let Ok(t) = net::parse_target(&host) {
                        v.push(net::Target {
                            group: "frequent",
                            ..t
                        });
                    }
                }
            }
            v
        }
    };
    let env = distro_id();
    let mut probes = Vec::new();
    let mut records = Vec::new();
    for target in &targets {
        let p = prober.probe(target);
        records.push(history::Record {
            ts: history::now(),
            target: p.target.name.clone(),
            ms: p.ms,
            bars: p.bars,
            ok: p.ok,
            env: env.clone(),
        });
        probes.push(p);
    }
    if !args.no_history && !n.history || !args.no_history {
        let _ = history::append(&records);
    }

    if n.dramatic {
        let bars = net::median(&probes).map(face::bars_for_ms).unwrap_or(0);
        let text = render::face_line(bars, net::median(&probes));
        print!("{text}");
    } else {
        print!("{}", net::render_table(&probes, style_color(args)));
    }
    if n.history {
        print!("\n{}", history::render(&history::recent(10)));
    }
    let failed = probes.iter().any(|p| !p.ok);
    if failed {
        1
    } else {
        0
    }
}

fn scan(target: Option<&Path>, opts: &AnalyzeOptions) -> Result<Report, i32> {
    let mut report = Report::default();
    let target = target.unwrap_or(Path::new("."));
    if target.is_file() {
        if let Some(r) = analyze(target, opts) {
            report.push(r);
        } else {
            eprintln!(":3: unsupported file: {}", target.display());
            return Err(3);
        }
        return Ok(report);
    }
    if !target.is_dir() {
        eprintln!(":3: no such file or directory: {}", target.display());
        return Err(2);
    }
    let files = walk::collect_files(target, &walk::WalkOptions::default());
    let queue = std::sync::Mutex::new(files.into_iter().collect::<std::collections::VecDeque<_>>());
    let results = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| loop {
                let next = queue.lock().unwrap().pop_front();
                let Some(path) = next else { break };
                if let Some(report) = analyze(&path, opts) {
                    results.lock().unwrap().push(report);
                }
            });
        }
    });
    report.files = results.into_inner().unwrap();
    if report.files.is_empty() {
        eprintln!(":3: nothing to sniff at");
        return Err(3);
    }
    report.sort();
    Ok(report)
}

fn print_json(report: &Report) {
    let payload = serde_json::json!({
        "summary": report.summary(),
        "verdict": report.verdict(),
        "files": report.files,
    });
    println!(
        "{}",
        serde_json::to_string_pretty(&payload).unwrap_or_default()
    );
}

fn verdict_code(report: &Report) -> i32 {
    match report.verdict() {
        Status::Fail => 1,
        Status::Warn | Status::Healthy | Status::Skipped => 0,
    }
}

fn color_enabled(args: &Args) -> bool {
    if args.no_color || std::env::var_os("NO_COLOR").is_some() {
        return false;
    }
    is_tty(1) && std::env::var("TERM").map(|t| t != "dumb").unwrap_or(false)
}

fn style_color(args: &Args) -> bool {
    color_enabled(args)
}

fn is_tty(fd: i32) -> bool {
    unsafe { libc::isatty(fd) == 1 }
}

fn utf8_locale() -> bool {
    let lang = std::env::var("LC_ALL")
        .or_else(|_| std::env::var("LC_CTYPE"))
        .or_else(|_| std::env::var("LANG"))
        .unwrap_or_default();
    lang.to_ascii_lowercase().contains("utf-8")
        || lang.to_ascii_lowercase().contains("utf8")
        || lang.is_empty()
}

fn seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(7)
}

fn distro_id() -> String {
    std::fs::read_to_string("/etc/os-release")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("ID="))
                .map(|l| l.trim_start_matches("ID=").trim_matches('"').to_string())
        })
        .unwrap_or_else(|| "unknown".into())
}

#[allow(dead_code)]
fn flush() {
    let _ = std::io::stdout().flush();
}
