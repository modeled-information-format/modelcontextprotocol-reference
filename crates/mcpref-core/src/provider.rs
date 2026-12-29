//! What a feature implements to join the server.

use std::pin::Pin;

use rmcp::ErrorData;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, JsonObject, ReadResourceRequestParams,
    ReadResourceResponse, Resource, ResourceTemplate, Tool,
};
use serde_json::Value;

use crate::CallContext;

/// An answer that is ready later.
pub type Answer<'a, T> = Pin<Box<dyn Future<Output = Result<T, ErrorData>> + Send + 'a>>;

/// Offers tools: `tools/list` and `tools/call`.
pub trait ToolProvider: Send + Sync {
    /// Every tool that is on. The server sorts them by name.
    fn tools(&self) -> Vec<Tool>;

    /// Runs one tool.
    fn call(
        &self,
        request: CallToolRequestParams,
        context: CallContext,
    ) -> Answer<'_, CallToolResponse>;
}

/// Offers resources: `resources/list`, `resources/templates/list`, and `resources/read`. A server can
/// have several of these, and each owns its own URIs.
pub trait ResourceProvider: Send + Sync {
    /// Every resource that a client can find in the list. The server sorts them by URI.
    fn resources(&self) -> Vec<Resource>;

    /// Every template. The server sorts them too.
    fn templates(&self) -> Vec<ResourceTemplate> {
        Vec::new()
    }

    /// Whether this provider answers for a URI, listed or not.
    fn owns(&self, uri: &str) -> bool;

    /// Reads a resource. The server asks only for a URI that this provider owns.
    fn read(
        &self,
        request: ReadResourceRequestParams,
        context: CallContext,
    ) -> Answer<'_, ReadResourceResponse>;
}

/// Offers an extension that `rmcp` does not know.
pub trait ExtensionProvider: Send + Sync {
    /// The identifier, such as `io.modelcontextprotocol/events`.
    fn identifier(&self) -> &'static str;

    /// The settings that `server/discover` shows for it.
    fn settings(&self) -> JsonObject {
        JsonObject::new()
    }

    /// The methods it answers.
    fn methods(&self) -> &'static [&'static str];

    /// Answers one of [`Self::methods`]. The result has to be a JSON object.
    fn handle(
        &self,
        method: &'static str,
        params: Option<Value>,
        context: CallContext,
    ) -> Answer<'_, JsonObject>;
}
