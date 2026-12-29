//! What can go wrong in this crate.

/// Why a server's identity was refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum IdentityError {
    /// The namespace or project name has a character that is not allowed, or is empty.
    #[error(
        "the server name '{name}' must be letters, digits, '.', '-', or '_', as in 'com.example/weather'"
    )]
    Name {
        /// The combined name.
        name: String,
    },
    /// The combined name is too long.
    #[error("the server name has {length} characters; use at most {limit}")]
    NameLength {
        /// How long it is.
        length: usize,
        /// How long it may be.
        limit: usize,
    },
    /// The description is empty or too long.
    #[error("the description has {length} characters; use 1 to {limit}")]
    Description {
        /// How long it is.
        length: usize,
        /// How long it may be.
        limit: usize,
    },
    /// The version is empty or too long.
    #[error("the version has {length} characters; use 1 to {limit}")]
    Version {
        /// How long it is.
        length: usize,
        /// How long it may be.
        limit: usize,
    },
}
