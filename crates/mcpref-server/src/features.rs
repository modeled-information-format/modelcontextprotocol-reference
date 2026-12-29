//! The list of what is built in.

use mcpref_tools::Registry;

/// Every tool that is built in, on or off.
pub fn registry() -> Registry {
    let mut registry = Registry::new();
    mcpref_example::register(&mut registry);
    mcpref_custom::register(&mut registry);
    registry
}
