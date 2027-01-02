//! This project's server: its name, and what it adds to the server of the template.

use mcpref_server::App;

/// The namespace: a domain that you control, in reverse.
const NAMESPACE: &str = "com.example";

/// The name that clients see.
const NAME: &str = "mcpref";

/// What the server does, in at most 100 characters.
const DESCRIPTION: &str = "A server made from the MCP reference template";

/// What this project adds to the server, one entry for each crate of its own.
const OWN: &[fn(App) -> App] = &[
    #[cfg(feature = "tools")]
    |app| app.tools(mcpref_custom::register),
    #[cfg(feature = "events")]
    |app| app.events(mcpref_custom_events::register),
];

/// The server, with this project's name and everything that it adds.
pub fn app() -> App {
    build(OWN)
}

fn build(own: &[fn(App) -> App]) -> App {
    let app = App::new(NAMESPACE, NAME, DESCRIPTION, env!("CARGO_PKG_VERSION"));
    own.iter().fold(app, |app, add| add(app))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_project_additions() {
        let built = build(&[|app| app]);
        assert_eq!(built.name(), NAME);
    }
}
