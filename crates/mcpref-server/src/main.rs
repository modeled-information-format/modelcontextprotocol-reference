//! Reads the command line, runs the server, and reports why it stopped.

use std::io::{IsTerminal, Write};
use std::process::ExitCode;

use clap::Parser;
use mcpref_server::{Cli, Problem, run};

fn main() -> ExitCode {
    let Err(error) = run(&Cli::parse().transport) else {
        return ExitCode::SUCCESS;
    };
    let problem = Problem::from(&error);
    let mut out = std::io::stderr().lock();
    let text = if out.is_terminal() {
        problem.to_string()
    } else {
        serde_json::to_string(&problem).unwrap_or_else(|_| problem.to_string())
    };
    // There is nowhere left to report a failure to write this.
    let _ = writeln!(out, "{text}");
    ExitCode::from(problem.exit_code)
}
