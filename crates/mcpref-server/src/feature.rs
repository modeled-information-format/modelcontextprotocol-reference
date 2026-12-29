//! How a feature joins the program.

use std::pin::Pin;

use clap::{ArgMatches, Command};
use mcpref_core::{Server, ServerBuilder};
use tokio_util::sync::CancellationToken;

use crate::StartError;

/// Something that the server offers, such as tools or an extension.
pub trait Feature: Sync {
    /// Adds the feature's own options to the command line.
    fn options(&self, command: Command) -> Command {
        command
    }

    /// Adds the feature to the server.
    fn add(
        &self,
        options: &ArgMatches,
        builder: ServerBuilder,
    ) -> Result<ServerBuilder, StartError>;
}

/// A transport at work.
pub type Serving<'a> = Pin<Box<dyn Future<Output = Result<(), StartError>> + 'a>>;

/// A way for clients to connect.
pub trait Transport: Sync {
    /// Its command, such as `stdio`.
    fn name(&self) -> &'static str;

    /// What the help says about it.
    fn about(&self) -> &'static str;

    /// Adds the transport's own options to its command.
    fn options(&self, command: Command) -> Command {
        command
    }

    /// Serves until the client leaves or `stop` is cancelled.
    fn serve<'a>(
        &'a self,
        options: &'a ArgMatches,
        server: Server,
        stop: CancellationToken,
    ) -> Serving<'a>;
}
