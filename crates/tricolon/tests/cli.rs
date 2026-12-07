use std::io::Write;
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_tricolon")
}

fn run(args: &[&str]) -> std::process::Output {
    Command::new(bin()).args(args).output().unwrap()
}

fn fixture(body: &str, name: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(name), body).unwrap();
    dir
}

#[test]
fn help_and_version() {
    let out = run(&["--help"]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("con-cat-enated command suite"));
    let out = run(&["--version"]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).starts_with(":3 "));
}

#[test]
fn conflict_matrix_exits_two() {
    for args in [
        vec!["-c", "example.com", "--mirrors"],
        vec!["--permanent"],
        vec!["a.rs", "--tree"],
        vec!["-c", "-ul", "-p"],
        vec!["a", "b"],
        vec!["--nope"],
    ] {
        let out = run(&args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
    }
}

#[test]
fn scans_files_and_directories() {
    let healthy = fixture("fn main() {}\n", "ok.rs");
    let out = run(&[
        healthy.path().join("ok.rs").to_str().unwrap(),
        "--no-clippy",
    ]);
    assert_eq!(out.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&out.stdout).contains("your code works"));

    let broken = fixture("fn main( {\n", "bad.rs");
    let out = run(&[broken.path().to_str().unwrap(), "--no-clippy"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stdout).contains("does not work"));
}

#[test]
fn json_reports_verdict() {
    let dir = fixture("fn a() {}\n", "a.rs");
    let out = run(&[dir.path().to_str().unwrap(), "--json", "--no-clippy"]);
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["verdict"], "healthy");
    assert!(v["files"].as_array().unwrap().len() == 1);
}

#[test]
fn filter_mode_maps_letters() {
    let mut child = Command::new(bin())
        .arg("--filter")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"Left \x1b[31mRed\x1b[0m\n")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "Weft \x1b[31mWed\x1b[0m\n"
    );
}

#[test]
fn armed_filter_writes_state() {
    let dir = tempfile::tempdir().unwrap();
    let out = Command::new(bin())
        .args(["-c", "-u"])
        .env("TRICOLON_STATE_DIR", dir.path())
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(dir.path().join("pending-filter").exists());
    assert!(String::from_utf8_lossy(&out.stdout).contains("armed"));
}

#[test]
fn tree_has_badges() {
    let dir = fixture("fn a() {}\n", "ok.rs");
    std::fs::write(dir.path().join("bad.rs"), "fn a( {\n").unwrap();
    let out = Command::new(bin())
        .args(["--no-clippy", "--ascii", "--tree"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(out.status.code().is_some());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("[+] ok.rs"));
    assert!(text.contains("[x] bad.rs"));
}

#[test]
fn tree_rejects_unknown_flag() {
    let out = run(&["--tree", "-J"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("invalid option"));
}

#[test]
fn net_face_uses_signal() {
    let out = run(&["-c", "-ul", "example.com", "--fake-net=20"]);
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("=(:3)="));
    assert!(text.contains("pleased"));

    let out = run(&["-c", "-ul", "example.com", "--fake-net=4000"]);
    assert!(String::from_utf8_lossy(&out.stdout).contains("x_x"));
}

#[test]
fn useless_and_dramatic() {
    let out = run(&["-u"]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("productivity"));

    let dir = fixture("fn main( {\n", "a.rs");
    let out = run(&["-ul", dir.path().to_str().unwrap(), "--no-clippy"]);
    assert!(String::from_utf8_lossy(&out.stdout).contains("saga"));
}

#[test]
fn offline_net_fails_without_fake() {
    let dir = tempfile::tempdir().unwrap();
    let out = Command::new(bin())
        .args(["-c", "example.com", "--offline"])
        .env("TRICOLON_STATE_DIR", dir.path())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
}

#[test]
fn scans_its_own_repo_without_compiling() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = Command::new(bin())
        .args(["--no-clippy", "--no-color", "."])
        .current_dir(root)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("your code works"));
    assert!(text.contains("file(s)"));
}
