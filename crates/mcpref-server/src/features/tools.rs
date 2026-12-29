//! Joins the tools to the program.

use std::fs::OpenOptions;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use clap::builder::RangedU64ValueParser;
use clap::{ArgMatches, Args, Command, FromArgMatches};
use jiff::Timestamp;
use mcpref_core::ServerBuilder;
use mcpref_core::audit::AuditLog;
use mcpref_tools::{Limits, Registry};

use super::TOOLS;
use crate::cli::LogOptions;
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
    #[arg(long, value_name = "PATH", requires = "allow_writes")]
    audit_file: Option<PathBuf>,
    /// The longest result or error of a tool that only reads, and the longest error when a call is
    /// refused, in characters. At least 1.
    #[arg(
        long,
        value_name = "NUMBER",
        default_value_t = Limits::default().characters,
        value_parser = RangedU64ValueParser::<usize>::new().range(1..),
    )]
    max_result_characters: usize,
    /// How many tool calls may run at once, from 1 to 256.
    #[arg(
        long,
        value_name = "NUMBER",
        default_value_t = Limits::default().calls,
        value_parser = RangedU64ValueParser::<usize>::new().range(1..=u64::from(Limits::MOST_CALLS)),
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
        let logs = LogOptions::from_arg_matches(options).map_err(StartError::parts)?;
        let options = ToolOptions::from_arg_matches(options).map_err(StartError::parts)?;
        let audit = match (options.allow_writes, &options.audit_file) {
            (false, _) => None,
            (true, None) => return Err(StartError::NoAuditFile),
            (true, Some(path)) => {
                let file = append(path, private())?;
                // The log may be read by more people, and may be deleted sooner.
                if logs.log_file.is_some_and(|log| is_same_file(&log, path)) {
                    return Err(StartError::SameFile { path: path.clone() });
                }
                Some(AuditLog::new(file, Timestamp::now))
            },
        };
        let limits = Limits {
            characters: options.max_result_characters,
            calls: options.max_calls,
        };
        let tools = registry().offer(limits, audit).map_err(StartError::parts)?;
        Ok(builder.tools(Arc::new(tools)))
    }
}

/// Makes a file that only the user who runs the program can read.
#[cfg(unix)]
fn private() -> OpenOptions {
    let mut options = OpenOptions::new();
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options
}

/// On Windows, the folder decides who can read a file.
#[cfg(not(unix))]
fn private() -> OpenOptions {
    OpenOptions::new()
}

/// Whether two paths lead to one file. Both have to exist.
fn is_same_file(one: &Path, other: &Path) -> bool {
    let place = |path: &Path| path.canonicalize().ok().filter(|path| path.is_file());
    place(one).is_some_and(|one| place(other) == Some(one))
}

/// Every tool that is built in, on or off.
pub fn registry() -> Registry {
    let mut registry = Registry::new();
    for register in TOOLS {
        register(&mut registry);
    }
    registry
}
