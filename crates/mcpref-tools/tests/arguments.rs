//! Which arguments are accepted, for input types of many shapes.

#[cfg(test)]
mod arguments {
    use std::collections::BTreeMap;
    use std::marker::PhantomData;

    use mcpref_core::{CallContext, Caller, ToolProvider};
    use mcpref_tools::{Input, Limits, ReadTool, Registry, Text, ToolError};
    use rmcp::model::{CallToolRequestParams, CallToolResponse};
    use schemars::JsonSchema;
    use serde::{Deserialize, Serialize};
    use serde_json::{Value, json};

    /// A tool with one field of the given type.
    struct Takes<T>(PhantomData<fn() -> T>);

    #[derive(Serialize, Deserialize, JsonSchema)]
    struct Field<T> {
        #[serde(skip_serializing_if = "Option::is_none")]
        field: Option<T>,
    }

    impl<T> ReadTool for Takes<T>
    where
        Field<T>: Input,
    {
        const NAME: &'static str = "test_takes";
        const DESCRIPTION: &'static str = "Takes a field.";
        type Input = Field<T>;
        type Output = Text;

        fn sample() -> Field<T> {
            Field { field: None }
        }

        async fn run(&self, _: Field<T>, _: CallContext) -> Result<Text, ToolError> {
            Ok(Text(String::new()))
        }
    }

    /// The error for this value of the field, or nothing if it is accepted.
    async fn error<T>(value: Value) -> Option<String>
    where
        Field<T>: Input,
    {
        let mut registry = Registry::new();
        registry.read(Takes::<T>(PhantomData));
        let tools = registry.offer(Limits::default(), None).unwrap();
        let mut request = CallToolRequestParams::new("test_takes");
        request.arguments = json!({ "field": value }).as_object().cloned();
        let context = CallContext::detached(1, Caller::claimed("tester"));
        let CallToolResponse::Complete(result) = tools.call(request, context).await.unwrap() else {
            unreachable!()
        };
        let text = result.content[0].as_text().unwrap().text.clone();
        (result.is_error == Some(true)).then_some(text)
    }

    async fn accepts<T>(value: Value)
    where
        Field<T>: Input,
    {
        assert_eq!(error::<T>(value.clone()).await, None, "{value}");
    }

    async fn refuses<T>(value: Value, name: &str)
    where
        Field<T>: Input,
    {
        let error = error::<T>(value.clone()).await.unwrap_or_default();
        let start = format!("unknown argument 'field.{name}';");
        assert!(error.starts_with(&start), "{value}: {error}");
    }

    #[derive(Serialize, Deserialize, JsonSchema)]
    struct Size {
        width: u8,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        notes: Vec<String>,
    }

    #[derive(Serialize, Deserialize, JsonSchema)]
    #[serde(tag = "kind")]
    enum Tagged {
        Round { size: u8 },
        Sized(Size),
        Raw(Value),
    }

    #[derive(Serialize, Deserialize, JsonSchema)]
    enum Named {
        Plain,
        Round { size: u8 },
        Sized(Size),
    }

    #[derive(Serialize, Deserialize, JsonSchema)]
    #[serde(untagged)]
    enum Untagged {
        Sized { name: Size },
        Any(BTreeMap<String, Value>),
    }

    #[derive(Serialize, Deserialize, JsonSchema)]
    #[serde(untagged)]
    enum Loose {
        Known(Size),
        Other(Value),
    }

    #[derive(Serialize, Deserialize, JsonSchema)]
    struct Flat {
        #[serde(flatten)]
        size: Size,
        #[serde(default)]
        list: Vec<Tagged>,
    }

    #[derive(Serialize, Deserialize, JsonSchema)]
    struct Open {
        #[serde(flatten)]
        named: Tagged,
        #[serde(flatten)]
        extra: BTreeMap<String, Value>,
    }

    #[derive(Serialize, Deserialize, JsonSchema)]
    #[serde(tag = "kind")]
    enum Tree {
        And { items: Vec<Self> },
        Or { items: Vec<Self> },
        Group(Box<Field<Self>>),
        Leaf { text: String },
    }

    #[derive(Serialize, Deserialize, JsonSchema)]
    struct Free {
        #[schemars(extend("type" = "object"))]
        options: Value,
    }

    #[tokio::test]
    async fn a_name_that_the_type_drops_is_refused_at_any_depth() {
        refuses::<Size>(json!({"width": 1, "x": 1}), "x").await;
        refuses::<Tagged>(json!({"kind": "Round", "size": 1, "x": 1}), "x").await;
        refuses::<Tagged>(json!({"kind": "Sized", "width": 1, "x": null}), "x").await;
        refuses::<Named>(json!({"Round": {"size": 1, "x": 1}}), "Round.x").await;
        refuses::<Named>(json!({"Sized": {"width": 1, "x": 1}}), "Sized.x").await;
        refuses::<Untagged>(json!({"name": {"width": 1, "x": 1}}), "name.x").await;
        refuses::<Flat>(json!({"width": 1, "x": 1}), "x").await;
        let list = json!({"width": 1, "list": [{"kind": "Round", "size": 1, "x": 1}]});
        refuses::<Flat>(list, "list.0.x").await;
        refuses::<BTreeMap<String, Tagged>>(
            json!({"a": {"kind": "Round", "size": 1, "x": 1}}),
            "a.x",
        )
        .await;
        refuses::<Tree>(
            json!({"kind": "And", "items": [{"kind": "Leaf", "text": "a", "x": 1}]}),
            "items.0.x",
        )
        .await;
    }

    #[tokio::test]
    async fn what_the_type_accepts_is_accepted() {
        accepts::<Size>(json!({"width": 1, "notes": []})).await;
        accepts::<Size>(Value::Null).await;
        accepts::<Tagged>(json!({"kind": "Sized", "width": 1, "notes": []})).await;
        accepts::<Tagged>(json!({"kind": "Raw", "x": {"y": [1]}})).await;
        accepts::<Named>(json!("Plain")).await;
        accepts::<Untagged>(json!({"name": {"other": 1}, "x": {"y": 1}})).await;
        accepts::<Loose>(json!({"other": {"y": 1}})).await;
        accepts::<Open>(json!({"kind": "Round", "size": 1, "note": "x"})).await;
        accepts::<Free>(json!({"options": {"a": {"b": 1}}})).await;
        accepts::<Tree>(json!({"kind": "Group", "field": {"kind": "Leaf", "text": "a"}})).await;
    }

    #[tokio::test]
    async fn a_deep_argument_is_checked_quickly() {
        let mut tree = json!({"kind": "Leaf", "text": "a"});
        for _ in 0..55 {
            tree = json!({"items": [tree]});
        }
        let work = tokio::task::spawn_blocking(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .build()
                .unwrap();
            runtime.block_on(error::<Tree>(tree))
        });
        let error = tokio::time::timeout(std::time::Duration::from_secs(20), work);
        assert!(error.await.unwrap().unwrap().unwrap().contains("kind"));
    }
}
