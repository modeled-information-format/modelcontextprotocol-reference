//! The program of the template itself, with sample values.

use std::process::ExitCode;

use mcpref_server::App;

/// The namespace: a domain that you control, in reverse.
const NAMESPACE: &str = "com.example";

/// The name of the project.
const NAME: &str = "mcpref";

/// What the server does, in at most 100 characters.
const DESCRIPTION: &str = "A server made from the MCP reference template";

fn main() -> ExitCode {
    let app = App::new(NAMESPACE, NAME, DESCRIPTION, env!("CARGO_PKG_VERSION"));
    #[cfg(feature = "tools")]
    let app = app.tools(mcpref_custom::register);
    #[cfg(feature = "events")]
    let app = app.events(mcpref_custom_events::register);
    app.main()
}
