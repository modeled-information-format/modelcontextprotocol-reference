//! What is built in. Only this file asks which Cargo features are on.
//!
//! A feature is two lines for its module and two lines in one of the lists below. Its own file, in
//! `features/`, joins its crate to the server.

use crate::{Feature, Transport};

#[cfg(feature = "stdio")]
mod stdio;
#[cfg(feature = "tools")]
pub mod tools;

/// The ways that clients can connect.
pub(crate) const TRANSPORTS: &[&dyn Transport] = &[
    #[cfg(feature = "stdio")]
    &stdio::Stdio,
];

/// What the server offers.
pub(crate) const FEATURES: &[&dyn Feature] = &[
    #[cfg(feature = "tools")]
    &tools::Tools,
];

/// The crates that hold tools.
#[cfg(feature = "tools")]
const TOOLS: &[fn(&mut mcpref_tools::Registry)] = &[
    mcpref_custom::register,
    #[cfg(feature = "example")]
    mcpref_example::register,
];
