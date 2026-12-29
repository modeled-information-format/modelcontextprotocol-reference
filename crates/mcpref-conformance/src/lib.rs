//! The server that the official conformance suite tests. It is not part of any program.
//!
//! The suite says what each tool, prompt, and resource here is called, and what it answers. The rest is what
//! every server of this project uses, so that the suite tests that.

mod prompts;
mod resources;
mod tools;

use std::error::Error;
use std::sync::Arc;

use mcpref_completion::Completion;
use mcpref_core::{Changes, Identity, Server, ServerBuilder};
use mcpref_input::SignedInput;
use mcpref_subscriptions::Subscriptions;

/// A picture of one red pixel, and what may be the shortest sound: both in Base64.
const PICTURE: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGP4z8AAAAMBAQDJ/pLvAAAAAElFTkSuQmCC";
const SOUND: &str = "UklGRiQAAABXQVZFZm10IBAAAAABAAEAQB8AAEAfAAABAAgAZGF0YQAAAAA=";

/// Joins the parts.
pub fn server() -> Result<Server, Box<dyn Error>> {
    let version = env!("CARGO_PKG_VERSION");
    let about = "Answers the conformance suite";
    let identity = Identity::new("com.example", "conformance", version, about)?;
    let prompts = prompts::Prompts(Changes::default());
    let server = ServerBuilder::new(identity)
        .tools(Arc::new(tools::Suite::new(prompts.0.clone())?))
        .resources(Arc::new(resources::Resources))
        .prompts(Arc::new(prompts))
        .completion(Arc::new(Completion::default()))
        .input(Arc::new(SignedInput::with_random_key()?))
        .subscriptions(Arc::new(Subscriptions::default()))
        .build()?;
    Ok(server)
}
