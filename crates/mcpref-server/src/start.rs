//! Starts the server and stops it cleanly.

use std::fs::{File, OpenOptions};
use std::io;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use jiff::Timestamp;
use mcpref_core::audit::AuditLog;
use mcpref_core::log::{self, Event};
use mcpref_core::{Identity, Server, ServerBuilder};
use mcpref_tools::Limits;
use tokio::runtime::Builder;
use tokio_util::sync::CancellationToken;

use crate::cli::Options;
use crate::{StartError, Transport, about, features};

/// How long calls that are still running may take to stop.
const LAST_MOMENT: Duration = Duration::from_secs(1);

/// Runs the server until the client leaves or the system asks it to stop.
pub fn run(transport: &Transport) -> Result<(), StartError> {
    let options = transport.options();
    match &options.log_file {
        Some(path) => log::start(options.log_level, append(path)?, Timestamp::now)?,
        None => log::start(options.log_level, io::stderr(), Timestamp::now)?,
    }
    let server = server(options)?;
    // Two threads at least, so that one tool that blocks cannot stop the clock of the others.
    let threads = std::thread::available_parallelism().map_or(2, |count| count.get().max(2));
    let runtime = Builder::new_multi_thread()
        .worker_threads(threads)
        .enable_all()
        .build()
        .map_err(|source| StartError::Runtime { source })?;
    let result = runtime.block_on(async {
        let stop = CancellationToken::new();
        tokio::spawn(stop_on_signal(stop.clone()));
        Event::new("server_started").method("stdio").info();
        match transport {
            Transport::Stdio(_) => mcpref_stdio::serve(server, stop).await,
        }
    });
    // Standard input cannot be interrupted, so do not wait for it for ever.
    runtime.shutdown_timeout(LAST_MOMENT);
    Event::new("server_stopped").info();
    Ok(result?)
}

fn server(options: &Options) -> Result<Server, StartError> {
    let audit = match (options.allow_writes, &options.audit_file) {
        (false, _) => None,
        (true, None) => return Err(StartError::NoAuditFile),
        (true, Some(path)) => Some(AuditLog::new(append(path)?, Timestamp::now)),
    };
    let version = env!("CARGO_PKG_VERSION");
    let identity = Identity::new(about::NAMESPACE, about::NAME, version, about::DESCRIPTION)?;
    let limits = Limits {
        characters: options.max_result_characters,
        calls: options.max_calls.max(1),
    };
    let tools = features::registry().offer(limits, audit)?;
    Ok(ServerBuilder::new(identity)
        .tools(Arc::new(tools))
        .build()?)
}

fn append(path: &Path) -> Result<File, StartError> {
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|source| StartError::File {
            path: path.to_owned(),
            source,
        })
}

/// In a container this program is process 1, which the system does not stop unless it listens.
async fn stop_on_signal(stop: CancellationToken) {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        if let Ok(mut terminate) = signal(SignalKind::terminate()) {
            tokio::select! {
                _ = terminate.recv() => {}
                _ = tokio::signal::ctrl_c() => {}
            }
            stop.cancel();
            return;
        }
    }
    if tokio::signal::ctrl_c().await.is_ok() {
        stop.cancel();
    }
}
