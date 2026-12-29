//! Which arguments are accepted, for input types of many shapes.

#[cfg(test)]
mod arguments {
    use std::collections::{BTreeMap, BTreeSet};
    use std::marker::PhantomData;
    use std::net::Ipv6Addr;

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
        let found = error.starts_with("invalid arguments: unknown field") && error.contains(name);
        assert!(found, "{value}: {error}");
    }

    /// Why the server does not start with a field of this type.
    fn refusal<T>() -> String
    where
        Field<T>: Input,
    {
        let mut registry = Registry::new();
        registry.read(Takes::<T>(PhantomData));
        let refused = registry.offer(Limits::default(), None).err();
        refused.map(|error| error.to_string()).unwrap_or_default()
    }

    #[derive(Serialize, Deserialize, JsonSchema)]
    #[serde(deny_unknown_fields)]
    struct Size {
        width: u8,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        notes: Vec<String>,
    }

    #[derive(Serialize, Deserialize, JsonSchema)]
    #[serde(tag = "kind", deny_unknown_fields)]
    enum Tagged {
        Round { size: u8 },
        Sized(Size),
        Raw { data: Value },
        All {},
    }

    #[derive(Serialize, Deserialize, JsonSchema)]
    #[serde(deny_unknown_fields)]
    enum Named {
        Plain,
        Round { size: u8 },
        Sized(Size),
    }

    #[derive(Serialize, Deserialize, JsonSchema)]
    #[serde(untagged, deny_unknown_fields)]
    enum Untagged {
        Known(Size),
        Any(BTreeMap<Ipv6Addr, u8>),
        Text(String),
    }

    #[derive(Serialize, Deserialize, JsonSchema)]
    #[serde(deny_unknown_fields)]
    struct Flat {
        #[serde(flatten)]
        size: Size,
        #[serde(default)]
        list: Vec<Tagged>,
    }

    #[derive(Serialize, Deserialize, JsonSchema)]
    struct Extra {
        size: u8,
        #[serde(flatten)]
        extra: BTreeMap<String, Value>,
    }

    #[derive(Serialize, Deserialize, JsonSchema)]
    #[serde(tag = "kind", deny_unknown_fields)]
    enum Tree {
        And { items: Vec<Self> },
        Or { items: Vec<Self> },
        Leaf { text: String },
    }

    #[tokio::test]
    async fn a_name_that_the_type_does_not_have_is_refused_at_any_depth() {
        refuses::<Size>(json!({"width": 1, "x": 1}), "`x`").await;
        refuses::<Tagged>(json!({"kind": "Round", "size": 1, "x": 1}), "`x`").await;
        refuses::<Tagged>(json!({"kind": "Round", "sise": 1}), "`sise`").await;
        refuses::<Tagged>(json!({"kind": "Sized", "width": 1, "x": null}), "`x`").await;
        refuses::<Tagged>(json!({"kind": "All", "x": 1}), "`x`").await;
        refuses::<Named>(json!({"Round": {"size": 1, "x": 1}}), "`x`").await;
        refuses::<Named>(json!({"Sized": {"width": 1, "x": 1}}), "`x`").await;
        refuses::<Flat>(json!({"width": 1, "x": 1}), "`x`").await;
        let list = json!({"width": 1, "list": [{"kind": "Round", "size": 1, "x": 1}]});
        refuses::<Flat>(list, "`x`").await;
        let map = json!({"a": {"kind": "Round", "size": 1, "x": 1}});
        refuses::<BTreeMap<String, Tagged>>(map, "`x`").await;
    }

    #[tokio::test]
    async fn a_name_of_another_form_is_refused() {
        refuses::<Tagged>(json!({"kind": "Round", "size": 1, "width": 1}), "`width`").await;
        refuses::<Tagged>(json!({"kind": "Sized", "width": 1, "size": 1}), "`size`").await;
    }

    #[tokio::test]
    async fn what_the_type_accepts_is_accepted() {
        accepts::<Size>(json!({"width": 1, "notes": []})).await;
        accepts::<Size>(Value::Null).await;
        accepts::<Tagged>(json!({"kind": "Sized", "width": 1, "notes": []})).await;
        accepts::<Tagged>(json!({"kind": "Raw", "data": {"y": [1]}})).await;
        accepts::<Named>(json!("Plain")).await;
        accepts::<Untagged>(json!({"0:0:0:0:0:0:0:1": 1})).await;
        accepts::<Untagged>(json!("text")).await;
        accepts::<Extra>(json!({"size": 1, "note": {"y": 1}})).await;
        accepts::<Value>(json!({"a": {"b": 1}})).await;
        accepts::<BTreeSet<BTreeMap<String, u8>>>(json!([{"b": 1}, {"a": 1}])).await;
        let sizes = vec![json!({"width": 1, "notes": []}); 20_000];
        accepts::<Vec<Size>>(json!(sizes)).await;
        let leaf = json!({"kind": "Leaf", "text": "a"});
        let tree = (0..55).fold(leaf, |tree, _| json!({"kind": "And", "items": [tree]}));
        accepts::<Tree>(tree).await;
    }

    #[derive(Serialize, Deserialize, JsonSchema)]
    struct Forgot {
        width: u8,
    }

    #[derive(Serialize, Deserialize, JsonSchema)]
    #[serde(tag = "kind")]
    enum ForgotTag {
        Round { size: u8 },
    }

    #[derive(Serialize, Deserialize, JsonSchema)]
    #[serde(deny_unknown_fields)]
    struct FlatEnum {
        #[serde(flatten)]
        tagged: Tagged,
    }

    #[derive(Serialize, Deserialize, JsonSchema)]
    #[serde(tag = "kind", deny_unknown_fields)]
    enum AnyData {
        Raw(Value),
    }

    #[test]
    fn a_type_that_would_ignore_a_name_is_refused_at_the_start() {
        for (name, refusal) in [
            ("Forgot", refusal::<Forgot>()),
            ("Forgot", refusal::<Vec<Option<Forgot>>>()),
            ("Forgot", refusal::<BTreeMap<String, Forgot>>()),
            ("ForgotTag", refusal::<ForgotTag>()),
            ("FlatEnum", refusal::<FlatEnum>()),
            ("AnyData", refusal::<AnyData>()),
        ] {
            let found = refusal.contains(&format!("the type '{name}' would ignore"));
            assert!(
                found && refusal.contains("deny_unknown_fields"),
                "{name}: {refusal}"
            );
        }
        assert_eq!(refusal::<Tagged>(), "");
    }

    /// An input that holds itself, where only the top would be checked.
    #[derive(Serialize, Deserialize, JsonSchema)]
    struct Loop {
        next: Option<Box<Self>>,
    }

    struct TakesLoop;

    impl ReadTool for TakesLoop {
        const NAME: &'static str = "test_loop";
        const DESCRIPTION: &'static str = "Takes itself.";
        type Input = Loop;
        type Output = Text;

        fn sample() -> Loop {
            Loop { next: None }
        }

        async fn run(&self, _: Loop, _: CallContext) -> Result<Text, ToolError> {
            Ok(Text(String::new()))
        }
    }

    #[test]
    fn an_input_that_holds_itself_needs_the_attribute_too() {
        let mut registry = Registry::new();
        registry.read(TakesLoop);
        let refused = registry.offer(Limits::default(), None).err().unwrap();
        assert!(
            refused.to_string().contains("which holds itself"),
            "{refused}"
        );
    }
}
