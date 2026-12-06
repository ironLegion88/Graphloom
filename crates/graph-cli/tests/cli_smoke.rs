use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .parent()
        .expect("repo root")
        .to_path_buf()
}

#[test]
fn cli_succeeds_on_graph1_fixture() {
    let exe = env!("CARGO_BIN_EXE_graph-cli");
    let graph1 = repo_root().join("graph1_simple_50.txt");
    let output = Command::new(exe)
        .arg(&graph1)
        .output()
        .expect("failed to invoke graph-cli binary");

    assert!(
        output.status.success(),
        "expected exit 0, got {:?}; stderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.stderr.is_empty(),
        "expected empty stderr on success, got: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).expect("stdout must be valid UTF-8");
    assert!(stdout.starts_with("DIRECTED GRAPH ANALYSIS\n"));
    assert!(stdout.ends_with('\n'));
}

#[test]
fn cli_rejects_zero_arguments() {
    let exe = env!("CARGO_BIN_EXE_graph-cli");
    let output = Command::new(exe)
        .output()
        .expect("failed to invoke graph-cli binary");

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Usage:"),
        "expected usage on stderr, got: {stderr}"
    );
}

#[test]
fn cli_rejects_extra_arguments() {
    let exe = env!("CARGO_BIN_EXE_graph-cli");
    let output = Command::new(exe)
        .args(["a.txt", "b.txt"])
        .output()
        .expect("failed to invoke graph-cli binary");

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Usage:"),
        "expected usage on stderr, got: {stderr}"
    );
}

#[test]
fn cli_fails_cleanly_on_missing_file() {
    let exe = env!("CARGO_BIN_EXE_graph-cli");
    let missing = repo_root().join("definitely_missing_graph_file_12345.txt");
    let output = Command::new(exe)
        .arg(&missing)
        .output()
        .expect("failed to invoke graph-cli binary");

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(!output.stderr.is_empty());
}

#[test]
fn cli_fails_cleanly_on_malformed_file() {
    let exe = env!("CARGO_BIN_EXE_graph-cli");
    let temp_path = std::env::temp_dir().join(format!(
        "graphloom_cli_smoke_malformed_{}.txt",
        std::process::id()
    ));
    fs::write(&temp_path, "3 1\n0 99\n").expect("write temp malformed file");

    let output = Command::new(exe)
        .arg(&temp_path)
        .output()
        .expect("failed to invoke graph-cli binary");
    let _ = fs::remove_file(&temp_path);

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(!output.stderr.is_empty());
}
