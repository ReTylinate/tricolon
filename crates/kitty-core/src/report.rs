use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Info,
    Warn,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Healthy,
    Warn,
    Fail,
    Skipped,
}

impl Status {
    pub fn badge(&self, ascii: bool) -> &'static str {
        match (self, ascii) {
            (Status::Healthy, false) => "✓",
            (Status::Healthy, true) => "+",
            (Status::Warn, false) => "!",
            (Status::Warn, true) => "!",
            (Status::Fail, false) => "✗",
            (Status::Fail, true) => "x",
            (Status::Skipped, false) => "?",
            (Status::Skipped, true) => "?",
        }
    }

    pub fn color(&self) -> &'static str {
        match self {
            Status::Healthy => "\x1b[32m",
            Status::Warn => "\x1b[33m",
            Status::Fail => "\x1b[31m",
            Status::Skipped => "\x1b[90m",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Finding {
    pub rule: &'static str,
    pub severity: Severity,
    pub line: Option<usize>,
    pub message: String,
}

impl Finding {
    pub fn info(rule: &'static str, line: Option<usize>, message: impl Into<String>) -> Self {
        Self {
            rule,
            severity: Severity::Info,
            line,
            message: message.into(),
        }
    }
    pub fn warn(rule: &'static str, line: Option<usize>, message: impl Into<String>) -> Self {
        Self {
            rule,
            severity: Severity::Warn,
            line,
            message: message.into(),
        }
    }
    pub fn error(rule: &'static str, line: Option<usize>, message: impl Into<String>) -> Self {
        Self {
            rule,
            severity: Severity::Error,
            line,
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct FileReport {
    pub path: PathBuf,
    #[serde(skip)]
    pub language: &'static str,
    pub lines: usize,
    pub status: Status,
    pub findings: Vec<Finding>,
    #[serde(skip)]
    pub no_tool: bool,
}

impl FileReport {
    pub fn verdict(&mut self) {
        if self.status == Status::Skipped {
            return;
        }
        if self.findings.iter().any(|f| f.severity == Severity::Error) {
            self.status = Status::Fail;
        } else if self.findings.iter().any(|f| f.severity == Severity::Warn) {
            self.status = Status::Warn;
        } else {
            self.status = Status::Healthy;
        }
    }
}

#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct Report {
    pub files: Vec<FileReport>,
    pub skipped: usize,
}

impl Report {
    pub fn push(&mut self, file: FileReport) {
        self.files.push(file);
    }

    pub fn sort(&mut self) {
        self.files.sort_by(|a, b| a.path.cmp(&b.path));
    }

    pub fn tally(&self) -> Tally {
        let mut t = Tally::default();
        for f in &self.files {
            match f.status {
                Status::Healthy => t.healthy += 1,
                Status::Warn => t.warn += 1,
                Status::Fail => t.fail += 1,
                Status::Skipped => t.skipped += 1,
            }
            t.findings += f.findings.len();
        }
        t.files = self.files.len();
        t
    }

    pub fn verdict(&self) -> Status {
        let t = self.tally();
        if t.fail > 0 {
            Status::Fail
        } else if t.warn > 0 {
            Status::Warn
        } else if t.files == 0 {
            Status::Skipped
        } else {
            Status::Healthy
        }
    }

    pub fn summary(&self) -> String {
        let t = self.tally();
        if t.files == 0 {
            return "nothing to sniff at".into();
        }
        let verdict = match self.verdict() {
            Status::Fail => "your code does not work",
            Status::Warn => "your code works, but it smells",
            _ => "your code works",
        };
        format!(
            "{verdict} — {} file(s): {} healthy, {} warn, {} failing, {} skipped, {} finding(s)",
            t.files, t.healthy, t.warn, t.fail, t.skipped, t.findings
        )
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Tally {
    pub files: usize,
    pub healthy: usize,
    pub warn: usize,
    pub fail: usize,
    pub skipped: usize,
    pub findings: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fr(status: Status, findings: Vec<Finding>) -> FileReport {
        FileReport {
            path: PathBuf::from("x.rs"),
            language: "rust",
            lines: 1,
            status,
            findings,
            no_tool: false,
        }
    }

    #[test]
    fn error_beats_warn() {
        let mut f = fr(Status::Healthy, vec![Finding::warn("todo", None, "todo")]);
        f.verdict();
        assert_eq!(f.status, Status::Warn);
        f.findings.push(Finding::error("parse", None, "boom"));
        f.verdict();
        assert_eq!(f.status, Status::Fail);
    }

    #[test]
    fn verdict_tallies() {
        let mut r = Report::default();
        r.push(fr(Status::Healthy, vec![]));
        assert_eq!(r.verdict(), Status::Healthy);
        r.push(fr(Status::Fail, vec![]));
        assert_eq!(r.verdict(), Status::Fail);
        assert_eq!(r.summary(), "your code does not work — 2 file(s): 1 healthy, 0 warn, 1 failing, 0 skipped, 0 finding(s)");
    }

    #[test]
    fn empty_report() {
        let r = Report::default();
        assert_eq!(r.verdict(), Status::Skipped);
        assert_eq!(r.summary(), "nothing to sniff at");
    }
}
