//! What the server answers at each path.

use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::header::{ORIGIN, WWW_AUTHENTICATE};
use axum::http::{HeaderValue, Method, StatusCode};
use axum::middleware::{Next, from_fn, from_fn_with_state};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use mcpref_core::Server;
use mcpref_core::log::Event;
use rmcp::transport::streamable_http_server::session::never::NeverSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};
use tokio_util::sync::CancellationToken;
use tower_http::cors::{AllowHeaders, AllowOrigin, CorsLayer};
use tower_http::timeout::RequestBodyTimeoutLayer;

use crate::{Origin, Settings};

/// The path of the protocol.
const ENDPOINT: &str = "/mcp";

/// How long a client may take to send the next part of a request.
const LONGEST_PAUSE: Duration = Duration::from_secs(30);

/// All paths. `stopping` is cancelled when the server is about to stop, and `ended` when nothing may go on.
pub fn routes(
    server: Server,
    settings: &Settings,
    stopping: CancellationToken,
    ended: CancellationToken,
) -> Router {
    let origins: Arc<[Origin]> = settings.origins.clone().into();
    let config = StreamableHttpServerConfig::default()
        .with_legacy_session_mode(false)
        .with_stateless_protocol_metadata_required(true)
        .with_json_response(true)
        .with_allowed_hosts(settings.allowed_hosts())
        .with_cancellation_token(ended);
    let service = StreamableHttpService::new(
        move || Ok(server.connection()),
        Arc::new(NeverSessionManager::default()),
        config,
    );
    let ready = move || std::future::ready(readiness(&stopping));
    Router::new()
        .route_service(ENDPOINT, service)
        .layer(from_fn(refuse_old_clients))
        .layer(RequestBodyTimeoutLayer::new(LONGEST_PAUSE))
        .layer(web_pages(Arc::clone(&origins)))
        // Whoever runs the server calls these by its address, so they do not check the host.
        .route("/livez", get(|| std::future::ready(StatusCode::OK)))
        .route("/readyz", get(ready))
        .layer(from_fn_with_state(origins, check_origin))
        .layer(from_fn(log_refusals))
}

fn readiness(stopping: &CancellationToken) -> StatusCode {
    if stopping.is_cancelled() {
        StatusCode::SERVICE_UNAVAILABLE
    } else {
        StatusCode::OK
    }
}

fn is_allowed(origins: &[Origin], header: &HeaderValue) -> bool {
    let origin = header.to_str().ok().and_then(|text| text.parse().ok());
    origin.is_some_and(|origin| origins.contains(&origin))
}

/// Tells a browser which pages may read the answers. `check_origin` has refused every other page already.
fn web_pages(origins: Arc<[Origin]>) -> CorsLayer {
    CorsLayer::new()
        .allow_origin(AllowOrigin::predicate(move |header, _| {
            is_allowed(&origins, header)
        }))
        .allow_methods([Method::POST])
        // The protocol lets a tool name headers of its own.
        .allow_headers(AllowHeaders::mirror_request())
        .expose_headers([WWW_AUTHENTICATE])
}

/// Refuses a request from a web page that is not allowed, whatever it asks for. The check in `rmcp` stays off,
/// because it covers only the path of the protocol.
async fn check_origin(
    State(origins): State<Arc<[Origin]>>,
    request: Request,
    next: Next,
) -> Response {
    let mut sent = request.headers().get_all(ORIGIN).iter();
    if sent.all(|header| is_allowed(&origins, header)) {
        next.run(request).await
    } else {
        (StatusCode::FORBIDDEN, "this origin is not allowed").into_response()
    }
}

/// Gives the refusal of `initialize` the status that the specification asks for. `rmcp` sends it with 200.
/// Every other request that gets this far names its method in a header, or was refused for that.
async fn refuse_old_clients(request: Request, next: Next) -> Response {
    let method = request.headers().get("mcp-method");
    let is_old = method.is_none_or(|method| method == "initialize");
    let mut response = next.run(request).await;
    if is_old && response.status() == StatusCode::OK {
        *response.status_mut() = StatusCode::BAD_REQUEST;
    }
    response
}

/// Logs each refusal. Most never reach the server behind it, so nothing else would show them.
async fn log_refusals(request: Request, next: Next) -> Response {
    let response = next.run(request).await;
    let status = response.status();
    if status.is_client_error() || status.is_server_error() {
        Event::new("http_refused").status(status.as_u16()).info();
    }
    response
}
