//! Runs the safety tests on every tool in this crate.

#[cfg(test)]
mod safety {
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn every_tool_is_safe() {
        let mut registry = mcpref_tools::Registry::new();
        mcpref_custom::register(&mut registry);
        let report = mcpref_testkit::check(&registry).await;
        assert_eq!(report.faults, Vec::<String>::new());
        assert_eq!(report.tested, registry.len());
    }
}
