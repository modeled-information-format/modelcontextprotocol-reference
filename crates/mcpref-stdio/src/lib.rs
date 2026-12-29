//! The standard input and output transport.

use std::borrow::Cow;
use std::io;
use std::pin::Pin;

use mcpref_core::log::Event;
use mcpref_core::{PROTOCOL_VERSION, Server};
use rmcp::ErrorData;
use rmcp::model::{
    ClientJsonRpcMessage, ClientRequest, ConstString, ErrorCode, PingRequestMethod,
    ServerJsonRpcMessage,
};
use rmcp::service::{QuitReason, RoleServer, ServerInitializeError, serve_server_with_ct};
use rmcp::transport::Transport;
use rmcp::transport::async_rw::AsyncRwTransport;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio_util::sync::CancellationToken;

/// Why the connection failed.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum StdioError {
    /// The client sent something that is not MCP, or the connection broke.
    #[error("the connection failed before the first request")]
    Connection,
    /// The server stopped because of a fault.
    #[error("the server stopped because of a fault")]
    Stopped,
}

/// Serves one client over standard input and output, until the input ends or `stop` is cancelled.
/// Calls that are running when the input ends are finished first.
pub async fn serve(server: Server, stop: CancellationToken) -> Result<(), StdioError> {
    serve_on(server, tokio::io::stdin(), tokio::io::stdout(), stop).await
}

/// The same over any two streams.
pub async fn serve_on<R, W>(
    server: Server,
    read: R,
    write: W,
    stop: CancellationToken,
) -> Result<(), StdioError>
where
    R: AsyncRead + Send + Unpin + 'static,
    W: AsyncWrite + Send + Unpin + 'static,
{
    let transport = Current {
        inner: AsyncRwTransport::new(read, write),
        refusal: None,
    };
    let running = match serve_server_with_ct(server, transport, stop).await {
        Ok(running) => running,
        Err(ServerInitializeError::ConnectionClosed(_) | ServerInitializeError::Cancelled) => {
            return Ok(());
        },
        Err(_) => return Err(StdioError::Connection),
    };
    match running.waiting().await {
        Ok(QuitReason::Closed | QuitReason::Cancelled) => Ok(()),
        _ => Err(StdioError::Stopped),
    }
}

type Sending = Pin<Box<dyn Future<Output = Result<(), io::Error>> + Send>>;

/// Refuses the requests of older protocol versions itself. `rmcp` would answer an early `ping`, and
/// would close the connection after an `initialize`, so that the client could not try again.
struct Current<T> {
    inner: T,
    /// A refusal that is being sent. It is kept here because `receive` can be dropped at any time.
    refusal: Option<Sending>,
}

impl<T> Transport<RoleServer> for Current<T>
where
    T: Transport<RoleServer, Error = io::Error>,
{
    type Error = io::Error;

    fn name() -> Cow<'static, str> {
        "stdio".into()
    }

    fn send(
        &mut self,
        message: ServerJsonRpcMessage,
    ) -> impl Future<Output = Result<(), Self::Error>> + Send + 'static {
        self.inner.send(message)
    }

    async fn receive(&mut self) -> Option<ClientJsonRpcMessage> {
        loop {
            if let Some(sending) = &mut self.refusal {
                let sent = sending.await;
                self.refusal = None;
                sent.ok()?;
            }
            let message = self.inner.receive().await?;
            let Some(refusal) = refuse(&message) else {
                return Some(message);
            };
            self.refusal = Some(Box::pin(self.inner.send(refusal)));
        }
    }

    async fn close(&mut self) -> Result<(), Self::Error> {
        self.inner.close().await
    }
}

fn refuse(message: &ClientJsonRpcMessage) -> Option<ServerJsonRpcMessage> {
    let ClientJsonRpcMessage::Request(request) = message else {
        return None;
    };
    let (method, error) = match &request.request {
        ClientRequest::InitializeRequest(old) => (
            "initialize",
            ErrorData::unsupported_protocol_version(
                old.params.protocol_version.clone(),
                &[PROTOCOL_VERSION],
            ),
        ),
        ClientRequest::PingRequest(_) => (
            PingRequestMethod::VALUE,
            ErrorData::new(ErrorCode::METHOD_NOT_FOUND, PingRequestMethod::VALUE, None),
        ),
        _ => return None,
    };
    Event::new("request_refused").method(method).info();
    Some(ServerJsonRpcMessage::error(error, Some(request.id.clone())))
}
