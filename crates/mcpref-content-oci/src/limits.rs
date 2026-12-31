//! How much the server loads, so that an artifact cannot use up its memory.

use std::path::Path;

use crate::{Digest, OciError, Tree, read, tree};

/// The most that the server loads. All content is held in memory, so each number is a limit on that.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Limits {
    /// The most artifacts at once.
    pub mounts: usize,
    /// The most files in one artifact.
    pub files: usize,
    /// The most bytes in one artifact: of each file in its layout, and of all its layers together
    /// after they are unpacked. All blobs together may hold twice as much as they are stored.
    pub bytes: u64,
}

impl Limits {
    /// The limits that hold unless the operator raises them: 16 artifacts, each with 10,000 files and
    /// 64 mebibytes.
    pub const DEFAULT: Self = Self::new(16, 10_000, 64 << 20);

    /// These limits.
    pub const fn new(mounts: usize, files: usize, bytes: u64) -> Self {
        Self {
            mounts,
            files,
            bytes,
        }
    }

    /// Checks how many artifacts the operator named, before any of them is read.
    ///
    /// # Errors
    ///
    /// [`OciError::TooManyMounts`] when there are more than the limit.
    pub const fn check_mounts(&self, found: usize) -> Result<(), OciError> {
        if found > self.mounts {
            return Err(OciError::TooManyMounts {
                most: self.mounts,
                found,
            });
        }
        Ok(())
    }

    /// Reads the artifact that `digest` names from the layout in `folder`, and makes its files,
    /// within these limits.
    ///
    /// # Errors
    ///
    /// What [`read`] and [`tree`] return.
    pub fn load(&self, folder: &Path, digest: &Digest) -> Result<Tree, OciError> {
        tree(&read(folder, digest, self.bytes)?, self.files)
    }
}

impl Default for Limits {
    fn default() -> Self {
        Self::DEFAULT
    }
}
