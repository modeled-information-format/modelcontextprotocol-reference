//! Turns the layers of an artifact into files, and refuses what a content folder would refuse.

use std::collections::BTreeMap;
use std::io::Read;

use mcpref_content::{File, Refused};
use tar::{Archive, Entry, EntryType};

use crate::{Artifact, Layer, OciError};

/// What an artifact holds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Tree {
    /// The files, sorted by path. A path has `/` between its names, and none at its start.
    pub files: Vec<File>,
    /// What was refused, in the order of the layers.
    pub refused: Vec<Refused>,
}

/// Makes the tree of an artifact. A file of a later layer takes the place of one with the same
/// path in an earlier layer.
///
/// An entry that is a link, a special file, or a hidden file is refused and never served, and so is
/// one whose path leaves the artifact. The caller gets every refusal and decides whether to stop.
///
/// # Errors
///
/// [`OciError::BadArchive`] when a layer is not a tar archive that can be read to its end.
/// [`OciError::TooManyFiles`] when the artifact holds more than `most` files. It stops there, and
/// reads no more.
pub fn tree(artifact: &Artifact, most: usize) -> Result<Tree, OciError> {
    let mut files = Files {
        found: BTreeMap::new(),
        most,
    };
    let mut refused = Vec::new();
    for (at, layer) in artifact.layers.iter().enumerate() {
        match layer {
            Layer::Archive(bytes) => archive(bytes, at, &mut files, &mut refused)?,
            Layer::File { path, bytes } => match clean(path.as_bytes()) {
                Ok(path) => files.add(path, bytes.clone())?,
                Err(reason) => refused.push(Refused::new(path, reason)),
            },
        }
    }
    let files = files
        .found
        .into_iter()
        .map(|(path, bytes)| File::new(path, bytes));
    Ok(Tree {
        files: files.collect(),
        refused,
    })
}

/// The files so far, by path.
struct Files {
    found: BTreeMap<String, Vec<u8>>,
    most: usize,
}

impl Files {
    /// Adds a file, or puts it in the place of an earlier one with the same path.
    fn add(&mut self, path: String, bytes: Vec<u8>) -> Result<(), OciError> {
        if self.found.len() >= self.most && !self.found.contains_key(&path) {
            return Err(OciError::TooManyFiles { most: self.most });
        }
        self.found.insert(path, bytes);
        Ok(())
    }
}

/// Reads every entry of one tar layer.
fn archive(
    bytes: &[u8],
    at: usize,
    files: &mut Files,
    refused: &mut Vec<Refused>,
) -> Result<(), OciError> {
    let bad = |_| OciError::BadArchive { layer: at };
    let mut archive = Archive::new(bytes);
    for entry in archive.entries().map_err(bad)? {
        let mut entry = entry.map_err(bad)?;
        let name = entry.path_bytes().into_owned();
        match serve(&mut entry, &name) {
            Ok(Some((path, bytes))) => files.add(path, bytes)?,
            Ok(None) => {},
            Err(Stop::Refuse(reason)) => {
                refused.push(Refused::new(String::from_utf8_lossy(&name), reason));
            },
            Err(Stop::Broken) => return Err(OciError::BadArchive { layer: at }),
        }
    }
    Ok(())
}

/// Why an entry gives no file.
enum Stop {
    /// The entry is refused, and the rest of the layer is read.
    Refuse(&'static str),
    /// The archive ends too soon, so nothing in it can be trusted.
    Broken,
}

/// The path and the content of an entry that is a file, and nothing for a folder.
fn serve(entry: &mut Entry<'_, &[u8]>, name: &[u8]) -> Result<Option<(String, Vec<u8>)>, Stop> {
    let kind = entry.header().entry_type();
    // A header for the whole archive holds settings, and is no file. `git archive` writes one.
    if kind == EntryType::XGlobalHeader {
        return Ok(None);
    }
    let reason = match kind {
        EntryType::Regular | EntryType::Directory => None,
        EntryType::Symlink => Some("it is a symbolic link; put the file itself here"),
        EntryType::Link => Some("it is a hard link; put the file itself here"),
        _ => Some("it is a special file"),
    };
    if let Some(reason) = reason {
        return Err(Stop::Refuse(reason));
    }
    // Tar writes the top folder as `./`, which is no name at all.
    if kind == EntryType::Directory && matches!(name, b"./" | b".") {
        return Ok(None);
    }
    let path = clean(name).map_err(Stop::Refuse)?;
    if kind == EntryType::Directory {
        return Ok(None);
    }
    // The archive is in memory, so an entry cannot hold more than the archive does.
    let mut bytes = Vec::new();
    entry.read_to_end(&mut bytes).map_err(|_| Stop::Broken)?;
    Ok(Some((path, bytes)))
}

/// The path of an entry as the server uses it: names with `/` between them. `./` at the start and
/// `/` at the end are dropped, as tar writes them for the top folder and for folders.
fn clean(path: &[u8]) -> Result<String, &'static str> {
    let path = std::str::from_utf8(path).map_err(|_| "its name is not UTF-8")?;
    if path.starts_with('/') {
        return Err("its path starts with '/'; write it from the top of the artifact");
    }
    let path = path.strip_suffix('/').unwrap_or(path);
    let mut names = Vec::new();
    for name in path.split('/') {
        match name {
            "." if names.is_empty() => {},
            "" | "." => return Err("its path has an empty name or '.' in it"),
            ".." => return Err("its path has '..' in it, which would leave the artifact"),
            _ if name.starts_with('.') => {
                return Err("it is hidden, because its name starts with a dot");
            },
            _ if name.contains(char::is_control) => return Err("its name has a control character"),
            _ if name.contains('\\') => return Err("its name has a backslash"),
            _ => names.push(name),
        }
    }
    if names.is_empty() {
        return Err("it has no name");
    }
    Ok(names.join("/"))
}
