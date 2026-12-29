//! Which arguments are accepted, for input types of many shapes.

#[cfg(test)]
mod arguments {
    use std::collections::{BTreeMap, BTreeSet, HashSet};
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

    #[derive(Default, PartialEq, Serialize, Deserialize, JsonSchema)]
    struct Filter {
        limit: Option<u8>,
    }

    #[derive(Serialize, Deserialize, JsonSchema)]
    #[serde(tag = "kind")]
    enum Quiet {
        Search {
            #[serde(default, skip_serializing_if = "is_default")]
            filter: Filter,
            #[serde(default)]
            tags: HashSet<String>,
        },
    }

    fn is_default(filter: &Filter) -> bool {
        *filter == Filter::default()
    }

    /// Has a field with the name of a keyword of JSON Schema.
    #[derive(Serialize, Deserialize, JsonSchema)]
    struct Keyword {
        properties: Vec<String>,
        shape: Tagged,
    }

    #[tokio::test]
    async fn a_name_of_another_form_is_refused() {
        refuses::<Tagged>(json!({"kind": "Round", "size": 1, "width": 1}), "width").await;
        refuses::<Tagged>(json!({"kind": "Sized", "width": 1, "size": 1}), "size").await;
    }

    #[tokio::test]
    async fn a_name_is_found_where_the_type_writes_less_or_in_another_order() {
        let tags: Vec<String> = (0..20).map(|tag| tag.to_string()).collect();
        let quiet = json!({"kind": "Search", "filter": {"limt": 5}, "tags": tags});
        refuses::<Quiet>(quiet, "filter.limt").await;
        let shape = json!({"kind": "Round", "size": 1, "type": "x"});
        let keyword = json!({"properties": [], "shape": shape});
        refuses::<Keyword>(keyword, "shape.type").await;
    }

    #[tokio::test]
    async fn values_that_the_type_writes_in_another_way_are_accepted() {
        accepts::<BTreeMap<Ipv6Addr, u8>>(json!({"0:0:0:0:0:0:0:1": 1})).await;
        accepts::<BTreeSet<BTreeMap<String, u8>>>(json!([{"b": 1}, {"a": 1}])).await;
        accepts::<Quiet>(json!({"kind": "Search", "filter": {"limit": null}})).await;
    }

    #[tokio::test]
    async fn arguments_that_cannot_be_read_name_the_likely_mistake() {
        let error = error::<Tagged>(json!({"kind": "Round", "sise": 1})).await;
        let error = error.unwrap();
        assert!(error.contains("missing field `size`"), "{error}");
        assert!(
            error.ends_with("the schema has no name 'field.sise'"),
            "{error}"
        );
    }

    /// The error for a tree of 55 levels, which has to come quickly.
    async fn deep(end: Value, level: fn(Value) -> Value) -> Option<String> {
        let tree = (0..55).fold(end, |tree, _| level(tree));
        let work = tokio::task::spawn_blocking(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_time()
                .build()
                .unwrap();
            runtime.block_on(error::<Tree>(tree))
        });
        let error = tokio::time::timeout(std::time::Duration::from_secs(20), work);
        error.await.unwrap().unwrap()
    }

    #[tokio::test]
    async fn a_deep_argument_is_checked_quickly() {
        let leaf = json!({"kind": "Leaf", "text": "a"});
        let odd = json!({"kind": "Leaf", "text": "a", "x": 1});
        let and = |tree| json!({"kind": "And", "items": [tree]});
        assert_eq!(deep(leaf.clone(), and).await, None);
        assert!(deep(odd, and).await.unwrap().contains("items.0.x'"));
        let error = deep(leaf, |tree| json!({"items": [tree]})).await;
        assert!(error.unwrap().contains("kind"));
    }

    #[tokio::test]
    async fn a_large_argument_is_checked_quickly() {
        let sizes: Vec<Value> = (0..20_000)
            .map(|_| json!({"width": 1, "notes": []}))
            .collect();
        let started = std::time::Instant::now();
        accepts::<Vec<Size>>(json!(sizes)).await;
        assert!(started.elapsed().as_secs() < 20);
    }
}
