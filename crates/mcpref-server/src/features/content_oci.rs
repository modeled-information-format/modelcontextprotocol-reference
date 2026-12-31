//! Joins the OCI artifacts that an operator names to the program.

use clap::ArgMatches;
// The options of task 2.1 are the first to call the crate. Until then, this line keeps it in a build with
// the feature, so that the feature is tested as the others are.
use mcpref_content_oci as _;
use mcpref_core::ServerBuilder;

use crate::{Feature, StartError};

/// The artifacts that the operator names. It has no option yet, and serves nothing.
pub struct Artifacts;

impl Feature for Artifacts {
    fn add(&self, _: &ArgMatches, builder: ServerBuilder) -> Result<ServerBuilder, StartError> {
        Ok(builder)
    }
}
