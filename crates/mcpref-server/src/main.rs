//! Reads the command line, runs the server, and reports why it stopped.

use std::io::{IsTerminal, Write};
use std::process::ExitCode;
use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

use mcpref_server::{Problem, StartError, command, run};

/// How long the program waits for somebody to read why it stopped.
const LAST_WORDS: Duration = Duration::from_secs(1);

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
    let text = if std::io::stderr().is_terminal() {
        problem.to_string()
    } else {
        serde_json::to_string(&problem).unwrap_or_else(|_| problem.to_string())
    };
    let (done, wait) = channel();
    thread::spawn(move || {
        // There is nowhere left to report a failure to write this.
        let _ = writeln!(std::io::stderr(), "{text}");
        let _ = done.send(());
    });
    // If nobody reads it, the program still has to end.
    let _ = wait.recv_timeout(LAST_WORDS);
    ExitCode::from(problem.exit_code)
}
