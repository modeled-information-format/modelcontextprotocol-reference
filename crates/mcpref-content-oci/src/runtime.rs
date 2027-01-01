//! What a client may mount while the server runs. Only the operator decides that.

use crate::OciError;
use crate::digest::shown;

/// The most characters of a source that a fault repeats.
const SHOWN: usize = 80;

/// The sources that the operator allows for a mount at run time. Nothing else makes one, so a list
/// is never empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sources(Vec<String>);

impl Sources {
    /// Takes the sources as the operator wrote them. Each is the start of a source: a folder that
    /// holds layouts, or a registry with a repository path.
    ///
    /// # Errors
    ///
    /// [`OciError::NoRuntimeSource`] when there is none, and [`OciError::BadRuntimeSource`] when one
    /// is empty or has `..` in it.
    pub fn new(written: &[String]) -> Result<Self, OciError> {
        if written.is_empty() {
            return Err(OciError::NoRuntimeSource);
        }
        let sources = written.iter().map(|text| {
            let bad = |reason| OciError::BadRuntimeSource {
                text: shown(text, SHOWN),
                reason,
            };
            let start = text.trim().trim_end_matches(['/', '\\']);
            if start.is_empty() {
                return Err(bad("it names nothing, which would allow every source"));
            }
            if leaves(start) {
                return Err(bad("it has '..' in it"));
            }
            Ok(start.to_owned())
        });
        sources.collect::<Result<_, _>>().map(Self)
    }

    /// Checks the source of a request, before anything of it is read. The source has to be one of
    /// the allowed sources, or a folder below one. The texts are compared: no link is followed.
    ///
    /// # Errors
    ///
    /// [`OciError::SourceNotAllowed`] when it is neither, or has `..` in it.
    pub fn allow(&self, source: &str) -> Result<(), OciError> {
        let place = source.rsplit_once('@').map_or(source, |(place, _)| place);
        let is_under = |start: &String| {
            let rest = place.strip_prefix(start.as_str());
            rest.is_some_and(|rest| rest.is_empty() || rest.starts_with(['/', '\\']))
        };
        if leaves(place) || !self.0.iter().any(is_under) {
            return Err(OciError::SourceNotAllowed {
                place: shown(place, SHOWN),
            });
        }
        Ok(())
    }
}

/// Whether a path has `..` in it, with which it could leave the folder that its start names.
fn leaves(path: &str) -> bool {
    path.split(['/', '\\']).any(|name| name == "..")
}
