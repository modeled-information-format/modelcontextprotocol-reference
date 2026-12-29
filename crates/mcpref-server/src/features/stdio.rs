//! Joins the standard input and output transport to the program.

use clap::ArgMatches;
use mcpref_core::Server;
use tokio_util::sync::CancellationToken;

use crate::{Serving, StartError, Transport};

/// The transport.
pub struct Stdio;

impl Transport for Stdio {
    fn name(&self) -> &'static str {
        "stdio"
    }

    fn about(&self) -> &'static str {
        "Serve one client over standard input and output"
    }

    fn serve<'a>(
        &'a self,
        _: &'a ArgMatches,
        server: Server,
        stop: CancellationToken,
    ) -> Serving<'a> {
        Box::pin(async {
            mcpref_stdio::serve(server, stop)
                .await
                .map_err(StartError::connection)
        })
    }
}
