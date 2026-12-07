use kitty_core::face;
use kitty_core::report::{Report, Severity, Status};

pub struct Style {
    pub color: bool,
    pub ascii: bool,
}

impl Style {
    fn paint(&self, s: &str, color: &str) -> String {
        if self.color {
            format!("{color}{s}\x1b[0m")
        } else {
            s.to_string()
        }
    }
}

pub fn render_report(report: &Report, style: &Style) -> String {
    let mut out = String::new();
    if report.files.is_empty() {
        out.push_str("nothing to sniff at\n");
        return out;
    }
    for f in &report.files {
        let badge = f.status.badge(style.ascii);
        let path = kitty_core::paths::shorten(&f.path);
        out.push_str(&format!(
            " {} {}\n",
            style.paint(badge, f.status.color()),
            path
        ));
        for finding in &f.findings {
            let sev = match finding.severity {
                Severity::Error => "\x1b[31m",
                Severity::Warn => "\x1b[33m",
                Severity::Info => "\x1b[90m",
            };
            let line = finding.line.map(|l| format!(":{l}")).unwrap_or_default();
            out.push_str(&format!(
                "    {}{} {}\n",
                style.paint("·", sev),
                style.paint(&line, sev),
                finding.message
            ));
        }
    }
    out.push('\n');
    out.push_str(&report.summary());
    out.push('\n');
    out
}

pub fn render_dramatic(report: &Report, style: &Style) -> String {
    if report.files.is_empty() {
        return "The stage is empty. Not a single line dares to perform.\n".into();
    }
    let mut out = String::new();
    out.push_str("Gather round, and behold the saga of your code.\n\n");
    for f in &report.files {
        let path = kitty_core::paths::shorten(&f.path);
        let opening = match f.status {
            Status::Healthy => format!("Behold {path}, a specimen of quiet dignity."),
            Status::Warn => {
                format!("{path} walks the stage with a limp, and the audience murmurs.")
            }
            Status::Fail => {
                format!("{path} collapses before the first act, and the lights flicker.")
            }
            Status::Skipped => format!("{path} never shows. The understudy reads its name."),
        };
        out.push_str(&opening);
        out.push('\n');
        let errors = f
            .findings
            .iter()
            .filter(|x| x.severity == Severity::Error)
            .count();
        let warns = f
            .findings
            .iter()
            .filter(|x| x.severity == Severity::Warn)
            .count();
        if errors + warns > 0 {
            out.push_str(&format!(
                "  The chorus reports {errors} fatal blows and {warns} wounded lines.\n"
            ));
        }
        for finding in f
            .findings
            .iter()
            .filter(|x| x.severity != Severity::Info)
            .take(4)
        {
            let line = finding
                .line
                .map(|l| format!("line {l}"))
                .unwrap_or_else(|| "somewhere".into());
            out.push_str(&format!("  {} — {}\n", line, finding.message));
        }
        out.push('\n');
    }
    let tally = report.tally();
    out.push_str(&format!(
        "And so the curtain falls: {} files, {} graves, {} bruises.\n",
        tally.files, tally.fail, tally.warn
    ));
    out.push_str(match report.verdict() {
        Status::Fail => "Your code does not work. The cat weeps.\n",
        Status::Warn => "Your code works, though the cat side-eyes it.\n",
        _ => "Your code works. The cat is unimpressed, but warm.\n",
    });
    if style.color {
        out.push_str("\x1b[2m(still 0% productivity)\x1b[0m\n");
    }
    out
}

const CATS: &[&str] = &[
    " /\\_/\\\n( o.o )\n > ^ <",
    " /\\_/\\\n( -.- )  zzz\n > ^ <",
    " /\\_/\\\n( o.o )~ meow\n > ^ <",
    " /\\_/\\\n( O.O ) !!\n > ^ <",
];

const MEOWS: &[&str] = &[
    "meow", "mrow", "mrrp", "mew", "mraow", "prrt", "meow?", "MRAAOW", "mew mew",
];

pub fn render_useless(seed: u64, tty: bool) -> (String, u64) {
    let mut state = seed | 1;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut out = String::new();
    out.push('\n');
    for _ in 0..3 {
        out.push_str(CATS[(next() % CATS.len() as u64) as usize]);
        out.push_str("\n\n");
        for _ in 0..((next() % 3) + 1) {
            out.push_str(MEOWS[(next() % MEOWS.len() as u64) as usize]);
            out.push(' ');
        }
        out.push_str("\n\n");
    }
    out.push_str("productivity: 0%\ncat: satisfied\n");
    let _ = tty;
    (out, state)
}

pub fn face_line(bars: u8, ms: Option<f64>) -> String {
    let verdict = match bars {
        5 | 4 => "the cat is pleased",
        3 => "the cat can hear you",
        2 => "the cat squints",
        1 => "the cat is unimpressed",
        _ => "the cat sees nothing",
    };
    let ms = ms
        .map(|m| format!("{m:.0} ms"))
        .unwrap_or_else(|| "unreachable".into());
    format!("{}\n{ms} — {verdict}\n", face::signal_face(bars))
}

#[cfg(test)]
mod tests {
    use super::*;
    use kitty_core::report::{FileReport, Finding};

    fn report() -> Report {
        let mut r = Report::default();
        r.push(FileReport {
            path: "src/lib.rs".into(),
            language: "rust",
            lines: 10,
            status: Status::Warn,
            findings: vec![Finding::warn("debug", Some(3), "leftover debug output")],
            no_tool: false,
        });
        r
    }

    #[test]
    fn normal_and_dramatic() {
        let style = Style {
            color: false,
            ascii: true,
        };
        let text = render_report(&report(), &style);
        assert!(text.contains("leftover debug output"));
        let text = render_dramatic(&report(), &style);
        assert!(text.contains("saga"));
        assert!(text.contains("src/lib.rs"));
    }

    #[test]
    fn useless_is_deterministic() {
        let (a, s1) = render_useless(7, false);
        let (b, s2) = render_useless(7, false);
        assert_eq!(a, b);
        assert_eq!(s1, s2);
        assert!(a.contains("productivity"));
    }

    #[test]
    fn faces_scale() {
        assert!(face_line(5, Some(20.0)).contains("pleased"));
        assert!(face_line(0, None).contains("unreachable"));
    }
}
