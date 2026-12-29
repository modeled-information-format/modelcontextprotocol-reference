//! Pages and tasks together. Their own crates cannot test this, because a project may have only one of them.

#[cfg(test)]
mod pages {
    use std::time::Duration;

    use mcpref_apps::{Page, Pages, Shown};
    use mcpref_core::{CallContext, ResourceProvider};
    use mcpref_tasks::{MaybeTask, Task};
    use mcpref_tools::{Output, ReadTool, Registry, Text, ToolError};
    use schemars::JsonSchema;
    use serde::{Deserialize, Serialize};

    struct Map;

    impl Page for Map {
        const URI: &'static str = "ui://test/map";
        const NAME: &'static str = "map";
        const DESCRIPTION: &'static str = "Shows a map.";
        const HTML: &'static str = "<!doctype html><title>Map</title>";
    }

    #[derive(Serialize, Deserialize, JsonSchema)]
    struct Nothing {}

    fn sunny() -> Text {
        Text("sunny".to_owned())
    }

    fn later<O: Output>(result: fn() -> O) -> Task<O> {
        Task::new(Duration::from_secs(9), move |_| async move { Ok(result()) })
    }

    macro_rules! tool {
        ($tool:ident, $name:expr, $output:ty, $result:expr) => {
            struct $tool;

            impl ReadTool for $tool {
                const NAME: &'static str = $name;
                const DESCRIPTION: &'static str = "Works.";
                type Input = Nothing;
                type Output = $output;

                fn sample() -> Nothing {
                    Nothing {}
                }

                async fn run(&self, _: Nothing, _: CallContext) -> Result<$output, ToolError> {
                    Ok($result)
                }
            }
        };
    }

    type Inside = Task<Shown<Map, Text>>;
    type Outside = Shown<Map, Task<Text>>;
    type Maybe = MaybeTask<Shown<Map, Text>>;
    tool!(In, "test_in", Inside, later(|| Shown::new(sunny())));
    tool!(Out, "test_out", Outside, Shown::new(later(sunny)));
    tool!(
        Either,
        "test_either",
        Maybe,
        MaybeTask::Now(Shown::new(sunny()))
    );

    #[tokio::test]
    async fn a_task_can_have_a_page() {
        let mut registry = Registry::new();
        registry.read(In).read(Out).read(Either);
        const { assert!(<Outside as Output>::IS_TASK) };
        for (tool, _, _) in registry.samples() {
            let link = &tool.meta.as_ref().unwrap()["ui"]["resourceUri"];
            assert_eq!(link, Map::URI, "{}", tool.name);
        }
        assert_eq!(Pages::new(&registry).unwrap().resources().len(), 1);
        let report = mcpref_testkit::check(&registry).await;
        assert_eq!((report.tested, report.faults), (3, Vec::new()));
    }
}
