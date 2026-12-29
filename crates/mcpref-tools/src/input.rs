//! Turns the arguments of a call into the tool's own input type.

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::{ToolError, dropped};

/// What a tool's input has to be: a struct that derives `Serialize`, `Deserialize`, and
/// `JsonSchema`. The documentation of each field becomes its description in the schema.
///
/// Leave out `#[serde(alias)]`: clients cannot see another name in the schema, so it is refused. A name
/// that the type ignores is refused too, at any depth. To find one, the server may read the arguments
/// several times, with other values in them, so reading them must have no side effect. Two things follow:
///
/// - A nested field that takes any value, and that `Serialize` leaves out, looks ignored. Write it out.
/// - In a very large input, the check stops after a million values. `serde` still finds a wrong name in a
///   plain struct, but one inside an enum with a tag, or a flattened struct, can then pass.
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
    schema
        .entry("properties")
        .or_insert_with(|| Value::Object(JsonObject::new()));
    schema
        .entry("additionalProperties")
        .or_insert(Value::Bool(false));
    Ok(())
}

/// Checks the arguments. An argument that the type does not define is refused by name, at any depth.
pub fn parse<T: Input>(arguments: JsonObject, schema: &JsonObject) -> Result<T, ToolError> {
    let known = schema.get("properties").and_then(Value::as_object);
    let closed = schema.get("additionalProperties") == Some(&Value::Bool(false));
    let mut unknown: Vec<String> = Vec::new();
    if closed {
        let is_unknown = |name: &&String| known.is_none_or(|known| !known.contains_key(*name));
        unknown.extend(arguments.keys().filter(is_unknown).cloned());
    }
    let mut arguments = Value::Object(arguments);
    let mut ignored = Vec::new();
    let parsed = serde_ignored::deserialize(&arguments, |path| {
        // A `?` stands for an `Option` or a newtype, which clients do not see.
        let path = path.to_string();
        let path = path.split('.').filter(|part| *part != "?");
        ignored.push(path.collect::<Vec<_>>().join("."));
    });
    if unknown.is_empty()
        && let Ok(parsed) = &parsed
    {
        unknown = dropped::find(&mut arguments, parsed, schema);
    }
    // `serde` leaves the name of an enum's variant out of the path, so its report comes last.
    if unknown.is_empty() {
        unknown = ignored;
    }
    if unknown.is_empty() {
        return parsed.map_err(|error| {
            let hint = dropped::unfamiliar(&arguments, schema);
            let hint = hint.map(|name| format!("; the schema has no name '{name}'"));
            let hint = hint.unwrap_or_default();
            ToolError::new(format!("invalid arguments: {error}{hint}"))
        });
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
