//! Reads the command line, runs the server, and reports why it stopped.

use std::io::{IsTerminal, Write};
use std::process::ExitCode;

use mcpref_server::{Problem, StartError, command, run};

fn main() -> ExitCode {
    let result = match command().try_get_matches() {
        Ok(matches) => run(&matches),
        Err(error) if error.use_stderr() => Err(StartError::usage(&error)),
        // The help or the version, which are not errors.
        Err(answer) => answer.exit(),
    };
    let Err(error) = result else {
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
