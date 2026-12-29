//! The program: its command line, its settings, and how it starts.

mod about;
mod cli;
mod features;
mod problem;
mod start;

pub use cli::{Cli, Transport};
pub use features::registry;
pub use problem::{Problem, StartError};
pub use start::run;
