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
/// The server refuses an argument that the tool does not have. For the fields of the input itself this
/// needs nothing. **Every struct and enum inside it needs `#[serde(deny_unknown_fields)]`**, because only
/// the type can tell which names it ignores. The server does not start without it, and names the type.
///
/// It does not start with these either, and says what to do instead:
///
/// - A choice without a tag (`#[serde(untagged)]`) that has names in it, because `serde` does not say
///   which name is wrong.
/// - A type inside the input that flattens an enum, or a type that only wraps another.
///
/// A type from a library, such as `Duration`, cannot have the attribute. Use a plain field, such as a
/// number of seconds. If the type refuses unknown names itself, as `Duration` does, you can also give the
/// field a schema of your own with `#[schemars(with = "...")]`. The server trusts that schema.
///
/// Five things that the server cannot see in the schema:
///
/// - A variant without fields in an enum with a tag, such as `All`, ignores other names. Write `All {}`.
/// - A choice without a tag between one struct and nothing looks like an `Option`. Use an `Option`.
/// - A flattened struct that flattens another one makes `serde` refuse valid calls. Flatten only once.
/// - `#[serde(flatten)]` on an `Option` takes a wrong value as no value. Flatten only a plain struct.
/// - `#[serde(alias)]` gives a name that clients cannot see.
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
    if let Some(fault) = find_fault(schema) {
        return Err(fault);
    }
    schema
        .entry("properties")
        .or_insert_with(|| Value::Object(JsonObject::new()));
    schema
        .entry("additionalProperties")
        .or_insert(Value::Bool(false));
    Ok(())
}

/// Finds a type inside the input that would ignore a wrong name, or refuse it without naming it.
fn find_fault(input: &JsonObject) -> Option<String> {
    let mut schemas = parts(input, "a type inside it");
    while let Some((name, schema)) = schemas.pop() {
        let fault = fault(&name, schema, input);
        if fault.is_some() {
            return fault;
        }
        schemas.extend(parts(schema, &name));
    }
    None
}

/// `schemars` writes `additionalProperties` for a type that refuses other names, and for one that keeps
/// them. It writes `unevaluatedProperties` where it cannot list the names that a type flattens.
fn fault(name: &str, schema: &JsonObject, input: &JsonObject) -> Option<String> {
    let points_to_input = schema.get("$ref").is_some_and(|target| target == "#");
    if points_to_input && !input.contains_key("additionalProperties") {
        return Some(advise("the input, which holds itself,"));
    }
    if schema.contains_key("unevaluatedProperties") {
        return Some(format!(
            "{name} flattens an enum, or a type that wraps another, and `serde` cannot check that; put it \
             in a field of its own"
        ));
    }
    let forms = schema.get("anyOf").and_then(Value::as_array);
    let forms = forms.into_iter().flatten().filter(|form| !is_null(form));
    let forms: Vec<&JsonObject> = forms.filter_map(Value::as_object).collect();
    if forms.len() > 1 && forms.iter().any(|form| has_names(form, input)) {
        return Some(format!(
            "{name} is a choice without a tag, so a wrong name in it cannot be named; remove \
             `#[serde(untagged)]` from it"
        ));
    }
    if !is_open(schema) {
        return None;
    }
    // Here a variant holds a type without a field for it. Often that type is the one to correct.
    let Some((inner, target)) = target(schema, input) else {
        return Some(advise(name));
    };
    if is_open(target) {
        return Some(advise(&format!("the type '{inner}'")));
    }
    Some(format!(
        "{name} has a variant that holds '{inner}' directly, so its names cannot be checked; give it a \
         field, as in `Variant {{ value: {inner} }}`"
    ))
}

/// Whether the schema is for an object, and does not say what happens to other names.
fn is_open(schema: &JsonObject) -> bool {
    is_object(schema) && !schema.contains_key("additionalProperties")
}

/// The type that a schema points to, with its name.
fn target<'a>(schema: &'a JsonObject, input: &'a JsonObject) -> Option<(&'a str, &'a JsonObject)> {
    let name = schema.get("$ref")?.as_str()?.strip_prefix("#/$defs/")?;
    Some((name, input.get("$defs")?.get(name)?.as_object()?))
}

fn advise(name: &str) -> String {
    format!(
        "{name} would ignore a name that it does not have; add `#[serde(deny_unknown_fields)]` to it. \
         For a type from a library, use a plain field, such as a number of seconds. Put data of any \
         shape in a field of its own"
    )
}

fn is_null(schema: &Value) -> bool {
    schema.get("type").is_some_and(|kind| kind == "null")
}

/// The type of an `Option` can be a list, such as `["object", "null"]`.
fn is_object(schema: &JsonObject) -> bool {
    schema.get("type").is_some_and(|kind| {
        let mut kinds = kind.as_array().into_iter().flatten().chain([kind]);
        kinds.any(|kind| kind == "object")
    })
}

/// Whether the schema has fields with names, at any depth.
fn has_names(schema: &JsonObject, input: &JsonObject) -> bool {
    let mut schemas = vec![schema];
    let mut seen = HashSet::new();
    while let Some(schema) = schemas.pop() {
        let points_to_input = schema.get("$ref").is_some_and(|target| target == "#");
        if points_to_input || schema.contains_key("properties") {
            return true;
        }
        let target = target(schema, input).filter(|(name, _)| seen.insert(*name));
        schemas.extend(target.map(|(_, target)| target));
        schemas.extend(parts(schema, "").into_iter().map(|(_, part)| part));
    }
    false
}

/// The schemas directly inside this one, each with the name of the type that it belongs to.
fn parts<'a>(schema: &'a JsonObject, name: &str) -> Vec<(String, &'a JsonObject)> {
    let mut found: Vec<(String, &Value)> = Vec::new();
    for (keyword, part) in schema {
        match (keyword.as_str(), part) {
            // These hold data, not schemas.
            ("default" | "examples" | "const" | "enum", _) => {},
            ("$defs", Value::Object(types)) => {
                let types = types.iter();
                found.extend(types.map(|(name, part)| (format!("the type '{name}'"), part)));
            },
            ("properties" | "patternProperties", Value::Object(fields)) => {
                found.extend(fields.values().map(|part| (name.to_owned(), part)));
            },
            (_, Value::Array(parts)) => {
                found.extend(parts.iter().map(|part| (name.to_owned(), part)));
            },
            _ => found.push((name.to_owned(), part)),
        }
    }
    let found = found.into_iter();
    found
        .filter_map(|(name, part)| Some((name, part.as_object()?)))
        .collect()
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
        return serde_path_to_error::deserialize(Value::Object(arguments)).map_err(|error| {
            let place = error.path().to_string();
            let place = match place.as_str() {
                "." => String::new(),
                place => format!(" at '{place}'"),
            };
            ToolError::new(format!("invalid arguments{place}: {}", error.inner()))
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
