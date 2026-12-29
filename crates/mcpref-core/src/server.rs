//! Joins the providers into one server and passes each request to the right one.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use rmcp::ErrorData;
use rmcp::handler::server::ServerHandler;
use rmcp::model::{
    CacheScope, CallToolRequestMethod, CallToolRequestParams, CallToolResponse,
    CompleteRequestMethod, CompleteRequestParams, CompleteResult, ConstString, CustomRequest,
    CustomResult, DiscoverRequestMethod, DiscoverResult, ErrorCode, GetPromptRequestMethod,
    GetPromptRequestParams, GetPromptResponse, Implementation, InitializeRequestParams,
    InitializeResult, ListPromptsRequestMethod, ListPromptsResult,
    ListResourceTemplatesRequestMethod, ListResourceTemplatesResult, ListResourcesRequestMethod,
    ListResourcesResult, ListToolsRequestMethod, ListToolsResult, PaginatedRequestParams,
    ProtocolVersion, ReadResourceRequestMethod, ReadResourceRequestParams, ReadResourceResponse,
    ServerCapabilities, ServerConfig,
};
use rmcp::service::{RequestContext, RoleServer};
use serde_json::Value;

use crate::log::{Event, Outcome};
use crate::{
    BuildError, CallContext, ExtensionProvider, Identity, PROTOCOL_VERSION, ToolProvider, page,
};

/// How many items one page of a list holds.
const PAGE_SIZE: usize = 100;

/// How long a client may keep a list: five minutes. The lists do not change while the server runs.
const FRESH_FOR_MS: u64 = 300_000;

/// The start of every method name that the specification or `rmcp` answers itself. An extension that
/// claimed one would never be asked.
const TAKEN: [&str; 15] = [
    "completion/",
    "elicitation/",
    "initialize",
    "logging/",
    "notifications/",
    "ping",
    "prompts/",
    "resources/",
    "roots/",
    "sampling/",
    "server/",
    "skills/",
    "subscriptions/",
    "tasks/",
    "tools/",
];

/// Collects the parts of a server.
pub struct ServerBuilder {
    identity: Identity,
    instructions: Option<String>,
    tools: Option<Arc<dyn ToolProvider>>,
    extensions: Vec<Arc<dyn ExtensionProvider>>,
    error: Option<BuildError>,
}

impl ServerBuilder {
    /// Starts a server that offers nothing yet.
    #[must_use]
    pub const fn new(identity: Identity) -> Self {
        Self {
            identity,
            instructions: None,
            tools: None,
            extensions: Vec::new(),
            error: None,
        }
    }

    /// Adds a text that tells a model how to use the server.
    #[must_use]
    pub fn instructions(mut self, text: impl Into<String>) -> Self {
        self.instructions = Some(text.into());
        self
    }

    /// Adds the tools.
    #[must_use]
    pub fn tools(mut self, provider: Arc<dyn ToolProvider>) -> Self {
        if self.tools.replace(provider).is_some() {
            self.error.get_or_insert(BuildError::ToolsTwice);
        }
        self
    }

    /// Adds an extension.
    #[must_use]
    pub fn extension(mut self, provider: Arc<dyn ExtensionProvider>) -> Self {
        self.extensions.push(provider);
        self
    }

    /// Checks that the parts fit together.
    pub fn build(self) -> Result<Server, BuildError> {
        if let Some(error) = self.error {
            return Err(error);
        }
        let mut declared = BTreeMap::new();
        let mut methods = BTreeMap::new();
        for provider in self.extensions {
            let identifier = provider.identifier();
            if declared
                .insert(identifier.to_owned(), provider.settings())
                .is_some()
            {
                return Err(BuildError::ExtensionTwice { identifier });
            }
            claim(&mut methods, &provider)?;
        }
        let mut capabilities = ServerCapabilities::default();
        if self.tools.is_some() {
            capabilities.tools = Some(rmcp::model::ToolsCapability::default());
        }
        if !declared.is_empty() {
            capabilities.extensions = Some(declared.into_iter().collect());
        }
        let about = Implementation::new(self.identity.name(), self.identity.version())
            .with_description(self.identity.description());
        let mut config = ServerConfig::new(capabilities)
            .with_server_info(about)
            .with_protocol_version(PROTOCOL_VERSION);
        config.instructions = self.instructions;
        Ok(Server(Arc::new(Parts {
            config,
            tools: self.tools,
            methods,
            count: AtomicU64::new(0),
        })))
    }
}

type Methods = BTreeMap<&'static str, Arc<dyn ExtensionProvider>>;

/// Gives each of an extension's methods to it, unless the method already has an owner.
fn claim(methods: &mut Methods, provider: &Arc<dyn ExtensionProvider>) -> Result<(), BuildError> {
    for method in provider.methods().iter().copied() {
        let taken = TAKEN
            .iter()
            .any(|taken| method == *taken || (taken.ends_with('/') && method.starts_with(taken)));
        if taken || methods.insert(method, Arc::clone(provider)).is_some() {
            return Err(BuildError::MethodTaken {
                identifier: provider.identifier(),
                method,
            });
        }
    }
    Ok(())
}

struct Parts {
    config: ServerConfig,
    tools: Option<Arc<dyn ToolProvider>>,
    methods: Methods,
    count: AtomicU64,
}

/// A server that is ready for a transport. A copy shares everything with the original.
#[derive(Clone)]
pub struct Server(Arc<Parts>);

impl Server {
    /// Runs one request and logs how it ended.
    async fn answer<T, F>(
        &self,
        method: &'static str,
        request: RequestContext<RoleServer>,
        work: impl FnOnce(CallContext) -> F,
    ) -> Result<T, ErrorData>
    where
        F: Future<Output = Result<T, ErrorData>>,
    {
        let number = self.0.count.fetch_add(1, Ordering::Relaxed).wrapping_add(1);
        let started = Instant::now();
        let result = work(CallContext::new(number, request)).await;
        let outcome = if result.is_ok() {
            Outcome::Ok
        } else {
            Outcome::Error
        };
        Event::new("request_finished")
            .request(number)
            .method(method)
            .outcome(outcome)
            .took(started.elapsed())
            .info();
        result
    }

    /// Refuses a method that no provider covers.
    async fn missing<M: ConstString, T>(
        &self,
        request: RequestContext<RoleServer>,
    ) -> Result<T, ErrorData> {
        self.answer(M::VALUE, request, |_| async {
            Err(ErrorData::method_not_found::<M>())
        })
        .await
    }
}

impl ServerHandler for Server {
    fn get_info(&self) -> ServerConfig {
        self.0.config.clone()
    }

    fn supported_protocol_versions(&self) -> Cow<'static, [ProtocolVersion]> {
        const SUPPORTED: &[ProtocolVersion] = &[PROTOCOL_VERSION];
        Cow::Borrowed(SUPPORTED)
    }

    /// Older clients open with `initialize`, which revision 2026-07-28 does not have.
    fn initialize(
        &self,
        request: InitializeRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<InitializeResult, ErrorData>> + Send + '_ {
        let version = request.protocol_version;
        Event::new("request_refused").method("initialize").info();
        std::future::ready(Err(ErrorData::unsupported_protocol_version(
            version,
            &[PROTOCOL_VERSION],
        )))
    }

    async fn discover(
        &self,
        context: RequestContext<RoleServer>,
    ) -> Result<DiscoverResult, ErrorData> {
        self.answer(DiscoverRequestMethod::VALUE, context, |_| async {
            let mut result =
                DiscoverResult::from_server_info(vec![PROTOCOL_VERSION], self.get_info());
            result.ttl_ms = FRESH_FOR_MS;
            result.cache_scope = CacheScope::Private;
            Ok(result)
        })
        .await
    }

    async fn list_tools(
        &self,
        request: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        let Some(provider) = &self.0.tools else {
            return self.missing::<ListToolsRequestMethod, _>(context).await;
        };
        self.answer(ListToolsRequestMethod::VALUE, context, |_| async {
            let mut tools = provider.tools();
            tools.sort_by(|a, b| a.name.cmp(&b.name));
            let cursor = request.and_then(|request| request.cursor);
            let page = page(tools, cursor.as_deref(), PAGE_SIZE)?;
            let mut result = ListToolsResult::with_all_items(page.items);
            result.next_cursor = page.next;
            result.ttl_ms = Some(FRESH_FOR_MS);
            result.cache_scope = Some(CacheScope::Private);
            Ok(result)
        })
        .await
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let Some(provider) = &self.0.tools else {
            return self.missing::<CallToolRequestMethod, _>(context).await;
        };
        self.answer(CallToolRequestMethod::VALUE, context, |call| {
            provider.call(request, call)
        })
        .await
    }

    async fn on_custom_request(
        &self,
        request: CustomRequest,
        context: RequestContext<RoleServer>,
    ) -> Result<CustomResult, ErrorData> {
        let Some((method, provider)) = self.0.methods.get_key_value(request.method.as_str()) else {
            return self
                .answer("unknown", context, |_| async {
                    Err(ErrorData::new(
                        ErrorCode::METHOD_NOT_FOUND,
                        request.method,
                        None,
                    ))
                })
                .await;
        };
        self.answer(method, context, |call| async {
            let mut result = provider.handle(method, request.params, call).await?;
            result
                .entry("resultType")
                .or_insert_with(|| Value::from("complete"));
            Ok(CustomResult::new(Value::Object(result)))
        })
        .await
    }

    async fn complete(
        &self,
        _request: CompleteRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CompleteResult, ErrorData> {
        self.missing::<CompleteRequestMethod, _>(context).await
    }

    async fn get_prompt(
        &self,
        _request: GetPromptRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<GetPromptResponse, ErrorData> {
        self.missing::<GetPromptRequestMethod, _>(context).await
    }

    async fn list_prompts(
        &self,
        _request: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> Result<ListPromptsResult, ErrorData> {
        self.missing::<ListPromptsRequestMethod, _>(context).await
    }

    async fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, ErrorData> {
        self.missing::<ListResourcesRequestMethod, _>(context).await
    }

    async fn list_resource_templates(
        &self,
        _request: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> Result<ListResourceTemplatesResult, ErrorData> {
        self.missing::<ListResourceTemplatesRequestMethod, _>(context)
            .await
    }

    async fn read_resource(
        &self,
        _request: ReadResourceRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, ErrorData> {
        self.missing::<ReadResourceRequestMethod, _>(context).await
    }
}
