//! Fetches an artifact from a registry with skopeo, into a layout that lives for one load.
//!
//! The crate starts skopeo and waits for it. It keeps nothing that skopeo prints, gives it no
//! credential, and never turns off its signature policy. The layout that skopeo writes is read as
//! any other, so every byte is still checked against the digest of the mount.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use crate::{Limits, Mount, OciError};

/// How often the crate looks at a fetch that runs.
const PAUSE: Duration = Duration::from_millis(50);
/// How deep the folders of a layout go, at most, when their size is added up.
const DEPTH: usize = 6;
/// Numbers the folders that one process makes.
static MADE: AtomicU64 = AtomicU64::new(0);

/// How the server fetches from a registry: which registries, with which files, and for how long.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fetch {
    program: PathBuf,
    registries: Vec<String>,
    scratch: PathBuf,
    auth_file: Option<PathBuf>,
    policy: Option<PathBuf>,
    lookaside: Option<PathBuf>,
    time: Duration,
}

impl Fetch {
    /// Fetches only from these registries, each a host with its port if it has one, into folders
    /// that are made under `scratch`. It starts the `skopeo` of the `PATH`, and gives it five minutes.
    pub fn new(registries: &[String], scratch: PathBuf) -> Self {
        let registries = registries.iter().map(|host| host.trim().to_lowercase());
        Self {
            program: PathBuf::from("skopeo"),
            registries: registries.collect(),
            scratch,
            auth_file: None,
            policy: None,
            lookaside: None,
            time: Duration::from_secs(300),
        }
    }

    /// Starts this program in place of `skopeo`.
    #[must_use]
    pub fn program(mut self, program: PathBuf) -> Self {
        self.program = program;
        self
    }

    /// Gives skopeo the path of this file of credentials. The crate never reads the file.
    #[must_use]
    pub fn auth_file(mut self, file: Option<PathBuf>) -> Self {
        self.auth_file = file;
        self
    }

    /// Gives skopeo this signature policy in place of the policy of the system.
    #[must_use]
    pub fn policy(mut self, file: Option<PathBuf>) -> Self {
        self.policy = file;
        self
    }

    /// Gives skopeo this `registries.d` folder, which says where it looks for signatures.
    #[must_use]
    pub fn lookaside(mut self, folder: Option<PathBuf>) -> Self {
        self.lookaside = folder;
        self
    }

    /// Stops a fetch that takes longer than this.
    #[must_use]
    pub const fn time(mut self, time: Duration) -> Self {
        self.time = time;
        self
    }

    /// Makes sure that a mount may be fetched, before any program is started.
    ///
    /// # Errors
    ///
    /// [`OciError::NotARegistry`] for a mount of a folder, [`OciError::RegistryNotAllowed`] when
    /// the registry is not one of those that the operator allows, and
    /// [`OciError::NoPolicy`] when the mount names a key and the operator gave no policy.
    pub fn allow(&self, mount: &Mount) -> Result<(), OciError> {
        let Some(reference) = &mount.registry else {
            return Err(OciError::NotARegistry);
        };
        let host = reference.split('/').next().unwrap_or_default();
        if !self.registries.iter().any(|allowed| allowed == host) {
            return Err(OciError::RegistryNotAllowed {
                host: host.to_owned(),
            });
        }
        if mount.key.is_some() && self.policy.is_none() {
            // The layout that skopeo writes holds no signature, so only its policy can check one.
            return Err(OciError::NoPolicy);
        }
        Ok(())
    }

    /// Fetches the artifact of a mount into a new folder, and gives a mount of that folder. The
    /// folder is removed when the result is dropped, so read the mount before that.
    ///
    /// The layout may grow to twice the bytes of `limits`, which is what the reader takes from it.
    ///
    /// # Errors
    ///
    /// What [`Self::allow`] returns, before skopeo is started. Then [`OciError::NoScratch`],
    /// [`OciError::NoSkopeo`], [`OciError::FetchTooSlow`], [`OciError::FetchTooLarge`], and
    /// [`OciError::FetchFailed`]. No error repeats what skopeo printed. The folder is removed
    /// after each of them.
    pub fn fetch(&self, mount: &Mount, limits: &Limits) -> Result<Fetched, OciError> {
        self.allow(mount)?;
        let reference = mount.registry.as_deref().ok_or(OciError::NotARegistry)?;
        let folder = self.folder()?;
        let layout = folder.0.join("layout");
        let mut skopeo = self.command(reference, mount, &layout);
        let child = skopeo.spawn().map_err(|_| OciError::NoSkopeo)?;
        self.watch(child, &folder.0, limits.bytes.saturating_mul(2))?;
        let mut fetched = mount.clone();
        fetched.folder = layout;
        fetched.registry = None;
        // The policy of skopeo checked the signature, and the layout holds none.
        fetched.key = None;
        Ok(Fetched {
            mount: fetched,
            _folder: folder,
        })
    }

    /// A new folder under the scratch folder, which only this user can read.
    fn folder(&self) -> Result<Scratch, OciError> {
        // skopeo reads `oci:FOLDER:TAG`, so a colon would cut the path.
        if self.scratch.to_string_lossy().contains(':') {
            return Err(OciError::NoScratch {
                reason: "its path has a colon, which skopeo reads as the start of a tag",
            });
        }
        let number = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("fetch-{}-{number}", std::process::id());
        let folder = self.scratch.join(name);
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
        builder.create(&folder).map_err(|_| OciError::NoScratch {
            reason: "no folder can be made in it",
        })?;
        Ok(Scratch(folder))
    }

    /// The command that copies the artifact. The reference is one argument, and no argument holds a
    /// credential. The environment is empty but for what skopeo needs to find its files.
    fn command(&self, reference: &str, mount: &Mount, layout: &Path) -> Command {
        let mut skopeo = Command::new(&self.program);
        skopeo.arg("copy");
        let files = [
            ("--policy", &self.policy),
            ("--registries.d", &self.lookaside),
            ("--authfile", &self.auth_file),
        ];
        for (option, file) in files {
            if let Some(file) = file {
                skopeo.arg(option).arg(file);
            }
        }
        // A layout cannot hold the signatures, and skopeo stops unless it is told to leave them.
        skopeo.arg("--remove-signatures");
        skopeo.arg(format!("docker://{reference}@{}", mount.digest));
        let mut destination = std::ffi::OsString::from("oci:");
        destination.push(layout);
        skopeo.arg(destination);
        skopeo.env_clear();
        for name in ["PATH", "HOME"] {
            if let Some(value) = std::env::var_os(name) {
                skopeo.env(name, value);
            }
        }
        skopeo
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        skopeo
    }

    /// Waits for skopeo, and stops it when it takes too long or writes too much.
    fn watch(&self, mut child: Child, folder: &Path, most: u64) -> Result<(), OciError> {
        let started = Instant::now();
        let fault = loop {
            match child.try_wait() {
                Ok(Some(status)) if status.success() => return Ok(()),
                Ok(Some(status)) => {
                    break OciError::FetchFailed {
                        status: status.code(),
                    };
                },
                Ok(None) => {},
                Err(_) => break OciError::FetchFailed { status: None },
            }
            if started.elapsed() > self.time {
                break OciError::FetchTooSlow {
                    seconds: self.time.as_secs(),
                };
            }
            if size(folder, DEPTH) > most {
                break OciError::FetchTooLarge { most };
            }
            thread::sleep(PAUSE);
        };
        // It may have ended already, which is as good.
        let _ = child.kill();
        let _ = child.wait();
        Err(fault)
    }
}

/// How many bytes the files under a folder hold. A link is not followed.
fn size(folder: &Path, depth: usize) -> u64 {
    let Ok(entries) = fs::read_dir(folder) else {
        return 0;
    };
    let mut total: u64 = 0;
    for entry in entries.flatten() {
        let Ok(about) = fs::symlink_metadata(entry.path()) else {
            continue;
        };
        let more = if about.is_dir() && depth > 0 {
            size(&entry.path(), depth - 1)
        } else {
            about.len()
        };
        total = total.saturating_add(more);
    }
    total
}

/// A folder that is removed when this goes out of scope.
#[derive(Debug)]
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        // Nothing can be done when it fails, and the next start does not need the folder.
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// An artifact that was fetched. Its folder is removed when this is dropped.
#[derive(Debug)]
pub struct Fetched {
    mount: Mount,
    _folder: Scratch,
}

impl Fetched {
    /// The mount of the fetched layout: the mount that was asked for, with the folder in place of
    /// the registry.
    pub const fn mount(&self) -> &Mount {
        &self.mount
    }
}
