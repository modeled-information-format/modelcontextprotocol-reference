//! Joins the OCI artifacts that an operator names to the program.

use std::fs;
use std::path::PathBuf;

use clap::parser::ValueSource;
use clap::{ArgMatches, Args, Command, FromArgMatches};
use mcpref_content_oci::{Kind, Limits, Mounts, OciError, map};
use mcpref_core::ServerBuilder;

use crate::{Feature, StartError};

/// The kinds of content that this program can serve from a mount.
const BUILT: &[Kind] = &[
    // only: prompts
    #[cfg(feature = "prompts")]
    Kind::Prompts,
    // end: prompts
    // only: resources
    #[cfg(feature = "resources")]
    Kind::Resources,
    // end: resources
    // only: skills
    #[cfg(feature = "skills")]
    Kind::Skills,
    // end: skills
];

/// The artifacts that the operator names, each with a mount.
pub struct Artifacts;

#[derive(Args)]
struct MountOptions {
    /// Load the OCI artifact that this mount names, such as
    /// type=oci,source=/layout@sha256:DIGEST,domain=handbook. Give the option once for each artifact. The
    /// variable is read only without the option, and has ';' between its mounts.
    #[arg(
        long,
        value_name = "MOUNT",
        env = "MCPREF_MOUNT",
        hide_env_values = true
    )]
    mount: Vec<String>,
    /// Add the mounts of this TOML file, which has one [[mount]] table for each.
    #[arg(
        long,
        value_name = "FILE",
        env = "MCPREF_MOUNTS_FILE",
        hide_env_values = true
    )]
    mounts: Option<PathBuf>,
    /// The most artifacts at once.
    #[arg(long, value_name = "COUNT", default_value_t = Limits::DEFAULT.mounts)]
    max_mounts: usize,
    /// The most files in one artifact.
    #[arg(long, value_name = "COUNT", default_value_t = Limits::DEFAULT.files)]
    max_mount_files: usize,
    /// The most bytes in one artifact, after it is unpacked.
    #[arg(long, value_name = "BYTES", default_value_t = Limits::DEFAULT.bytes)]
    max_mount_bytes: u64,
}

impl Feature for Artifacts {
    fn options(&self, command: Command) -> Command {
        MountOptions::augment_args(command)
    }

    fn add(
        &self,
        options: &ArgMatches,
        builder: ServerBuilder,
    ) -> Result<ServerBuilder, StartError> {
        let chosen = MountOptions::from_arg_matches(options).map_err(StartError::parts)?;
        let limits = Limits::new(
            chosen.max_mounts,
            chosen.max_mount_files,
            chosen.max_mount_bytes,
        );
        let mounts = chosen.read(options)?.check(&limits).map_err(|faults| {
            let faults = faults.iter().map(ToString::to_string).collect();
            StartError::Mounts { faults }
        })?;
        let mut faults = Faults::default();
        for mount in &mounts {
            let mapped = limits.tree(mount).and_then(|tree| map(&tree, mount, BUILT));
            if let Err(fault) = mapped {
                faults.add(&mount.domain, &fault);
            }
        }
        faults.settle()?;
        Ok(builder)
    }
}

impl MountOptions {
    /// The mounts of every form: those of the arguments or of the variable, and then those of the file.
    fn read(&self, options: &ArgMatches) -> Result<Mounts, StartError> {
        let mut mounts = Mounts::default();
        // `clap` reads the variable only when the option is absent.
        let is_variable = options.value_source("mount") == Some(ValueSource::EnvVariable);
        for text in &self.mount {
            if is_variable {
                mounts.variable(text);
            } else {
                mounts.text(text);
            }
        }
        if let Some(path) = &self.mounts {
            let text = fs::read_to_string(path).map_err(|error| {
                let fault = format!(
                    "the file of mounts '{}' cannot be read: {error}",
                    path.display()
                );
                StartError::Mounts {
                    faults: vec![fault],
                }
            })?;
            mounts.file(&text);
        }
        Ok(mounts)
    }
}

/// What stops the server, from every mount.
#[derive(Default)]
struct Faults {
    /// What the operator wrote is wrong.
    mounts: Vec<String>,
    /// An artifact is not what its digest names, or cannot be read.
    artifacts: Vec<String>,
}

impl Faults {
    fn add(&mut self, domain: &str, fault: &OciError) {
        match fault {
            OciError::NoSuchPath { .. } | OciError::KindNotBuilt { .. } => {
                self.mounts.push(fault.to_string());
            },
            _ => self
                .artifacts
                .push(format!("the domain '{domain}': {fault}")),
        }
    }

    /// Stops for a wrong mount first: the operator can correct it without a new artifact.
    fn settle(self) -> Result<(), StartError> {
        if !self.mounts.is_empty() {
            return Err(StartError::Mounts {
                faults: self.mounts,
            });
        }
        if !self.artifacts.is_empty() {
            return Err(StartError::Artifacts {
                faults: self.artifacts,
            });
        }
        Ok(())
    }
}
