//! Joins the tools to the program.

use std::path::PathBuf;
use std::sync::Arc;

use clap::builder::RangedU64ValueParser;
use clap::{ArgMatches, Args, Command, FromArgMatches};
use jiff::Timestamp;
use mcpref_core::ServerBuilder;
use mcpref_core::audit::AuditLog;
use mcpref_tools::{Limits, Registry};

use super::TOOLS;
use crate::start::append;
use crate::{Feature, StartError};

/// The tools.
pub struct Tools;

#[derive(Args)]
struct ToolOptions {
    /// Turn on the tools that change something. Needs `--audit-file`.
    #[arg(long)]
    allow_writes: bool,
    /// Add a record of every change to this file. It can hold names of clients.
    #[arg(long, value_name = "PATH")]
    audit_file: Option<PathBuf>,
    /// The longest result of a tool that only reads, in characters.
    #[arg(long, value_name = "NUMBER", default_value_t = Limits::default().characters)]
    max_result_characters: usize,
    /// How many tool calls may run at once, at least 1.
    #[arg(
        long,
        value_name = "NUMBER",
        default_value_t = Limits::default().calls,
        value_parser = RangedU64ValueParser::<usize>::new().range(1..),
    )]
    max_calls: usize,
}

impl Feature for Tools {
    fn options(&self, command: Command) -> Command {
        ToolOptions::augment_args(command)
    }

    fn add(
        &self,
        options: &ArgMatches,
        builder: ServerBuilder,
    ) -> Result<ServerBuilder, StartError> {
        let options = ToolOptions::from_arg_matches(options).map_err(StartError::parts)?;
        let audit = match (options.allow_writes, &options.audit_file) {
            (false, _) => None,
            (true, None) => return Err(StartError::NoAuditFile),
            (true, Some(path)) => Some(AuditLog::new(append(path)?, Timestamp::now)),
        };
        let limits = Limits {
            characters: options.max_result_characters,
            calls: options.max_calls,
        };
        let tools = registry().offer(limits, audit).map_err(StartError::parts)?;
        Ok(builder.tools(Arc::new(tools)))
    }
}

/// Every tool that is built in, on or off.
pub fn registry() -> Registry {
    let mut registry = Registry::new();
    for register in TOOLS {
        register(&mut registry);
    }
    registry
}
