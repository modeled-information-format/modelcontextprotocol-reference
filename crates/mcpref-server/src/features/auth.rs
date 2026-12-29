//! Joins the token checks to the HTTP transport.

use std::path::PathBuf;
use std::sync::Arc;

use clap::{ArgMatches, Args, Command, FromArgMatches};
use mcpref_auth::{Https, Issuer, Scope, Tokens};
use mcpref_http::Settings;

use crate::StartError;

#[derive(Args)]
struct AuthOptions {
    /// Let in only callers with a token from this authorization server, such as `https://login.example.com`.
    /// Repeat it for more. Needs --public-url, because tokens are made for that address.
    #[arg(long, value_name = "URL", requires = "public_url")]
    issuer: Vec<Issuer>,
    /// The name of this server in tokens, if it is not the public address.
    #[arg(long, value_name = "TEXT", requires = "issuer")]
    audience: Option<String>,
    /// The scope that every request needs. Without this, any token for this server is enough.
    #[arg(long, value_name = "SCOPE", requires = "issuer")]
    scope: Option<Scope>,
    /// The scope that tools that change something need. It includes the other one.
    #[arg(
        long,
        value_name = "SCOPE",
        requires = "issuer",
        default_value = "mcp:write"
    )]
    write_scope: Scope,
    /// Also trust the certificate authorities in this PEM file, for an issuer inside a company.
    #[arg(long, value_name = "PATH", requires = "issuer")]
    ca_file: Option<PathBuf>,
}

/// Adds the options to those of the transport.
pub fn options(command: Command) -> Command {
    AuthOptions::augment_args(command)
}

/// Turns authorization on if there is an issuer.
pub fn guarded(mut settings: Settings, options: &ArgMatches) -> Result<Settings, StartError> {
    let options = AuthOptions::from_arg_matches(options).map_err(StartError::parts)?;
    let address = settings.public_url.clone();
    let Some(address) = address.filter(|_| !options.issuer.is_empty()) else {
        return Ok(settings);
    };
    let more = options.ca_file.as_ref();
    let more = more
        .map(|path| std::fs::read(path).map_err(|error| StartError::certificates(path, &error)));
    let more = more.transpose()?;
    let https = Https::new(more.as_deref())
        .map_err(|error| StartError::certificates(&options.ca_file.unwrap_or_default(), &error))?;
    let rules = mcpref_auth::Settings {
        issuers: options.issuer,
        address,
        audience: options.audience,
        scope: options.scope,
        write_scope: options.write_scope,
    };
    settings.guard = Some(Arc::new(Tokens::new(rules, &https)));
    Ok(settings)
}
