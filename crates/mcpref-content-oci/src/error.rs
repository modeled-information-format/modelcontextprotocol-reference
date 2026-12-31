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
    /// A file of the layout is missing, or is not what OCI describes.
    #[error("the layout is not usable: '{file}': {reason}")]
    BadLayout {
        /// The name of the file, without its folder.
        file: String,
        /// What is wrong with it.
        reason: String,
    },
    /// The index of the layout does not name the manifest.
    #[error(
        "the layout has no manifest with the digest '{digest}': name a digest that 'index.json' lists"
    )]
    NoManifest {
        /// The digest that was asked for.
        digest: Digest,
    },
    /// A layer cannot be read.
    #[error("the layer '{digest}' cannot be read: {reason}")]
    BadLayer {
        /// The digest of the layer, as the manifest writes it.
        digest: String,
        /// What is wrong with it.
        reason: String,
    },
    /// A layer is not a tar archive that can be read to its end.
    #[error(
        "layer {layer} of the artifact is not a tar archive that can be read to its end: build the artifact again"
    )]
    BadArchive {
        /// Which layer of the manifest, counted from 0.
        layer: usize,
    },
    /// The artifact holds more files than the limit allows.
    #[error("the artifact holds more than {most} files: make it smaller, or raise the limit")]
    TooManyFiles {
        /// The limit.
        most: usize,
    },
    /// The operator named more artifacts than the limit allows.
    #[error(
        "{found} artifacts were named, and the limit is {most}: name fewer, or raise the limit"
    )]
    TooManyMounts {
        /// The limit.
        most: usize,
        /// How many were named.
        found: usize,
    },
    /// The artifact holds more than the limit allows.
    #[error("the artifact holds more than {most} bytes: make it smaller, or raise the limit")]
    TooLarge {
        /// The limit, in bytes.
        most: u64,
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
