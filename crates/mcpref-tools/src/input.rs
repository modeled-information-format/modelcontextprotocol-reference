//! Turns the arguments of a call into the tool's own input type.

use std::collections::HashSet;

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::ToolError;

/// What a tool's input has to be: a struct that derives `Serialize`, `Deserialize`, and
/// `JsonSchema`. The documentation of each field becomes its description in the schema.
///
/// Leave out `#[serde(alias)]`: clients cannot see another name in the schema, so it is refused. Inside an
/// enum with a tag, or a flattened struct, a name that belongs to another part of the input is dropped
/// without an error; a name that is nowhere in the schema is always refused.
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
    let arguments = Value::Object(arguments);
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
        unknown = dropped(&arguments, parsed, schema);
    }
    // `serde` leaves the name of an enum's variant out of the path, so its report comes last.
    if unknown.is_empty() {
        unknown = ignored;
    }
    if unknown.is_empty() {
        return parsed.map_err(|error| ToolError::new(format!("invalid arguments: {error}")));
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

/// The names that the type did not keep and that its schema does not have.
///
/// `serde` does not report every name that it drops: it says nothing about those inside an enum with a
/// tag, or inside a flattened struct. So the parsed arguments are written as JSON again and compared. A
/// name in the schema may be missing there, because a type can leave out a value that says nothing.
fn dropped(arguments: &Value, parsed: &impl Input, schema: &JsonObject) -> Vec<String> {
    let mut missing = Vec::new();
    if let Ok(kept) = serde_json::to_value(parsed) {
        compare(arguments, &kept, "", &mut missing);
    }
    if missing.is_empty() {
        return Vec::new();
    }
    let mut known = HashSet::new();
    add_names(schema, &mut known);
    let unknown = missing
        .into_iter()
        .filter(|(name, _)| !known.contains(name));
    unknown.map(|(_, path)| path).collect()
}

/// Collects the names, each with its path, that `given` has and `kept` does not. Parts that the type
/// writes in another form cannot be compared, and are passed over.
fn compare<'a>(given: &'a Value, kept: &Value, path: &str, missing: &mut Vec<(&'a str, String)>) {
    let inside = |name: &str| match path {
        "" => name.to_owned(),
        _ => format!("{path}.{name}"),
    };
    match (given, kept) {
        (Value::Object(given), Value::Object(kept)) => {
            for (name, value) in given {
                match kept.get(name) {
                    Some(kept) => compare(value, kept, &inside(name), missing),
                    None => missing.push((name, inside(name))),
                }
            }
        },
        (Value::Array(given), Value::Array(kept)) if given.len() == kept.len() => {
            for (at, (given, kept)) in given.iter().zip(kept).enumerate() {
                compare(given, kept, &inside(&at.to_string()), missing);
            }
        },
        _ => {},
    }
}

/// Collects every name that a schema gives to a property, at any depth.
fn add_names<'a>(schema: &'a JsonObject, names: &mut HashSet<&'a str>) {
    let properties = schema.get("properties").and_then(Value::as_object);
    names.extend(
        properties
            .into_iter()
            .flatten()
            .map(|(name, _)| name.as_str()),
    );
    for part in schema.values() {
        let list = part.as_array().into_iter().flatten();
        let parts = list.chain([part]).filter_map(Value::as_object);
        parts.for_each(|part| add_names(part, names));
    }
}

/// The names of a tool's arguments, as in `cursor, size`.
pub fn names(schema: &JsonObject) -> String {
    let known = schema.get("properties").and_then(Value::as_object);
    let names = known
        .into_iter()
        .flat_map(|known| known.keys().map(String::as_str));
    names.collect::<Vec<_>>().join(", ")
}
