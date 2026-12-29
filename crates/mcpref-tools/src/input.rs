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
/// Leave out `#[serde(alias)]`: clients cannot see another name in the schema, so it is refused. Give an
/// enum with data a `#[serde(tag)]`. Without one, a name that belongs to another form is not noticed.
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
    let arguments = Value::Object(arguments);
    let shape = Value::Object(schema.clone());
    let mut unknown: Vec<String> = Vec::new();
    find_unknown(&arguments, &[&shape], schema, "", &mut unknown);
    let mut ignored = Vec::new();
    let parsed = serde_ignored::deserialize(arguments, |path| {
        // A `?` stands for an `Option` or a newtype, which clients do not see.
        let path = path.to_string();
        let path = path.split('.').filter(|part| *part != "?");
        ignored.push(path.collect::<Vec<_>>().join("."));
    });
    // The schema gives the better path, and `serde` also sees a type whose schema says little.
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

/// Collects the names that no schema in `shapes` has. `serde` does not report every name that it
/// drops: it says nothing about those inside an enum with a tag, or inside a flattened struct.
fn find_unknown(
    value: &Value,
    shapes: &[&Value],
    root: &JsonObject,
    path: &str,
    unknown: &mut Vec<String>,
) {
    let mut forms = Vec::new();
    for shape in shapes {
        add_forms(shape, root, &mut forms);
    }
    let inside = |name: &str| match path {
        "" => name.to_owned(),
        _ => format!("{path}.{name}"),
    };
    match value {
        Value::Array(items) => {
            let shapes: Vec<_> = forms.iter().filter_map(|form| form.get("items")).collect();
            for (at, item) in items.iter().enumerate() {
                find_unknown(item, &shapes, root, &inside(&at.to_string()), unknown);
            }
        },
        Value::Object(object) => {
            forms.retain(|form| fits(form, object));
            let closed = !forms.is_empty() && forms.iter().all(|form| is_closed(form));
            for (name, value) in object {
                let shapes = shapes_of(name, &forms);
                if shapes.is_empty() && closed {
                    unknown.push(inside(name));
                }
                find_unknown(value, &shapes, root, &inside(name), unknown);
            }
        },
        _ => {},
    }
}

/// Follows references and choices to the schemas that say something about the value itself.
fn add_forms<'a>(shape: &'a Value, root: &'a JsonObject, forms: &mut Vec<&'a JsonObject>) {
    let Some(shape) = shape.as_object() else {
        return;
    };
    let reference = shape.get("$ref").and_then(Value::as_str);
    let name = reference.and_then(|reference| reference.strip_prefix("#/$defs/"));
    let target = name.and_then(|name| root.get("$defs")?.get(name));
    let choices = ["oneOf", "anyOf", "allOf"]
        .iter()
        .filter_map(|choice| shape.get(*choice)?.as_array())
        .flatten();
    let before = forms.len();
    for next in target.into_iter().chain(choices) {
        add_forms(next, root, forms);
    }
    if forms.len() == before || shape.contains_key("properties") {
        forms.push(shape);
    }
}

/// Whether the object can have this form: a tag that names another form rules it out.
fn fits(form: &JsonObject, object: &JsonObject) -> bool {
    let is_object = form.get("type").is_none_or(|kind| {
        kind == "object"
            || kind
                .as_array()
                .is_some_and(|kinds| kinds.contains(&"object".into()))
    });
    let known = form.get("properties").and_then(Value::as_object);
    is_object
        && known.into_iter().flatten().all(|(name, shape)| {
            let tag = shape.get("const");
            tag.is_none() || object.get(name).is_none_or(|value| Some(value) == tag)
        })
}

/// Whether the form names everything that it accepts.
fn is_closed(form: &JsonObject) -> bool {
    form.contains_key("type")
        && !form.contains_key("patternProperties")
        && form
            .get("additionalProperties")
            .is_none_or(|more| *more == Value::Bool(false))
}

fn shapes_of<'a>(name: &str, forms: &[&'a JsonObject]) -> Vec<&'a Value> {
    let known = |form: &&'a JsonObject| form.get("properties")?.get(name);
    let named: Vec<_> = forms.iter().filter_map(known).collect();
    if named.is_empty() {
        let more = forms
            .iter()
            .filter_map(|form| form.get("additionalProperties"));
        return more.filter(|more| more.is_object()).collect();
    }
    named
}

/// The names of a tool's arguments, as in `cursor, size`.
pub fn names(schema: &JsonObject) -> String {
    let known = schema.get("properties").and_then(Value::as_object);
    let names = known
        .into_iter()
        .flat_map(|known| known.keys().map(String::as_str));
    names.collect::<Vec<_>>().join(", ")
}
