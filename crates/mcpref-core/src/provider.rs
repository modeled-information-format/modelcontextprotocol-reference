//! What a feature implements to join the server.

use std::pin::Pin;

use rmcp::ErrorData;
use rmcp::model::{CallToolRequestParams, CallToolResponse, JsonObject, Tool};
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
