//! Finds the arguments that a tool's input type ignores.
//!
//! `serde` does not report every name that it drops: it says nothing about those inside an enum with a
//! tag, or inside a flattened struct. So the type itself is asked. Other values are put in the place of an
//! argument, and if none of them makes a difference, the type ignores that name.

use std::collections::HashSet;

use rmcp::model::JsonObject;
use serde_json::{Value, json};

use crate::input::Input;

/// How many names are reported at most.
const MOST_NAMES: usize = 10;

/// How many JSON values may be read again in one call, so that a large input cannot hold up the server.
const MOST_WORK: usize = 1_000_000;

/// One step from a value to a value inside it.
#[derive(Clone, PartialEq)]
enum Step {
    Name(String),
    At(usize),
}

type Place = Vec<Step>;

/// The nested names that make no difference to `parsed`, each with its path. The names at the top are
/// left out, because the schema lists all of those.
pub fn find<T: Input>(arguments: &mut Value, parsed: &T, schema: &JsonObject) -> Vec<String> {
    let Ok(kept) = serde_json::to_value(parsed) else {
        return Vec::new();
    };
    let mut places = Vec::new();
    visit(arguments, Some(&kept), &mut Vec::new(), &mut places);
    if places.is_empty() {
        return Vec::new();
    }
    // The most likely mistakes come first, in case the work reaches its limit.
    let known = names(schema);
    places.sort_by_key(|place| is_known(place, &known));
    let kept = sorted(&kept);
    let mut left = (MOST_WORK / count(arguments)).max(1);
    let mut dropped: Vec<Place> = Vec::new();
    for place in places {
        if left == 0 || dropped.len() == MOST_NAMES {
            break;
        }
        if is_ignored::<T>(arguments, &place, &kept, &mut left) {
            dropped.push(place);
        }
    }
    let inside = |place: &Place| {
        let mut others = dropped.iter();
        others.any(|other| other.len() < place.len() && place.starts_with(other))
    };
    let outermost = dropped.iter().filter(|place| !inside(place));
    outermost.map(written).collect()
}

/// The first nested name that is nowhere in the schema. It explains arguments that could not be read.
pub fn unfamiliar(arguments: &Value, schema: &JsonObject) -> Option<String> {
    let mut places = Vec::new();
    visit(arguments, None, &mut Vec::new(), &mut places);
    let known = names(schema);
    let place = places.iter().find(|place| !is_known(place, &known));
    place.map(written)
}

/// Collects the places of the nested names that `kept` does not have.
fn visit(given: &Value, kept: Option<&Value>, path: &mut Place, places: &mut Vec<Place>) {
    match given {
        Value::Object(given) => {
            for (name, value) in given {
                let kept = kept.and_then(|kept| kept.get(name));
                let nested = !path.is_empty();
                path.push(Step::Name(name.clone()));
                if nested && kept.is_none() {
                    places.push(path.clone());
                }
                visit(value, kept, path, places);
                path.pop();
            }
        },
        Value::Array(given) => {
            for (at, value) in given.iter().enumerate() {
                path.push(Step::At(at));
                visit(value, kept.and_then(|kept| kept.get(at)), path, places);
                path.pop();
            }
        },
        _ => {},
    }
}

/// Whether the parsed input stays the same, whatever the value in this place is.
fn is_ignored<T: Input>(
    arguments: &mut Value,
    place: &Place,
    kept: &Value,
    left: &mut usize,
) -> bool {
    // One of these is wrong for any type, or else shows up in the result.
    let others = [
        json!({"?": 0}),
        json!(true),
        json!(7),
        json!("?"),
        json!(["?"]),
    ];
    for other in others {
        *left = left.saturating_sub(1);
        let Some(given) = put(arguments, place, other) else {
            return false;
        };
        let parsed = T::deserialize(&*arguments).ok();
        let same = parsed.and_then(|parsed| serde_json::to_value(parsed).ok());
        let same = same.is_some_and(|value| sorted(&value) == *kept);
        put(arguments, place, given);
        if !same {
            return false;
        }
    }
    true
}

/// Puts a value in a place, and gives the one that was there.
fn put(arguments: &mut Value, place: &Place, value: Value) -> Option<Value> {
    let start = Some(arguments);
    let found = place.iter().fold(start, |inside, step| match step {
        Step::Name(name) => inside?.get_mut(name),
        Step::At(at) => inside?.get_mut(at),
    });
    found.map(|found| std::mem::replace(found, value))
}

/// The value with every list in a fixed order, because a set is written in any order.
fn sorted(value: &Value) -> Value {
    match value {
        Value::Object(parts) => {
            let mut parts: Vec<_> = parts.iter().collect();
            parts.sort_by_key(|(name, _)| *name);
            let parts = parts.into_iter();
            Value::Object(
                parts
                    .map(|(name, part)| (name.clone(), sorted(part)))
                    .collect(),
            )
        },
        Value::Array(parts) => {
            let mut parts: Vec<_> = parts.iter().map(sorted).collect();
            parts.sort_by_cached_key(Value::to_string);
            Value::Array(parts)
        },
        other => other.clone(),
    }
}

fn count(value: &Value) -> usize {
    let inside: usize = match value {
        Value::Object(parts) => parts.values().map(count).sum(),
        Value::Array(parts) => parts.iter().map(count).sum(),
        _ => 0,
    };
    inside + 1
}

fn is_known(place: &Place, known: &HashSet<&str>) -> bool {
    matches!(place.last(), Some(Step::Name(name)) if known.contains(name.as_str()))
}

fn written(place: &Place) -> String {
    let steps = place.iter().map(|step| match step {
        Step::Name(name) => name.clone(),
        Step::At(at) => at.to_string(),
    });
    steps.collect::<Vec<_>>().join(".")
}

/// Every name that a schema gives to a property, at any depth.
fn names(schema: &JsonObject) -> HashSet<&str> {
    let mut names = HashSet::new();
    let mut schemas = vec![schema];
    while let Some(schema) = schemas.pop() {
        for (keyword, part) in schema {
            let parts: Vec<&Value> = match (keyword.as_str(), part) {
                ("properties", Value::Object(parts)) => {
                    names.extend(parts.keys().map(String::as_str));
                    parts.values().collect()
                },
                ("$defs", Value::Object(parts)) => parts.values().collect(),
                (_, Value::Array(parts)) => parts.iter().collect(),
                _ => vec![part],
            };
            schemas.extend(parts.into_iter().filter_map(Value::as_object));
        }
    }
    names
}
