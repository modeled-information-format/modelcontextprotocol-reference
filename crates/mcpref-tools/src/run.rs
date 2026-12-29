//! Runs a call, and keeps one that goes wrong from hurting the others.

use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::pin::Pin;
use std::sync::{Arc, OnceLock};
use std::time::Instant;

use mcpref_core::audit::{AuditLog, Change};
use mcpref_core::log::{Event, Outcome};
use mcpref_core::{Answer, CallContext, ToolProvider, UserInput};
use rmcp::ErrorData;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, JsonObject, Tool,
};
use tokio::runtime::Handle;
use tokio::sync::{OwnedSemaphorePermit, Semaphore, oneshot};
use tokio::task::{JoinHandle, spawn_blocking};

use crate::ToolError;
use crate::input::names;
use crate::registry::Entry;

const FAULT: &str = "the tool failed; this is a fault in the server";

/// A tool at work.
pub type Work = Pin<Box<dyn Future<Output = Result<CallToolResult, ToolError>> + Send>>;

/// How much the tools may use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// The longest result or error of a tool that only reads, in characters. It also holds for the
    /// error when a call is refused. An error of under about 70 characters is always kept, because the text
    /// that would replace it is as long.
    pub characters: usize,
    /// How many calls may run at once, up to [`Limits::MOST_CALLS`].
    /// 0 counts as 1, because a server that runs no calls would say for ever that it is busy.
    pub calls: usize,
}

impl Limits {
    /// The most calls that can run at once. Each has a thread of its own, and the runtime has 512 of
    /// those, which the input and output need too.
    pub const MOST_CALLS: u16 = 256;
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            characters: 25_000,
            calls: 32,
        }
    }
}

/// The tools, ready for calls.
pub struct Tools {
    entries: BTreeMap<&'static str, Entry>,
    limits: Limits,
    places: Arc<Semaphore>,
    audit: Option<AuditLog>,
}

impl Tools {
    pub(crate) fn new(entries: Vec<Entry>, limits: Limits, audit: Option<AuditLog>) -> Self {
        let on = entries
            .into_iter()
            .filter(|entry| audit.is_some() || !entry.writes);
        Self {
            entries: on.map(|entry| (entry.name, entry)).collect(),
            limits,
            places: Arc::new(Semaphore::new(
                limits.calls.clamp(1, usize::from(Limits::MOST_CALLS)),
            )),
            audit,
        }
    }

    async fn run(
        &self,
        entry: &Entry,
        arguments: JsonObject,
        context: CallContext,
    ) -> (Outcome, Result<CallToolResult, ToolError>) {
        let cancelled = context.cancelled.clone();
        let input = context.input.clone();
        let mut task = match self.admit(entry, arguments, &context) {
            Ok(running) => running.start(context),
            Err((outcome, error)) => return (outcome, Err(self.shorten(error))),
        };
        // In this order, so that work which has ended is never reported as stopped.
        let (outcome, message) = tokio::select! {
            biased;
            ended = &mut task.handle => match ended {
                Ok(Ok(result)) => return self.measure(entry, result, &input),
                Ok(Err(error)) if error.is_waiting() => return (outcome(&error, &input), Err(error)),
                // The message of a tool that writes may say what was already changed.
                Ok(Err(error)) if entry.writes => return (Outcome::Error, Err(error)),
                Ok(Err(error)) => return (Outcome::Error, Err(self.shorten(error))),
                Err(_) => (Outcome::Panicked, FAULT),
            },
            () = cancelled.cancelled() => (Outcome::Cancelled, "the call was cancelled"),
            () = tokio::time::sleep(entry.time_limit) => (Outcome::TimedOut, "the tool took too long"),
        };
        task.stop(outcome);
        let next = if entry.writes {
            "; the change may have been made, so check before you try again"
        } else if outcome == Outcome::TimedOut {
            "; ask for less"
        } else {
            ""
        };
        (outcome, Err(ToolError::new(format!("{message}{next}"))))
    }

    /// Everything that has to be true before the work starts.
    fn admit(
        &self,
        entry: &Entry,
        arguments: JsonObject,
        context: &CallContext,
    ) -> Result<Running, (Outcome, ToolError)> {
        let refused = |message: String| (Outcome::Refused, ToolError::new(message));
        let place = Arc::clone(&self.places)
            .try_acquire_owned()
            .map_err(|_| refused("the server is busy; try again in a moment".to_owned()))?;
        // The tool's author wrote a part of this too. A panic here would skip the event for the call.
        let ready = catch_unwind(AssertUnwindSafe(|| (entry.start)(arguments)))
            .map_err(|_| (Outcome::Panicked, ToolError::new(FAULT)))?
            .map_err(|error| (Outcome::Refused, error))?;
        let change = match (&self.audit, &ready.target) {
            (_, None) => None,
            (None, Some(_)) => return Err(refused("this tool is off".to_owned())),
            (Some(audit), Some(target)) => Some(
                audit
                    .begin(context.number, &context.caller, entry.name, target)
                    .map_err(|error| refused(error.to_string()))?,
            ),
        };
        let stopped = Arc::new(OnceLock::new());
        let guard = Guard {
            change,
            ended: None,
            stopped: Arc::clone(&stopped),
            _place: place,
        };
        Ok(Running {
            work: ready.work,
            guard,
            stopped,
        })
    }

    /// An error counts towards the limit too: it can hold the client's own text, or the answer of
    /// another system.
    fn shorten(&self, error: ToolError) -> ToolError {
        let length = error.to_string().chars().count();
        let limit = self.limits.characters;
        let instead = format!(
            "the call failed, and the message has {length} characters where the limit is {limit}"
        );
        // With a very low limit, the server's own short advice is worth more than this.
        if length <= limit || length <= instead.len() {
            return error;
        }
        ToolError::new(instead)
    }

    /// Refuses a result that is too long. A tool that writes has already made its change, so its
    /// result is never refused: the client would try again. Nor is one that the user gave answers for.
    fn measure(
        &self,
        entry: &Entry,
        result: CallToolResult,
        input: &UserInput,
    ) -> (Outcome, Result<CallToolResult, ToolError>) {
        let limit = self.limits.characters;
        let shown: usize = result.content.iter().map(length).sum();
        // The text is often a copy of the structured part, so the longer one counts.
        let data = result.structured_content.as_ref();
        let length = shown.max(data.map_or(0, |data| data.to_string().chars().count()));
        if entry.writes || input.was_answered() || length <= limit {
            return (Outcome::Ok, Ok(result));
        }
        let takes = names(&entry.shown.input_schema);
        let how = if takes.is_empty() {
            "this tool has no arguments that ask for less".to_owned()
        } else {
            format!("ask for less with its arguments: {takes}")
        };
        let message = format!("the result has {length} characters and the limit is {limit}; {how}");
        (Outcome::Error, Err(ToolError::new(message)))
    }
}

/// How a call ended that gave this error. A tool may go on without an answer, so a question that waits does
/// not make every error a question.
fn outcome(error: &ToolError, input: &UserInput) -> Outcome {
    if !error.is_waiting() || !input.is_waiting() {
        return Outcome::Error;
    }
    // A client that cannot show the question is refused, so nobody was asked.
    let question = input.respond::<CallToolResponse>();
    question.map_or(Outcome::Refused, |_| Outcome::InputRequired)
}

fn length(block: &ContentBlock) -> usize {
    block.as_text().map_or_else(
        || serde_json::to_string(block).map_or(usize::MAX, |json| json.len()),
        |text| text.text.chars().count(),
    )
}

impl ToolProvider for Tools {
    fn tools(&self) -> Vec<Tool> {
        self.entries
            .values()
            .map(|entry| entry.shown.clone())
            .collect()
    }

    fn call(
        &self,
        request: CallToolRequestParams,
        context: CallContext,
    ) -> Answer<'_, CallToolResponse> {
        Box::pin(async move {
            let Some(entry) = self.entries.get(request.name.as_ref()) else {
                let error = ToolError::new(format!("unknown tool: {}", request.name));
                return Err(ErrorData::invalid_params(
                    self.shorten(error).to_string(),
                    None,
                ));
            };
            let started = Instant::now();
            let number = context.number;
            let input = context.input.clone();
            let arguments = request.arguments.unwrap_or_default();
            let (outcome, result) = self.run(entry, arguments, context).await;
            Event::new("tool_finished")
                .request(number)
                .subject(entry.name)
                .outcome(outcome)
                .took(started.elapsed())
                .info();
            if matches!(&result, Err(error) if error.is_waiting() && input.is_waiting()) {
                return input.respond();
            }
            let result = result.unwrap_or_else(|error| {
                CallToolResult::error(vec![ContentBlock::text(error.to_string())])
            });
            Ok(result.into())
        })
    }
}

/// A call that was let in and has not started.
struct Running {
    work: Box<dyn FnOnce(CallContext) -> Work + Send>,
    guard: Guard,
    stopped: Arc<OnceLock<Outcome>>,
}

impl Running {
    /// Starts the work on a thread of its own, so that a tool that blocks holds up only itself. The
    /// time limits, the other calls, and the signal to stop need the threads of the runtime.
    fn start(self, context: CallContext) -> Task {
        let Self {
            work,
            mut guard,
            stopped,
        } = self;
        let (wanted, unwanted) = oneshot::channel::<()>();
        let runtime = Handle::current();
        let input = context.input.clone();
        let handle = spawn_blocking(move || {
            let result = runtime.block_on(async move {
                tokio::select! {
                    biased;
                    _ = unwanted => None,
                    result = work(context) => Some(result),
                }
            });
            guard.ended = result.as_ref().map(|result| match result {
                Ok(_) => Outcome::Ok,
                Err(error) => outcome(error, &input),
            });
            drop(guard);
            result.unwrap_or_else(|| Err(ToolError::new("the call was stopped")))
        });
        Task {
            handle,
            stopped,
            _wanted: wanted,
        }
    }
}

struct Task {
    handle: JoinHandle<Result<CallToolResult, ToolError>>,
    stopped: Arc<OnceLock<Outcome>>,
    /// The work stops when this is dropped, so it does not outlive the request that asked for it.
    _wanted: oneshot::Sender<()>,
}

impl Task {
    fn stop(self, why: Outcome) {
        let _ = self.stopped.set(why);
    }
}

/// Lives as long as the work itself. A tool that blocks cannot be stopped, so it keeps its place in
/// the limit until it ends, and only then is its outcome recorded.
struct Guard {
    change: Option<Change>,
    ended: Option<Outcome>,
    stopped: Arc<OnceLock<Outcome>>,
    _place: OwnedSemaphorePermit,
}

impl Drop for Guard {
    fn drop(&mut self) {
        let panicked = std::thread::panicking().then_some(Outcome::Panicked);
        let outcome = self
            .ended
            .or(panicked)
            .or_else(|| self.stopped.get().copied());
        if let Some(change) = self.change.take() {
            change.finish(outcome.unwrap_or(Outcome::Aborted));
        }
    }
}
