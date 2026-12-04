use std::process::Command;

#[test]
fn bootstrap_cli_reports_not_implemented_and_fails() {
    let exe = env!("CARGO_BIN_EXE_graph-cli");
    let output = Command::new(exe)
        .arg("graph1_simple_50.txt")
        .output()
        .expect("failed to invoke graph-cli binary");

    assert!(
        !output.status.success(),
        "bootstrap placeholder must exit with non-zero status"
    );
    assert!(
        output.stdout.is_empty(),
        "bootstrap placeholder must not emit fake analysis to stdout"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("not yet implemented"),
        "expected not-implemented message on stderr, got: {stderr}"
    );
}
