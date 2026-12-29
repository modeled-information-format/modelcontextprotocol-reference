//! Turns the arguments of a call into the tool's own input type.

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::ToolError;

/// What a tool's input has to be: a struct that derives `Serialize`, `Deserialize`, and
/// `JsonSchema`. The documentation of each field becomes its description in the schema.
///
/// The server refuses an argument that the tool does not have. For the fields of the input itself this
/// needs nothing. **Every struct and enum inside it needs `#[serde(deny_unknown_fields)]`**, because only
/// the type can tell which names it ignores. The server does not start without it, and names the type.
///
/// Four things that `serde` does not tell the server, and that are best left out:
///
/// - `#[serde(alias)]`: clients cannot see the other name in the schema.
/// - A variant without fields in an enum with a tag, such as `All`: it ignores other names. Write `All {}`.
/// - `#[serde(untagged)]`: a wrong name is refused, but the error does not say which one.
/// - `#[serde(flatten)]` on an `Option`: a wrong value in it counts as no value.
pub trait Input: DeserializeOwned + Serialize + JsonSchema + Send + 'static {}

impl<T: DeserializeOwned + Serialize + JsonSchema + Send + 'static> Input for T {}

/// Makes the schema refuse arguments that it does not name, unless the type accepts any.
///
/// A type that is a choice between forms cannot be used, because its names are not all in one place,
/// and many clients refuse such a schema.
pub fn close(schema: &mut JsonObject) -> Result<(), String> {
    if ["oneOf", "anyOf", "allOf", "$ref"]
        .iter()
        .any(|choice| schema.contains_key(*choice))
    {
        return Err(
            "it is a choice between forms; put the enum in a field of its own, without `flatten`"
                .to_owned(),
        );
    }
    if let Some(name) = find_open(schema) {
        return Err(format!(
            "{name} would ignore a name that it does not have; add `#[serde(deny_unknown_fields)]` to \
             it, and put data of any shape in a field of its own"
        ));
    }
    schema
        .entry("properties")
        .or_insert_with(|| Value::Object(JsonObject::new()));
    schema
        .entry("additionalProperties")
        .or_insert(Value::Bool(false));
    Ok(())
}

/// Finds a type inside the input that does not say what happens to other names. `schemars` writes
/// `additionalProperties` for a type that refuses them, and for one that keeps them.
fn find_open(input: &JsonObject) -> Option<String> {
    let mut schemas = vec![("a type inside it".to_owned(), input)];
    while let Some((name, schema)) = schemas.pop() {
        let is_object = schema.get("type").is_some_and(|kind| kind == "object");
        let is_open = is_object && !schema.contains_key("additionalProperties");
        if is_open && !std::ptr::eq(schema, input) {
            return Some(name);
        }
        // The input can hold itself. Its own names are checked only at the top.
        if schema.get("$ref").is_some_and(|target| target == "#")
            && !input.contains_key("additionalProperties")
        {
            return Some("the input, which holds itself,".to_owned());
        }
        for (keyword, part) in schema {
            let parts: Vec<(String, &Value)> = match (keyword.as_str(), part) {
                // These hold data, not schemas.
                ("default" | "examples" | "const" | "enum", _) => Vec::new(),
                ("$defs", Value::Object(parts)) => {
                    let named = parts.iter();
                    named
                        .map(|(name, part)| (format!("the type '{name}'"), part))
                        .collect()
                },
                ("properties" | "patternProperties", Value::Object(parts)) => {
                    parts.values().map(|part| (name.clone(), part)).collect()
                },
                (_, Value::Array(parts)) => parts.iter().map(|part| (name.clone(), part)).collect(),
                _ => vec![(name.clone(), part)],
            };
            let parts = parts.into_iter();
            schemas.extend(parts.filter_map(|(name, part)| Some((name, part.as_object()?))));
        }
    }
    None
}

/// Checks the arguments. The names at the top are compared with the schema, and `serde` refuses the
/// others, because `close` made sure that every type inside the input does so.
pub fn parse<T: Input>(arguments: JsonObject, schema: &JsonObject) -> Result<T, ToolError> {
    let known = schema.get("properties").and_then(Value::as_object);
    let closed = schema.get("additionalProperties") == Some(&Value::Bool(false));
    let is_unknown = |name: &&String| known.is_none_or(|known| !known.contains_key(*name));
    let unknown = arguments.keys().filter(is_unknown).cloned();
    let unknown: Vec<String> = unknown.collect();
    if unknown.is_empty() || !closed {
        return serde_json::from_value(Value::Object(arguments))
            .map_err(|error| ToolError::new(format!("invalid arguments: {error}")));
    }
    let takes = names(schema);
    Err(ToolError::new(format!(
        "unknown argument '{}'; this tool takes {}",
        unknown.join("', '"),
        if takes.is_empty() {
            "no arguments".to_owned()
        } else {
            takes
        }
    )))
}

/// The names of a tool's arguments, as in `cursor, size`.
pub fn names(schema: &JsonObject) -> String {
    let known = schema.get("properties").and_then(Value::as_object);
    let names = known
        .into_iter()
        .flat_map(|known| known.keys().map(String::as_str));
    names.collect::<Vec<_>>().join(", ")
}
