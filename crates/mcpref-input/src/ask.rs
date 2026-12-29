//! What an author calls.

use mcpref_core::{AskError, CallContext};
use rmcp::model::{ElicitRequestParams, ElicitResult, ElicitationAction, ElicitationSchema};
use schemars::JsonSchema;
use schemars::generate::SchemaSettings;
use schemars::transform::AddNullable;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

/// What the user did with a question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reply<T> {
    /// The user agreed, and this is what they filled in.
    Accepted(T),
    /// The user said no.
    Declined,
    /// The user closed the question without a choice.
    Cancelled,
}

/// Shows the user a form with the fields of `T`, and gives what they filled in.
///
/// `T` is a struct whose fields are texts, numbers, booleans, or enums without data. The comment of a
/// field is its description. An answer that does not fit `T` is asked for again.
///
/// `key` names the question within the call. The client reads the form's content, so never ask for a
/// password or another secret here: use [`page`].
///
/// # Errors
///
/// [`AskError::Waiting`] until the user has answered. Pass it on with `?`.
pub fn form<T: JsonSchema + DeserializeOwned>(
    context: &CallContext,
    key: &str,
    message: impl Into<String>,
) -> Result<Reply<T>, AskError> {
    let schema = ElicitationSchema::from_json_schema(fields::<T>());
    let question = ElicitRequestParams::FormElicitationParams {
        meta: None,
        message: message.into(),
        requested_schema: schema.map_err(|error| unusable(key, &error))?,
    };
    let fits = |answer: &ElicitResult| {
        answer.action != ElicitationAction::Accept || read::<T>(answer).is_ok()
    };
    let answer = context.input.ask(key, question, &fits)?;
    match answer.action {
        ElicitationAction::Accept => read(&answer)
            .map(Reply::Accepted)
            .map_err(|error| unusable(key, &error)),
        ElicitationAction::Decline => Ok(Reply::Declined),
        _ => Ok(Reply::Cancelled),
    }
}

/// Asks the user to open a page, for example to sign in to another system or to pay.
///
/// [`Reply::Accepted`] says that the user agreed to open it, not that they finished there: check that
/// yourself. The address has to start with `https://`, and must not hold a secret or let anyone in who
/// has only the address.
///
/// # Errors
///
/// [`AskError::Waiting`] until the user has answered. Pass it on with `?`.
pub fn page(
    context: &CallContext,
    key: &str,
    message: impl Into<String>,
    url: impl Into<String>,
) -> Result<Reply<()>, AskError> {
    let url = url.into();
    let host = url.strip_prefix("https://").unwrap_or_default();
    if host.is_empty() || host.starts_with('/') || url.contains(char::is_whitespace) {
        return Err(unusable(key, "the address of a page starts with https://"));
    }
    let question = ElicitRequestParams::UrlElicitationParams {
        meta: None,
        message: message.into(),
        url,
        // This revision of the protocol has no such field.
        elicitation_id: String::new(),
    };
    Ok(match context.input.ask(key, question, &|_| true)?.action {
        ElicitationAction::Accept => Reply::Accepted(()),
        ElicitationAction::Decline => Reply::Declined,
        _ => Reply::Cancelled,
    })
}

fn unusable(key: &str, reason: &(impl ToString + ?Sized)) -> AskError {
    AskError::Form {
        key: key.to_owned(),
        reason: reason.to_string(),
    }
}

fn read<T: DeserializeOwned>(answer: &ElicitResult) -> Result<T, serde_json::Error> {
    let content = answer.content.clone();
    serde_json::from_value(content.unwrap_or_else(|| Value::Object(Map::new())))
}

/// The schema of the form. A form has no `$ref`, and leaves a field out where Rust has an `Option`.
fn fields<T: JsonSchema>() -> Map<String, Value> {
    let mut settings = SchemaSettings::draft07();
    settings.inline_subschemas = true;
    settings.transforms = vec![Box::new(AddNullable::default())];
    let mut schema = settings.into_generator().into_root_schema_for::<T>();
    let properties = schema.get_mut("properties").and_then(Value::as_object_mut);
    for field in properties.into_iter().flat_map(Map::values_mut) {
        if let Some(field) = field.as_object_mut() {
            field.remove("nullable");
        }
    }
    schema.as_object().cloned().unwrap_or_default()
}
