//! Where a log really goes. Two paths can lead to one file, and `/dev/stdout` leads to where standard output goes.

use std::io::{Stderr, Stdout};
use std::path::Path;

/// A stream that the program was started with.
#[derive(Clone, Copy)]
pub enum Stream {
    /// Standard output.
    Output,
    /// Standard error.
    Error,
}

/// Whether a path leads to a stream of this program. What goes to `/dev/null` is not mixed with anything.
pub fn leads_to(path: &Path, stream: Stream) -> bool {
    let (number, about) = match stream {
        Stream::Output => (1, system::of::<Stdout>(&std::io::stdout())),
        Stream::Error => (2, system::of::<Stderr>(&std::io::stderr())),
    };
    // On macOS, the path of a stream does not show where it goes.
    let is_named = path
        .canonicalize()
        .is_ok_and(|path| path == Path::new(&format!("/dev/fd/{number}")));
    let there = system::at(path);
    about.is_some_and(|about| is_named || there == Some(about))
}

/// Whether two paths lead to one place.
pub fn is_same(one: &Path, other: &Path) -> bool {
    let is_null = |path: &Path| path == Path::new("/dev/null");
    let real = |path: &Path| path.canonicalize().ok().filter(|path| !is_null(path));
    let there = system::at(one);
    real(one).is_some_and(|one| real(other) == Some(one))
        || there.is_some() && there == system::at(other)
}

#[cfg(unix)]
mod system {
    use std::fs::{File, Metadata, metadata};
    use std::os::fd::AsFd;
    use std::os::unix::fs::MetadataExt;
    use std::path::Path;

    /// The numbers of a file, pipe, or device. `None` for `/dev/null`.
    type Numbers = Option<(u64, u64)>;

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

    pub const fn at(_: &Path) -> Option<()> {
        None
    }

    pub const fn of<S>(_: &S) -> Option<()> {
        None
    }
}
