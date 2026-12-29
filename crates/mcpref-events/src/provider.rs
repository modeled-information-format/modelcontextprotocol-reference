//! Answers the methods of the extension.

use std::collections::BTreeMap;
use std::sync::Arc;

use jiff::Timestamp;
use mcpref_core::{Answer, CallContext, Caller, ExtensionProvider, page};
use rmcp::ErrorData;
use rmcp::model::JsonObject;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use tokio::sync::Semaphore;

use crate::feed::{Place, Reader, oldest};
use crate::registry::Entry;
use crate::{Access, fault, stream};

/// How many types of events go on one page of the list.
const PAGE_SIZE: usize = 50;

/// How many occurrences a client gets at once, unless it asks for fewer.
const MOST_EVENTS: usize = 50;

/// When to ask again, in milliseconds.
const NEXT_POLL: u64 = 5000;

/// The events of a server.
pub struct Events {
    entries: BTreeMap<&'static str, Entry>,
    now: fn() -> Timestamp,
    streams: Arc<Semaphore>,
    most_streams: usize,
}

/// What a client wants to hear of, and from where on.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Wanted {
    name: String,
    arguments: Option<JsonObject>,
    cursor: Option<String>,
    max_age_ms: Option<u64>,
    max_events: Option<std::num::NonZeroUsize>,
    heartbeat_ms: Option<std::num::NonZeroU64>,
}

#[derive(Deserialize)]
struct Named {
    name: String,
}

#[derive(Deserialize)]
struct Listed {
    cursor: Option<String>,
}

fn read<T: DeserializeOwned>(params: Option<Value>) -> Result<T, ErrorData> {
    let params = params.unwrap_or_else(|| json!({}));
    serde_path_to_error::deserialize(params).map_err(|error| {
        let text = format!("invalid value at '{}': {}", error.path(), error.inner());
        ErrorData::invalid_params(text, None)
    })
}

fn object(value: Value) -> JsonObject {
    match value {
        Value::Object(object) => object,
        _ => JsonObject::new(),
    }
}

impl Events {
    pub(crate) fn new(
        entries: BTreeMap<&'static str, Entry>,
        streams: usize,
        now: fn() -> Timestamp,
    ) -> Self {
        let most_streams = streams.min(Semaphore::MAX_PERMITS);
        Self {
            entries,
            now,
            streams: Arc::new(Semaphore::new(most_streams)),
            most_streams,
        }
    }

    fn list(&self, params: Option<Value>) -> Result<JsonObject, ErrorData> {
        let Listed { cursor } = read(params)?;
        let all = self.entries.iter().collect();
        let page = page(all, cursor.as_deref(), PAGE_SIZE, |(name, _)| name)?;
        let shown: Vec<&Value> = page.items.iter().map(|(_, entry)| &entry.shown).collect();
        let mut result = json!({"events": shown});
        if let Some(next) = page.next {
            result["nextCursor"] = next.into();
        }
        Ok(object(result))
    }

    /// Opens a feed, if the caller may hear of the event.
    async fn open(
        &self,
        wanted: &mut Wanted,
        caller: Caller,
    ) -> Result<(Box<dyn Reader>, Place), ErrorData> {
        let entry = self.entries.get(wanted.name.as_str());
        let entry = entry.ok_or_else(|| fault::not_found("event"))?;
        let reader = (entry.open)(wanted.arguments.take(), caller)?;
        if reader.access().await == Access::Refused {
            return Err(fault::forbidden("no access"));
        }
        let oldest = wanted.max_age_ms.map(|age| oldest((self.now)(), age));
        let place = reader.start(wanted.cursor.as_deref(), oldest);
        Ok((reader, place))
    }

    async fn poll(
        &self,
        params: Option<Value>,
        call: CallContext,
    ) -> Result<JsonObject, ErrorData> {
        let mut wanted: Wanted = read(params)?;
        let (reader, place) = self.open(&mut wanted, call.caller).await?;
        let most = wanted.max_events.map_or(MOST_EVENTS, usize::from);
        let batch = reader.read(place.at, most.min(MOST_EVENTS));
        let events: Vec<JsonObject> = batch.events.into_iter().map(|(one, _)| one).collect();
        Ok(object(json!({
            "events": events,
            "cursor": reader.cursor(batch.next),
            "truncated": place.truncated || batch.start.truncated,
            "hasMore": batch.more,
            "nextPollMs": NEXT_POLL,
        })))
    }

    async fn stream(
        &self,
        params: Option<Value>,
        call: CallContext,
    ) -> Result<JsonObject, ErrorData> {
        let mut wanted: Wanted = read(params)?;
        let (reader, place) = self.open(&mut wanted, call.caller.clone()).await?;
        let full = |_| fault::exhausted("streams", self.most_streams);
        let _place = self.streams.try_acquire().map_err(full)?;
        let heartbeat = stream::heartbeat(wanted.heartbeat_ms);
        stream::run(reader.as_ref(), place, heartbeat, &call).await;
        Ok(object(json!({"_meta": call.notices.meta()})))
    }

    /// Webhooks are a part of their own. The specification refuses a caller without a token before anything
    /// else.
    fn no_webhook(&self, method: &str, params: Option<Value>, caller: &Caller) -> ErrorData {
        match read::<Named>(params) {
            _ if !caller.is_verified() => fault::forbidden("webhooks need authorization"),
            Err(error) => error,
            Ok(_) if method == "events/unsubscribe" => fault::not_found("subscription"),
            Ok(Named { name }) if self.entries.contains_key(name.as_str()) => {
                fault::no_such_delivery("webhook")
            },
            Ok(_) => fault::not_found("event"),
        }
    }
}

impl ExtensionProvider for Events {
    fn identifier(&self) -> &'static str {
        "io.modelcontextprotocol/events"
    }

    fn methods(&self) -> &'static [&'static str] {
        &[
            "events/list",
            "events/poll",
            "events/stream",
            "events/subscribe",
            "events/unsubscribe",
        ]
    }

    fn named(&self, method: &'static str) -> bool {
        method != "events/list"
    }

    fn handle(
        &self,
        method: &'static str,
        params: Option<Value>,
        context: CallContext,
    ) -> Answer<'_, JsonObject> {
        Box::pin(async move {
            match method {
                "events/list" => self.list(params),
                "events/poll" => self.poll(params, context).await,
                "events/stream" => self.stream(params, context).await,
                _ => Err(self.no_webhook(method, params, &context.caller)),
            }
        })
    }
}
