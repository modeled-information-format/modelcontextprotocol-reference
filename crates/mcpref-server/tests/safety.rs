//! Runs the safety tests on every tool that is built in.

#[cfg(test)]
mod safety {
    #[tokio::test]
    async fn every_tool_is_safe() {
        let registry = mcpref_server::registry();
        let report = mcpref_testkit::check(&registry).await;
        assert_eq!(report.faults, Vec::<String>::new());
        assert_eq!(report.tested, registry.len());
    }
}
