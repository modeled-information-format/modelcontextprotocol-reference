//! This project's own events: one file for each, and one line in the list below.
//!
//! `just new event <name>` adds both.

/// A moment. Whoever publishes to a feed says when it happened.
pub use mcpref_events::Timestamp;

mcpref_events::events! {
    // One line for each file, such as `incident_opened,`.
}

#[cfg(test)]
mod tests {
    #[test]
    fn registers_events() {
        let mut registry = mcpref_events::Registry::new();
        super::register(&mut registry);
    }
}
