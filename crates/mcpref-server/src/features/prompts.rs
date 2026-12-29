//! Joins the prompts to the program.

use std::sync::Arc;

use clap::ArgMatches;
use mcpref_core::ServerBuilder;

use super::content::load;
use crate::{Feature, StartError};

/// The files in the folder `prompts`.
pub struct Prompts;

impl Feature for Prompts {
    fn add(
        &self,
        options: &ArgMatches,
        builder: ServerBuilder,
    ) -> Result<ServerBuilder, StartError> {
        let files = load(options, "prompts", mcpref_prompts::Prompts::new)?;
        Ok(builder.prompts(Arc::new(files)))
    }
}
