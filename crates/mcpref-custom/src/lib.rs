//! This project's own tools: one file for each, and one line in the list below.
//!
//! `just new tool <name>` adds both.

mcpref_tools::tools! {
    // One line for each file, such as `get_forecast,`.
}

#[cfg(test)]
mod tests {
    #[test]
    fn registers_tools() {
        let mut registry = mcpref_tools::Registry::new();
        super::register(&mut registry);
    }
}
