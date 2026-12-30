//! The program: its command line, its settings, and how it starts.

mod about;
mod cli;
mod feature;
pub mod features;
mod place;
mod problem;
mod start;

pub use cli::command;
pub use feature::{Feature, Serving, Transport};
pub use problem::{BadFile, Fix, NetworkFault, Problem, StartError};
pub use start::run;
