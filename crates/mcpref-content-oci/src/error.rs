//! Why an artifact could not be loaded.

/// Why an artifact could not be loaded.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum OciError {
    /// The text is not a digest that this crate can check.
    #[error("'{text}' is not a digest: write 'sha256:' and 64 hexadecimal digits in lower case")]
    BadDigest {
        /// What was given, shortened.
        text: String,
    },
    /// The bytes are not what the digest names.
    #[error(
        "the content has the digest '{found}', not '{expected}': fetch the artifact again, or correct the digest"
    )]
    WrongDigest {
        /// The digest that was asked for.
        expected: Digest,
        /// The digest of the bytes that were read.
        found: Digest,
    },
}

use crate::Digest;
