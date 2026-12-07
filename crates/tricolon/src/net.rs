use std::io::Write;
use std::net::{TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};

use kitty_core::face;

#[derive(Debug, Clone, PartialEq)]
pub struct Target {
    pub name: String,
    pub host: String,
    pub port: u16,
    pub group: &'static str,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Probe {
    pub target: Target,
    pub ok: bool,
    pub ms: Option<f64>,
    pub bars: u8,
    pub note: String,
}

pub fn parse_target(raw: &str) -> Result<Target, String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Err("empty destination".into());
    }
    let (scheme, rest) = match raw.split_once("://") {
        Some((s, r)) => (s.to_ascii_lowercase(), r),
        None => ("https".into(), raw),
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    let (host, port) = match authority.rsplit_once(':') {
        Some((h, p)) if !h.is_empty() && p.chars().all(|c| c.is_ascii_digit()) => (
            h.to_string(),
            p.parse::<u16>().map_err(|_| "bad port".to_string())?,
        ),
        _ => {
            let port = if scheme == "http" { 80 } else { 443 };
            (authority.to_string(), port)
        }
    };
    if host.is_empty() || host.contains(' ') {
        return Err(format!("cannot parse destination: {raw}"));
    }
    Ok(Target {
        name: host.clone(),
        host,
        port,
        group: "given",
    })
}

pub fn default_targets(include_mirrors: bool) -> Vec<Target> {
    let mut v: Vec<Target> = [
        ("example.com", 443),
        ("cloudflare.com", 443),
        ("github.com", 443),
        ("wikipedia.org", 443),
        ("archlinux.org", 443),
    ]
    .into_iter()
    .map(|(h, p)| Target {
        name: h.into(),
        host: h.into(),
        port: p,
        group: "majors",
    })
    .collect();
    if include_mirrors {
        for (h, p) in [
            ("crates.io", 443),
            ("registry.npmjs.org", 443),
            ("pypi.org", 443),
            ("deb.debian.org", 80),
            ("mirror.rackspace.com", 80),
        ] {
            v.push(Target {
                name: h.into(),
                host: h.into(),
                port: p,
                group: "mirrors",
            });
        }
    }
    v
}

pub struct Prober {
    pub offline: bool,
    fake: Vec<f64>,
    used: usize,
}

impl Prober {
    pub fn new(offline: bool, fake: Option<&str>) -> Self {
        let fake = fake
            .map(|s| s.split(',').filter_map(|p| p.trim().parse().ok()).collect())
            .unwrap_or_default();
        Self {
            offline,
            fake,
            used: 0,
        }
    }

    pub fn probe(&mut self, target: &Target) -> Probe {
        if self.offline && self.fake.is_empty() {
            return Probe {
                target: target.clone(),
                ok: false,
                ms: None,
                bars: 0,
                note: "offline".into(),
            };
        }
        if !self.fake.is_empty() {
            let ms = self.fake[self.used.min(self.fake.len() - 1)];
            self.used += 1;
            return Probe {
                target: target.clone(),
                ok: true,
                ms: Some(ms),
                bars: face::bars_for_ms(ms),
                note: "simulated".into(),
            };
        }
        let start = Instant::now();
        let addr = match (target.host.as_str(), target.port).to_socket_addrs() {
            Ok(mut addrs) => match addrs.next() {
                Some(a) => a,
                None => return fail(target, "no address"),
            },
            Err(e) => return fail(target, &format!("dns: {e}")),
        };
        match TcpStream::connect_timeout(&addr, Duration::from_secs(3)) {
            Ok(mut s) => {
                let _ = s.set_write_timeout(Some(Duration::from_secs(2)));
                if target.port == 80 {
                    let _ = s.write_all(
                        format!("HEAD / HTTP/1.0\r\nHost: {}\r\n\r\n", target.host).as_bytes(),
                    );
                }
                let ms = start.elapsed().as_secs_f64() * 1000.0;
                Probe {
                    target: target.clone(),
                    ok: true,
                    ms: Some(ms),
                    bars: face::bars_for_ms(ms),
                    note: String::new(),
                }
            }
            Err(e) => fail(target, &e.to_string()),
        }
    }
}

fn fail(target: &Target, note: &str) -> Probe {
    Probe {
        target: target.clone(),
        ok: false,
        ms: None,
        bars: 0,
        note: note.to_string(),
    }
}

pub fn median(probes: &[Probe]) -> Option<f64> {
    let mut v: Vec<f64> = probes.iter().filter_map(|p| p.ms).collect();
    if v.is_empty() {
        return None;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    Some(v[v.len() / 2])
}

pub fn render_table(probes: &[Probe], color: bool) -> String {
    let mut out = String::new();
    let mut group = "";
    for p in probes {
        if p.target.group != group {
            group = p.target.group;
            if group == "mirrors" {
                out.push_str("\npackage mirrors\n");
            }
        }
        let bar = if color {
            let c = match p.bars {
                0..=1 => "\x1b[31m",
                2..=3 => "\x1b[33m",
                _ => "\x1b[32m",
            };
            format!("{c}{}\x1b[0m", face::bar_text(p.bars))
        } else {
            face::bar_text(p.bars)
        };
        let latency =
            p.ms.map(|m| format!("{m:>7.1} ms"))
                .unwrap_or_else(|| format!("{:>10}", p.note));
        out.push_str(&format!("{bar}  {latency}  {}\n", p.target.name));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_destinations() {
        let t = parse_target("https://example.com/x").unwrap();
        assert_eq!((t.host.as_str(), t.port), ("example.com", 443));
        let t = parse_target("example.com").unwrap();
        assert_eq!(t.port, 443);
        let t = parse_target("http://example.com").unwrap();
        assert_eq!(t.port, 80);
        let t = parse_target("example.com:8080").unwrap();
        assert_eq!(t.port, 8080);
        assert!(parse_target("").is_err());
        assert!(parse_target("a b").is_err());
    }

    #[test]
    fn fake_probe_is_deterministic() {
        let mut p = Prober::new(false, Some("50,300"));
        let t = Target {
            name: "a".into(),
            host: "a".into(),
            port: 443,
            group: "majors",
        };
        assert_eq!(p.probe(&t).bars, 4);
        assert_eq!(p.probe(&t).bars, 2);
        assert_eq!(p.probe(&t).bars, 2); // clamps to last
    }

    #[test]
    fn offline_fails() {
        let mut p = Prober::new(true, None);
        let t = Target {
            name: "a".into(),
            host: "a".into(),
            port: 443,
            group: "majors",
        };
        let r = p.probe(&t);
        assert!(!r.ok);
        assert_eq!(r.bars, 0);
    }

    #[test]
    fn median_ignores_failures() {
        let t = Target {
            name: "a".into(),
            host: "a".into(),
            port: 443,
            group: "x",
        };
        let probes = vec![
            Probe {
                target: t.clone(),
                ok: true,
                ms: Some(10.0),
                bars: 5,
                note: String::new(),
            },
            Probe {
                target: t.clone(),
                ok: true,
                ms: Some(30.0),
                bars: 5,
                note: String::new(),
            },
            Probe {
                target: t,
                ok: false,
                ms: None,
                bars: 0,
                note: "x".into(),
            },
        ];
        assert_eq!(median(&probes), Some(30.0));
    }
}
