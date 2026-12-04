use std::env;
use std::io::{self, BufWriter};
use std::process::ExitCode;

use graph_cli::{load_graph, write_analysis};

fn main() -> ExitCode {
    let mut args = env::args_os();
    let _program = args.next();
    let Some(path) = args.next() else {
        eprintln!("Usage: graph-cli <graph_file>");
        return ExitCode::FAILURE;
    };
    if args.next().is_some() {
        eprintln!("Usage: graph-cli <graph_file>");
        return ExitCode::FAILURE;
    }

    let graph = match load_graph(&path) {
        Ok(graph) => graph,
        Err(err) => {
            eprintln!("Error: {err}");
            return ExitCode::FAILURE;
        }
    };

    let stdout = io::stdout();
    let mut writer = BufWriter::new(stdout.lock());
    if let Err(err) = write_analysis(&mut writer, &graph) {
        eprintln!("Error: {err}");
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}
