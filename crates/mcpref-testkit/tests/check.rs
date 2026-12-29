//! The safety tests find a tool that breaks a rule.

#[cfg(test)]
mod check {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use mcpref_core::CallContext;
    use mcpref_testkit::check;
    use mcpref_tools::{ReadTool, Registry, Text, ToolError, WriteTool};
    use schemars::JsonSchema;
    use serde::{Deserialize, Serialize};

    #[derive(Serialize, Deserialize, JsonSchema)]
    struct Good {
        /// What to answer.
        answer: String,
    }

    /// Breaks two rules: it has an argument with no description, and takes any other argument.
    #[derive(Serialize, Deserialize, JsonSchema)]
    struct Bad {
        answer: String,
        #[serde(flatten)]
        rest: std::collections::BTreeMap<String, String>,
    }

    struct Reads(&'static str);
    struct ReadsBadly;
    struct Fails;

    impl ReadTool for Reads {
        const NAME: &'static str = "test_reads";
        const DESCRIPTION: &'static str = "Reads.";
        type Input = Good;
        type Output = Text;

        fn sample() -> Good {
            Good {
                answer: "yes".to_owned(),
            }
        }

        async fn run(&self, _: Good, _: CallContext) -> Result<Text, ToolError> {
            Ok(Text(self.0.to_owned()))
        }
    }

    impl ReadTool for ReadsBadly {
        const NAME: &'static str = "test_reads_badly";
        const DESCRIPTION: &'static str = "Reads.";
        type Input = Bad;
        type Output = Text;

        fn sample() -> Bad {
            Bad {
                answer: "yes".to_owned(),
                rest: std::collections::BTreeMap::new(),
            }
        }

        async fn run(&self, input: Bad, _: CallContext) -> Result<Text, ToolError> {
            Ok(Text(input.answer))
        }
    }

    impl ReadTool for Fails {
        const NAME: &'static str = "test_fails";
        const DESCRIPTION: &'static str = "Fails.";
        type Input = Good;
        type Output = Text;

        fn sample() -> Good {
            Good {
                answer: "yes".to_owned(),
            }
        }

        async fn run(&self, _: Good, _: CallContext) -> Result<Text, ToolError> {
            Err(ToolError::new("it never works"))
        }
    }

    /// Counts the changes that the real tool makes.
    struct Writes(Arc<AtomicUsize>);

    impl WriteTool for Writes {
        const NAME: &'static str = "test_writes";
        const DESCRIPTION: &'static str = "Writes.";
        type Input = Good;
        type Output = Text;

        fn target(_: &Good) -> String {
            "a counter".to_owned()
        }

        fn stand_in() -> (Self, Good) {
            (
                Self(Arc::default()),
                Good {
                    answer: "yes".to_owned(),
                },
            )
        }

        async fn run(&self, _: Good, _: CallContext) -> Result<Text, ToolError> {
            self.0.fetch_add(1, Ordering::SeqCst);
            Ok(Text("done".to_owned()))
        }
    }

    #[tokio::test]
    async fn good_tools_pass_and_no_real_change_is_made() {
        let changes = Arc::new(AtomicUsize::new(0));
        let mut registry = Registry::new();
        registry
            .read(Reads("fine"))
            .write(Writes(Arc::clone(&changes)));
        let report = check(&registry).await;
        assert_eq!(report.faults, Vec::<String>::new());
        assert_eq!(report.tested, 2);
        assert_eq!(changes.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn a_tool_that_breaks_a_rule_is_named_with_what_is_wrong() {
        let mut registry = Registry::new();
        registry.read(ReadsBadly).read(Reads("")).read(Fails);
        let report = check(&registry).await;
        assert_eq!(report.tested, 3);
        assert_eq!(
            report.faults,
            [
                "test_reads_badly: its argument 'answer' has no description",
                "test_reads_badly: an unknown argument is not refused by name",
                "test_reads: its sample arguments give an empty result",
                "test_reads: a result over the size limit is not refused",
                "test_fails: its sample arguments fail: it never works",
            ]
        );
    }

    #[tokio::test]
    async fn tools_that_cannot_be_offered_are_a_fault() {
        let mut registry = Registry::new();
        registry.read(Reads("one")).read(Reads("two"));
        let report = check(&registry).await;
        assert_eq!(report.tested, 0);
        assert_eq!(
            report.faults,
            ["two tools are named 'test_reads'; rename one"]
        );
    }
}
