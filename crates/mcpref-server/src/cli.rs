//! The command line.

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};
use mcpref_tools::Limits;
use tracing::level_filters::LevelFilter;

/// A Model Context Protocol (MCP) server for protocol version 2026-07-28.
#[derive(Debug, Parser)]
#[command(version, disable_help_subcommand = true)]
pub struct Cli {
    /// How clients connect.
    #[command(subcommand)]
    pub transport: Transport,
}

/// How clients connect.
#[derive(Debug, Subcommand)]
#[non_exhaustive]
pub enum Transport {
    /// Serve one client over standard input and output.
    Stdio(Options),
}

impl Transport {
    /// The options, whichever transport was chosen.
    pub const fn options(&self) -> &Options {
        match self {
            Self::Stdio(options) => options,
        }
    }
}

/// What every transport accepts.
#[derive(Debug, Args)]
pub struct Options {
    /// The least serious events to log: off, error, warn, info, or debug.
    #[arg(long, value_name = "LEVEL", default_value = "info", value_parser = level)]
    pub log_level: LevelFilter,
    /// Add the log to this file instead of writing it to standard error.
    #[arg(long, value_name = "PATH")]
    pub log_file: Option<PathBuf>,
    /// Turn on the tools that change something. Needs `--audit-file`.
    #[arg(long)]
    pub allow_writes: bool,
    /// Add a record of every change to this file. It can hold names of clients.
    #[arg(long, value_name = "PATH")]
    pub audit_file: Option<PathBuf>,
    /// The longest result of a tool that only reads, in characters.
    #[arg(long, value_name = "NUMBER", default_value_t = Limits::default().characters)]
    pub max_result_characters: usize,
    /// How many tool calls may run at once.
    #[arg(long, value_name = "NUMBER", default_value_t = Limits::default().calls)]
    pub max_calls: usize,
}

fn level(text: &str) -> Result<LevelFilter, String> {
    match text {
        "off" => Ok(LevelFilter::OFF),
        "error" => Ok(LevelFilter::ERROR),
        "warn" => Ok(LevelFilter::WARN),
        "info" => Ok(LevelFilter::INFO),
        "debug" => Ok(LevelFilter::DEBUG),
        _ => Err("use off, error, warn, info, or debug".to_owned()),
    }
}
