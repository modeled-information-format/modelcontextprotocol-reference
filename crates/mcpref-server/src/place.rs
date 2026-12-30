//! Where a log really goes. Two paths can lead to one file, and `/dev/stdout` leads to where standard output goes.

use std::io::{IsTerminal, stderr, stdout};
use std::path::Path;

/// Where something is written.
#[derive(Clone, Copy)]
pub enum Place<'a> {
    /// A file, pipe, or device with a name.
    Path(&'a Path),
    /// Where the standard output of this program goes.
    Output,
    /// Where its standard error goes.
    Error,
}

impl Place<'_> {
    /// The stream, if the path is only another name for one. On macOS, such a path does not show where it goes.
    fn resolved(self) -> Self {
        let Place::Path(path) = self else {
            return self;
        };
        match path.canonicalize() {
            Ok(path) if path == Path::new("/dev/fd/1") => Place::Output,
            Ok(path) if path == Path::new("/dev/fd/2") => Place::Error,
            _ => self,
        }
    }

    fn numbers(self) -> system::Numbers {
        match self {
            Place::Path(path) => system::at(path),
            Place::Output => system::of(&stdout()),
            Place::Error => system::of(&stderr()),
        }
    }
}

/// Whether two places are one. What goes to `/dev/null` is not mixed with anything.
pub fn is_same(one: Place<'_>, other: Place<'_>) -> bool {
    let (one, other) = (one.resolved(), other.resolved());
    if let (Place::Path(one), Place::Path(other)) = (one, other) {
        let real = |path: &Path| path.canonicalize().ok();
        let real = real(one).filter(|one| real(other).as_ref() == Some(one));
        if real.is_some_and(|path| path != Path::new("/dev/null")) {
            return true;
        }
    }
    let there = one.numbers();
    there.is_some() && there == other.numbers()
}

/// Whether what is written there lands between the messages on standard output. In a terminal a person reads both.
pub fn is_between_messages(place: Place<'_>) -> bool {
    !stdout().is_terminal() && is_same(place, Place::Output)
}

#[cfg(unix)]
mod system {
    use std::fs::{File, Metadata, metadata};
    use std::os::fd::AsFd;
    use std::os::unix::fs::MetadataExt;
    use std::path::Path;

    /// The numbers of a file, pipe, or device. `None` for `/dev/null`.
    pub type Numbers = Option<(u64, u64)>;

    fn numbers(about: &Metadata) -> Numbers {
        let pair = |about: &Metadata| (about.dev(), about.ino());
        let null = metadata("/dev/null").ok().map(|null| pair(&null));
        (null != Some(pair(about))).then(|| pair(about))
    }

    pub fn at(path: &Path) -> Numbers {
        numbers(&metadata(path).ok()?)
    }

    pub fn of<S: AsFd>(stream: &S) -> Numbers {
        let copy = stream.as_fd().try_clone_to_owned().ok()?;
        numbers(&File::from(copy).metadata().ok()?)
    }
}

/// Other systems have no path for a stream.
#[cfg(not(unix))]
mod system {
    use std::path::Path;

    pub type Numbers = Option<()>;

    pub const fn at(_: &Path) -> Numbers {
        None
    }

    pub const fn of<S>(_: &S) -> Numbers {
        None
    }
}
