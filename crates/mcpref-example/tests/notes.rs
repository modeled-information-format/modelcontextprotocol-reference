//! The sample tools.

#[cfg(test)]
mod notes {
    #[tokio::test]
    async fn every_tool_is_safe() {
        let mut registry = mcpref_tools::Registry::new();
        mcpref_example::register(&mut registry);
        let report = mcpref_testkit::check(&registry).await;
        assert_eq!(report.faults, Vec::<String>::new());
        assert_eq!(report.tested, 2);
    }
}
