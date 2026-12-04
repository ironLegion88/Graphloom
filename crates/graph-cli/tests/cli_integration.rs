use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use graph_cli::{CliError, load_graph, write_analysis};
use graph_core::{Edge, Graph};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .parent()
        .expect("repo root")
        .to_path_buf()
}

fn run_cli_on_path(path: &Path) -> String {
    let exe = env!("CARGO_BIN_EXE_graph-cli");
    let output = Command::new(exe)
        .arg(path)
        .output()
        .expect("failed to invoke graph-cli binary");

    assert!(
        output.status.success(),
        "graph-cli failed on {} with {:?}: {}",
        path.display(),
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.stderr.is_empty(),
        "unexpected stderr on {}: {}",
        path.display(),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("stdout must be valid UTF-8")
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
enum JsonValue {
    Null,
    Bool(bool),
    Number(usize),
    String(String),
    Array(Vec<JsonValue>),
    Object(BTreeMap<String, JsonValue>),
}

impl JsonValue {
    fn as_usize(&self) -> usize {
        match self {
            Self::Number(n) => *n,
            other => panic!("expected number, got {other:?}"),
        }
    }

    fn as_str(&self) -> &str {
        match self {
            Self::String(s) => s,
            other => panic!("expected string, got {other:?}"),
        }
    }

    fn as_array(&self) -> &[JsonValue] {
        match self {
            Self::Array(items) => items,
            other => panic!("expected array, got {other:?}"),
        }
    }

    fn as_object(&self) -> &BTreeMap<String, JsonValue> {
        match self {
            Self::Object(map) => map,
            other => panic!("expected object, got {other:?}"),
        }
    }

    fn get(&self, key: &str) -> &JsonValue {
        self.as_object()
            .get(key)
            .unwrap_or_else(|| panic!("missing JSON key {key:?}"))
    }
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            bytes: input.as_bytes(),
            pos: 0,
        }
    }

    fn skip_ws(&mut self) {
        while let Some(&b) = self.bytes.get(self.pos) {
            if matches!(b, b' ' | b'\n' | b'\r' | b'\t') {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn parse_value(&mut self) -> JsonValue {
        self.skip_ws();
        let b = *self.bytes.get(self.pos).expect("unexpected EOF in JSON");
        match b {
            b'{' => self.parse_object(),
            b'[' => self.parse_array(),
            b'"' => JsonValue::String(self.parse_string()),
            b't' => {
                assert!(self.bytes[self.pos..].starts_with(b"true"));
                self.pos += 4;
                JsonValue::Bool(true)
            }
            b'f' => {
                assert!(self.bytes[self.pos..].starts_with(b"false"));
                self.pos += 5;
                JsonValue::Bool(false)
            }
            b'n' => {
                assert!(self.bytes[self.pos..].starts_with(b"null"));
                self.pos += 4;
                JsonValue::Null
            }
            b'0'..=b'9' => JsonValue::Number(self.parse_usize()),
            other => panic!("unexpected JSON byte {:?}", other as char),
        }
    }

    fn parse_usize(&mut self) -> usize {
        let start = self.pos;
        while let Some(&b) = self.bytes.get(self.pos) {
            if b.is_ascii_digit() {
                self.pos += 1;
            } else {
                break;
            }
        }
        std::str::from_utf8(&self.bytes[start..self.pos])
            .expect("digits are UTF-8")
            .parse::<usize>()
            .expect("valid usize")
    }

    fn parse_string(&mut self) -> String {
        assert_eq!(self.bytes[self.pos], b'"');
        self.pos += 1;
        let mut out = String::new();
        while let Some(&b) = self.bytes.get(self.pos) {
            self.pos += 1;
            match b {
                b'"' => return out,
                b'\\' => {
                    let esc = *self.bytes.get(self.pos).expect("unterminated escape");
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        other => panic!("unsupported JSON escape \\{}", other as char),
                    }
                }
                other => out.push(other as char),
            }
        }
        panic!("unterminated JSON string");
    }

    fn parse_array(&mut self) -> JsonValue {
        assert_eq!(self.bytes[self.pos], b'[');
        self.pos += 1;
        let mut items = Vec::new();
        self.skip_ws();
        if self.bytes.get(self.pos) == Some(&b']') {
            self.pos += 1;
            return JsonValue::Array(items);
        }
        loop {
            items.push(self.parse_value());
            self.skip_ws();
            match self.bytes.get(self.pos) {
                Some(&b',') => self.pos += 1,
                Some(&b']') => {
                    self.pos += 1;
                    return JsonValue::Array(items);
                }
                other => panic!("unexpected token in array: {other:?}"),
            }
        }
    }

    fn parse_object(&mut self) -> JsonValue {
        assert_eq!(self.bytes[self.pos], b'{');
        self.pos += 1;
        let mut map = BTreeMap::new();
        self.skip_ws();
        if self.bytes.get(self.pos) == Some(&b'}') {
            self.pos += 1;
            return JsonValue::Object(map);
        }
        loop {
            self.skip_ws();
            let key = self.parse_string();
            self.skip_ws();
            assert_eq!(self.bytes[self.pos], b':');
            self.pos += 1;
            let value = self.parse_value();
            map.insert(key, value);
            self.skip_ws();
            match self.bytes.get(self.pos) {
                Some(&b',') => self.pos += 1,
                Some(&b'}') => {
                    self.pos += 1;
                    return JsonValue::Object(map);
                }
                other => panic!("unexpected token in object: {other:?}"),
            }
        }
    }
}

fn parse_json(text: &str) -> JsonValue {
    let mut parser = JsonParser::new(text);
    let val = parser.parse_value();
    parser.skip_ws();
    assert_eq!(parser.pos, parser.bytes.len(), "trailing data in JSON");
    val
}

fn verify_stdout_against_reference(output: &str, ref_path: &Path) {
    let ref_text = fs::read_to_string(ref_path).expect("read reference JSON");
    let reference = parse_json(&ref_text);
    assert_eq!(
        reference.get("kind").as_str(),
        "independent_reference_not_rust_output"
    );

    assert!(output.ends_with('\n'), "stdout must end with newline");
    assert!(
        !output.contains('{') && !output.contains('}'),
        "stdout must not contain JSON"
    );

    let mut lines = output.lines().filter(|line| !line.trim().is_empty());
    let mut take = |expected: &str| {
        let actual = lines.next();
        assert_eq!(
            actual,
            Some(expected),
            "output mismatch: expected {expected:?}, got {actual:?}"
        );
    };

    take("DIRECTED GRAPH ANALYSIS");
    take(&format!("Nodes: {}", reference.get("nodes").as_usize()));
    take(&format!("Edges: {}", reference.get("edges").as_usize()));
    take("CYCLE DETECTION");

    let cycles = reference.get("cycles").as_array();
    take(&format!("Simple cycles found: {}", cycles.len()));
    if cycles.is_empty() {
        take("Graph is acyclic.");
    }
    for (idx, cycle_val) in cycles.iter().enumerate() {
        let cycle: Vec<usize> = cycle_val
            .as_array()
            .iter()
            .map(JsonValue::as_usize)
            .collect();
        let mut parts: Vec<String> = cycle.iter().map(ToString::to_string).collect();
        parts.push(cycle[0].to_string());
        take(&format!("Cycle {}: {}", idx + 1, parts.join(" -> ")));
    }

    take("CYCLE RESOLUTION");
    take("Policy: DFS back-edge removal");
    let removed_edges = reference.get("removed_edges").as_array();
    take(&format!("Removed edges: {}", removed_edges.len()));
    for edge_val in removed_edges {
        let pair = edge_val.as_array();
        take(&format!(
            "  {} -> {}",
            pair[0].as_usize(),
            pair[1].as_usize()
        ));
    }
    take(&format!(
        "Remaining edges: {}",
        reference.get("resolved_edges").as_usize()
    ));
    take("Resolved graph is acyclic: yes");
    take(&format!(
        "Original reachable pairs: {}",
        reference.get("original_reachable_pairs").as_usize()
    ));
    take(&format!(
        "Resolved reachable pairs: {}",
        reference.get("resolved_reachable_pairs").as_usize()
    ));
    take(&format!(
        "Sources with changed reachable sets: {}",
        reference.get("changed_sources").as_array().len()
    ));

    take("REFRESH SCHEDULES");
    take("Schedules are calculated on the resolved DAG.");
    let schedules = reference.get("schedules").as_array();
    for item in schedules {
        take(&format!("Source: {}", item.get("source").as_usize()));
        let batches = item.get("batches").as_array();
        if batches.is_empty() {
            take("  No dependent nodes.");
        }
        for (step_idx, batch_val) in batches.iter().enumerate() {
            let batch_items: Vec<String> = batch_val
                .as_array()
                .iter()
                .map(|v| v.as_usize().to_string())
                .collect();
            take(&format!(
                "  Step {}: [{}]",
                step_idx + 1,
                batch_items.join(", ")
            ));
        }
    }
    assert_eq!(lines.next(), None, "unexpected trailing lines in stdout");
}

#[test]
fn cli_graph1_simple_50_matches_reference_and_repeats_identically() {
    let root = repo_root();
    let input = root.join("graph1_simple_50.txt");
    let reference = root.join("verification/reference/graph1_simple_50.json");

    let out1 = run_cli_on_path(&input);
    let out2 = run_cli_on_path(&input);
    assert_eq!(out1, out2, "repeated CLI runs must be byte-identical");
    verify_stdout_against_reference(&out1, &reference);
}

#[test]
fn cli_graph2_complex_300_matches_reference_and_repeats_identically() {
    let root = repo_root();
    let input = root.join("graph2_complex_300.txt");
    let reference = root.join("verification/reference/graph2_complex_300.json");

    let out1 = run_cli_on_path(&input);
    let out2 = run_cli_on_path(&input);
    assert_eq!(out1, out2, "repeated CLI runs must be byte-identical");
    verify_stdout_against_reference(&out1, &reference);
}

#[test]
fn cli_edge_permutation_invariance_on_graph1() {
    let root = repo_root();
    let original_path = root.join("graph1_simple_50.txt");
    let original_text = fs::read_to_string(&original_path).expect("read graph1");
    let mut lines = original_text.lines();
    let header = lines.next().expect("header");
    let mut edge_lines: Vec<&str> = lines.filter(|l| !l.trim().is_empty()).collect();
    edge_lines.reverse();

    let permuted_path = std::env::temp_dir().join(format!(
        "graphloom_cli_permuted_graph1_{}.txt",
        std::process::id()
    ));
    let mut permuted_text = String::from(header);
    permuted_text.push('\n');
    for line in edge_lines {
        permuted_text.push_str(line);
        permuted_text.push('\n');
    }
    fs::write(&permuted_path, permuted_text).expect("write permuted file");

    let out_orig = run_cli_on_path(&original_path);
    let out_perm = run_cli_on_path(&permuted_path);
    let _ = fs::remove_file(&permuted_path);

    assert_eq!(
        out_orig, out_perm,
        "permuting input edge lines must produce byte-identical stdout"
    );
}

#[test]
fn cli_handles_zero_node_graph() {
    let path = std::env::temp_dir().join(format!(
        "graphloom_cli_zero_nodes_{}.txt",
        std::process::id()
    ));
    fs::write(&path, "0 0\n").expect("write zero graph");

    let out = run_cli_on_path(&path);
    let _ = fs::remove_file(&path);

    let expected = "\
DIRECTED GRAPH ANALYSIS
Nodes: 0
Edges: 0

CYCLE DETECTION
Simple cycles found: 0
Graph is acyclic.

CYCLE RESOLUTION
Policy: DFS back-edge removal
Removed edges: 0
Remaining edges: 0
Resolved graph is acyclic: yes
Original reachable pairs: 0
Resolved reachable pairs: 0
Sources with changed reachable sets: 0

REFRESH SCHEDULES
Schedules are calculated on the resolved DAG.
";
    assert_eq!(out, expected);
}

#[test]
fn cli_outputs_all_sources_including_isolates() {
    let path =
        std::env::temp_dir().join(format!("graphloom_cli_isolates_{}.txt", std::process::id()));
    fs::write(&path, "4 2\n0 1\n1 2\n").expect("write graph with isolate");

    let out = run_cli_on_path(&path);
    let _ = fs::remove_file(&path);

    let expected = "\
DIRECTED GRAPH ANALYSIS
Nodes: 4
Edges: 2

CYCLE DETECTION
Simple cycles found: 0
Graph is acyclic.

CYCLE RESOLUTION
Policy: DFS back-edge removal
Removed edges: 0
Remaining edges: 2
Resolved graph is acyclic: yes
Original reachable pairs: 3
Resolved reachable pairs: 3
Sources with changed reachable sets: 0

REFRESH SCHEDULES
Schedules are calculated on the resolved DAG.
Source: 0
  Step 1: [1]
  Step 2: [2]

Source: 1
  Step 1: [2]

Source: 2
  No dependent nodes.

Source: 3
  No dependent nodes.
";
    assert_eq!(out, expected);
}

#[test]
fn library_write_analysis_and_cli_error_contract() {
    let graph = Graph::from_edges(2, [Edge::new(0, 1), Edge::new(1, 0)]).expect("build graph");
    let mut buf = Vec::new();
    write_analysis(&mut buf, &graph).expect("write_analysis succeeds");
    let text = String::from_utf8(buf).expect("UTF-8");
    assert!(text.contains("Simple cycles found: 1\nCycle 1: 0 -> 1 -> 0\n"));
    assert!(text.contains("Removed edges: 1\n  1 -> 0\n"));
    assert!(text.contains("Remaining edges: 1\n"));
    assert!(text.contains("Original reachable pairs: 2\n"));
    assert!(text.contains("Resolved reachable pairs: 1\n"));
    assert!(text.contains("Sources with changed reachable sets: 1\n"));

    let missing_err = load_graph("nonexistent_graph_path_99999.txt").unwrap_err();
    let cli_err = CliError::from(missing_err);
    assert!(cli_err.source().is_some());
    assert!(!cli_err.to_string().is_empty());

    let io_err = CliError::from(io::Error::other("broken pipe"));
    assert!(io_err.source().is_some());
    assert!(io_err.to_string().contains("broken pipe"));
}
