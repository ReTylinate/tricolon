use std::io::Write;

use serde::{Deserialize, Serialize};

use kitty_core::paths;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Record {
    pub ts: u64,
    pub target: String,
    pub ms: Option<f64>,
    pub bars: u8,
    pub ok: bool,
    pub env: String,
}

pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn append(records: &[Record]) -> std::io::Result<()> {
    if records.is_empty() {
        return Ok(());
    }
    paths::ensure_dir(&paths::tri_state_dir())?;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(paths::history_file())?;
    for r in records {
        writeln!(f, "{}", serde_json::to_string(r)?)?;
    }
    Ok(())
}

pub fn recent(limit: usize) -> Vec<Record> {
    let Ok(text) = std::fs::read_to_string(paths::history_file()) else {
        return Vec::new();
    };
    let mut v: Vec<Record> = text
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    v.sort_by_key(|r| r.ts);
    v.into_iter().rev().take(limit).collect()
}

pub fn frequent(limit: usize) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(paths::history_file()) else {
        return Vec::new();
    };
    let mut counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for line in text.lines() {
        if let Ok(r) = serde_json::from_str::<Record>(line) {
            if r.ok {
                *counts.entry(r.target).or_default() += 1;
            }
        }
    }
    let mut v: Vec<_> = counts.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v.into_iter().take(limit).map(|(t, _)| t).collect()
}

pub fn render(records: &[Record]) -> String {
    if records.is_empty() {
        return "no history yet\n".into();
    }
    let mut out = String::from("recent runs\n");
    for r in records {
        let when = r.ts.to_string();
        let ms =
            r.ms.map(|m| format!("{m:.0} ms"))
                .unwrap_or_else(|| "failed".into());
        out.push_str(&format!("{}  {:>9}  {}\n", when, ms, r.target));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(target: &str, ok: bool) -> Record {
        Record {
            ts: 1,
            target: target.into(),
            ms: Some(5.0),
            bars: 5,
            ok,
            env: "linux".into(),
        }
    }

    #[test]
    fn appends_and_reads() {
        let dir = tempfile::tempdir().unwrap();
        std::env::set_var("TRICOLON_STATE_DIR", dir.path());
        append(&[rec("a.test", true), rec("b.test", false)]).unwrap();
        assert_eq!(recent(10).len(), 2);
        assert_eq!(frequent(5), vec!["a.test"]);
        assert!(render(&[]).contains("no history"));
    }
}
