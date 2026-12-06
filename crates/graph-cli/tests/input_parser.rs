use std::error::Error;
use std::io::{self, BufRead, Cursor, Read};
use std::path::PathBuf;

use graph_cli::{LoadError, ParseError, load_graph, parse_graph};
use graph_core::Edge;

fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join(name)
}

#[test]
fn loads_graph1_simple_50_fixture() {
    let graph = load_graph(fixture_path("graph1_simple_50.txt")).expect("graph1 should load");
    assert_eq!(graph.node_count(), 50);
    assert_eq!(graph.edge_count(), 65);
}

#[test]
fn loads_graph2_complex_300_fixture() {
    let graph = load_graph(fixture_path("graph2_complex_300.txt")).expect("graph2 should load");
    assert_eq!(graph.node_count(), 300);
    assert_eq!(graph.edge_count(), 492);
}

#[test]
fn parses_whitespace_crlf_and_trailing_blank_lines() {
    let input = "  4 \t 3  \r\n\t0   1\r\n 2\t3 \r\n3 3\n   \r\n\t\n";
    let graph = parse_graph(Cursor::new(input)).expect("valid CRLF input should parse");
    assert_eq!(graph.node_count(), 4);
    assert_eq!(graph.edge_count(), 3);
    assert_eq!(graph.neighbors(0), Some(&[1][..]));
    assert_eq!(graph.neighbors(1), Some(&[][..]));
    assert_eq!(graph.neighbors(2), Some(&[3][..]));
    assert_eq!(graph.neighbors(3), Some(&[3][..]));
}

#[test]
fn parses_without_final_newline() {
    let input = "2 2\n0 1\n1 0";
    let graph =
        parse_graph(Cursor::new(input)).expect("input without trailing newline should parse");
    assert_eq!(graph.node_count(), 2);
    assert_eq!(graph.edge_count(), 2);
    assert!(graph.has_edge(0, 1).expect("valid endpoints"));
    assert!(graph.has_edge(1, 0).expect("valid endpoints"));
}

#[test]
fn parses_isolated_node_graph() {
    let input = "5 0\n";
    let graph = parse_graph(Cursor::new(input)).expect("isolated graph should parse");
    assert_eq!(graph.node_count(), 5);
    assert_eq!(graph.edge_count(), 0);
    for node in 0..5 {
        assert_eq!(graph.neighbors(node), Some(&[][..]));
    }
}

#[test]
fn parses_zero_node_graph() {
    let input = "0 0\r\n  \r\n";
    let graph = parse_graph(Cursor::new(input)).expect("zero-node graph should parse");
    assert_eq!(graph.node_count(), 0);
    assert_eq!(graph.edge_count(), 0);
    assert_eq!(graph.neighbors(0), None);
}

#[test]
fn rejects_empty_input() {
    let err = parse_graph(Cursor::new("")).expect_err("empty input must fail");
    assert!(matches!(err, ParseError::EmptyInput), "got: {err:?}");
    assert!(err.to_string().contains("empty input"));
}

#[test]
fn rejects_blank_header_and_interior_blank_lines() {
    let blank_header = parse_graph(Cursor::new("   \n1 0\n")).expect_err("blank header must fail");
    assert!(
        matches!(blank_header, ParseError::BlankLine { line: 1 }),
        "got: {blank_header:?}"
    );

    let interior_blank =
        parse_graph(Cursor::new("2 2\n0 1\n\n1 0\n")).expect_err("interior blank line must fail");
    assert!(
        matches!(interior_blank, ParseError::BlankLine { line: 3 }),
        "got: {interior_blank:?}"
    );
}

#[test]
fn rejects_negative_plus_and_non_integer_tokens() {
    let neg = parse_graph(Cursor::new("-1 0\n")).expect_err("negative node count must fail");
    assert!(
        matches!(neg, ParseError::InvalidInteger { line: 1, ref token } if token == "-1"),
        "got: {neg:?}"
    );

    let plus = parse_graph(Cursor::new("2 1\n+0 1\n")).expect_err("plus sign must fail");
    assert!(
        matches!(plus, ParseError::InvalidInteger { line: 2, ref token } if token == "+0"),
        "got: {plus:?}"
    );

    let alpha = parse_graph(Cursor::new("2 1\n0 foo\n")).expect_err("non-integer must fail");
    assert!(
        matches!(alpha, ParseError::InvalidInteger { line: 2, ref token } if token == "foo"),
        "got: {alpha:?}"
    );
}

#[test]
fn rejects_usize_overflow() {
    let huge = "99999999999999999999999999999999999999999999";
    let input = format!("{huge} 0\n");
    let err = parse_graph(Cursor::new(input)).expect_err("overflow must fail");
    assert!(
        matches!(err, ParseError::IntegerOverflow { line: 1, ref token } if token == huge),
        "got: {err:?}"
    );
}

#[test]
fn rejects_wrong_token_counts() {
    let one_tok = parse_graph(Cursor::new("5\n")).expect_err("single token header must fail");
    assert!(
        matches!(
            one_tok,
            ParseError::InvalidTokenCount {
                line: 1,
                expected: 2,
                actual: 1
            }
        ),
        "got: {one_tok:?}"
    );

    let three_tok =
        parse_graph(Cursor::new("2 1\n0 1 2\n")).expect_err("three token edge must fail");
    assert!(
        matches!(
            three_tok,
            ParseError::InvalidTokenCount {
                line: 2,
                expected: 2,
                actual: 3
            }
        ),
        "got: {three_tok:?}"
    );
}

#[test]
fn rejects_duplicate_edges_with_physical_line() {
    let input = "3 3\n0 1\n1 2\n0 1\n";
    let err = parse_graph(Cursor::new(input)).expect_err("duplicate edge must fail");
    assert!(
        matches!(
            err,
            ParseError::DuplicateEdge {
                line: 4,
                edge: Edge { from: 0, to: 1 }
            }
        ),
        "got: {err:?}"
    );
}

#[test]
fn rejects_fewer_edges_than_header() {
    let input = "3 3\n0 1\n1 2\n";
    let err = parse_graph(Cursor::new(input)).expect_err("fewer edges than M must fail");
    assert!(
        matches!(
            err,
            ParseError::UnexpectedEof {
                line: 4,
                expected_edges: 3,
                actual_edges: 2
            }
        ),
        "got: {err:?}"
    );
}

#[test]
fn rejects_extra_edges_after_header_count() {
    let input = "3 1\n0 1\n1 2\n";
    let err = parse_graph(Cursor::new(input)).expect_err("extra edge must fail");
    assert!(
        matches!(
            err,
            ParseError::ExtraRecords {
                line: 3,
                expected_edges: 1,
                actual_edges: 2
            }
        ),
        "got: {err:?}"
    );

    let after_blank = "3 1\n0 1\n\n1 2\n";
    let err2 =
        parse_graph(Cursor::new(after_blank)).expect_err("extra edge after blank line must fail");
    assert!(
        matches!(
            err2,
            ParseError::ExtraRecords {
                line: 4,
                expected_edges: 1,
                actual_edges: 2
            }
        ),
        "got: {err2:?}"
    );
}

#[test]
fn rejects_invalid_endpoints() {
    let bad_from = parse_graph(Cursor::new("3 1\n3 0\n")).expect_err("from >= N must fail");
    assert!(
        matches!(
            bad_from,
            ParseError::InvalidEndpoint {
                line: 2,
                node: 3,
                node_count: 3
            }
        ),
        "got: {bad_from:?}"
    );

    let bad_to = parse_graph(Cursor::new("3 1\n0 5\n")).expect_err("to >= N must fail");
    assert!(
        matches!(
            bad_to,
            ParseError::InvalidEndpoint {
                line: 2,
                node: 5,
                node_count: 3
            }
        ),
        "got: {bad_to:?}"
    );

    let zero_nodes =
        parse_graph(Cursor::new("0 1\n0 0\n")).expect_err("edge in 0-node graph must fail");
    assert!(
        matches!(
            zero_nodes,
            ParseError::InvalidEndpoint {
                line: 2,
                node: 0,
                node_count: 0
            }
        ),
        "got: {zero_nodes:?}"
    );
}

#[test]
fn load_graph_missing_file_retains_io_source() {
    let missing = fixture_path("does_not_exist_graph_fixture.txt");
    let err = load_graph(&missing).expect_err("missing file must fail");
    match &err {
        LoadError::Io { path, source } => {
            assert_eq!(path, &missing);
            assert_eq!(source.kind(), io::ErrorKind::NotFound);
        }
        other => panic!("expected LoadError::Io, got {other:?}"),
    }
    let src = err
        .source()
        .expect("LoadError::Io must expose io::Error source");
    assert!(src.downcast_ref::<io::Error>().is_some());
}

struct FailingReader;

impl Read for FailingReader {
    fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::new(
            io::ErrorKind::BrokenPipe,
            "simulated read failure",
        ))
    }
}

impl BufRead for FailingReader {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        Err(io::Error::new(
            io::ErrorKind::BrokenPipe,
            "simulated read failure",
        ))
    }

    fn consume(&mut self, _amt: usize) {}
}

#[test]
fn parse_graph_retains_io_error_source() {
    let err = parse_graph(FailingReader).expect_err("failing reader must fail");
    assert!(
        matches!(err, ParseError::Io { line: 1, .. }),
        "got: {err:?}"
    );
    let src = err
        .source()
        .expect("ParseError::Io must expose io::Error source");
    let io_err = src
        .downcast_ref::<io::Error>()
        .expect("source must downcast to io::Error");
    assert_eq!(io_err.kind(), io::ErrorKind::BrokenPipe);
}
