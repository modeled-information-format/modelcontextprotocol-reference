//! What a provider knows about the request it answers.

use rmcp::model::{ClientCapabilities, Extensions, ProgressNotificationParam, ProgressToken};
use rmcp::service::{Peer, RequestContext, RoleServer};
use tokio_util::sync::CancellationToken;

use crate::{Background, UserInput};

/// Who made a request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caller {
    name: String,
    verified: bool,
}

impl Caller {
    /// A caller whose token was checked. A transport keeps this beside the request, and [`crate::Server::with_callers`] says
    /// where.
    pub fn verified(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            verified: true,
        }
    }

    /// A caller that only says who it is.
    pub fn claimed(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            verified: false,
        }
    }

    /// The name. Trust it only when [`Self::is_verified`] is true.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Whether a token proved the name.
    pub const fn is_verified(&self) -> bool {
        self.verified
    }
}

/// Reports how far a call has come, when the client asked for that.
#[derive(Debug, Clone, Default)]
pub struct Progress {
    to: Option<(Peer<RoleServer>, ProgressToken)>,
}

impl Progress {
    /// Sends one report. `done` has to grow with each one. A failed report is dropped, because it
    /// must not stop the work.
    pub async fn report(&self, done: f64, total: Option<f64>) {
        if let Some((peer, token)) = &self.to {
            let mut report = ProgressNotificationParam::new(token.clone(), done);
            report.total = total;
            let _ = peer.notify_progress(report).await;
        }
    }
}

/// What a provider knows about the request it answers. It never holds the caller's token.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct CallContext {
    /// This server's own number for the request. The client chooses the request's ID, so that ID is
    /// never logged.
    pub number: u64,
    /// Who made the request.
    pub caller: Caller,
    /// Is cancelled when the client gives up.
    pub cancelled: CancellationToken,
    /// Reports progress.
    pub progress: Progress,
    /// What the client says it can do.
    pub capabilities: ClientCapabilities,
    /// Asks the user.
    pub input: UserInput,
    /// Runs work that goes on after the call.
    pub background: Background,
}

impl CallContext {
    /// A context for a test, with no client behind it.
    pub fn detached(number: u64, caller: Caller) -> Self {
        Self {
            number,
            caller,
            cancelled: CancellationToken::new(),
            progress: Progress::default(),
            capabilities: ClientCapabilities::default(),
            input: UserInput::default(),
            background: Background::default(),
        }
    }

    pub(crate) fn new(
        number: u64,
        request: RequestContext<RoleServer>,
        verified: fn(&Extensions) -> Option<Caller>,
    ) -> Self {
        let caller = verified(&request.extensions).unwrap_or_else(|| {
            Caller::claimed(
                request
                    .client_info()
                    .map_or_else(String::new, |client| client.name),
            )
        });
        let token = request.meta.get_progress_token();
        Self {
            number,
            caller,
            capabilities: request.client_capabilities().unwrap_or_default(),
            cancelled: request.ct,
            input: UserInput::default(),
            background: Background::default(),
            progress: Progress {
                to: token.map(|token| (request.peer, token)),
            },
        }
    }
}
