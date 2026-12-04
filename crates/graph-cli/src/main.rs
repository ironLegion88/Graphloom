use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    let arg_count = env::args_os().skip(1).count();
    if arg_count != 1 {
        eprintln!("Usage: graph-cli <graph_file>");
    }
    eprintln!("graph-cli: evaluator not yet implemented (bootstrap scaffold only)");
    ExitCode::FAILURE
}
