//! Joins the OCI artifacts that an operator names to the program.

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use clap::parser::ValueSource;
use clap::{ArgMatches, Args, Command, FromArgMatches};
use mcpref_content::Refused;
use mcpref_content_oci::{Domain, Domains, Kind, Limits, Make, Mounts, OciError};
use mcpref_core::{BuildError, ServerBuilder};

use crate::{BadFile, Feature, StartError};

/// The kinds of content that this program can serve from a mount, each with the crate that serves it.
const MAKERS: &[(Kind, Make)] = &[
    // only: prompts
    #[cfg(feature = "prompts")]
    (Kind::Prompts, |kind, files, _| {
        let (found, refused) = mcpref_prompts::Prompts::new(kind, files);
        (
            mcpref_content_oci::Served::prompts(Arc::new(found)),
            refused,
        )
    }),
    // end: prompts
    // only: resources
    #[cfg(feature = "resources")]
    (Kind::Resources, |kind, files, _| {
        let (found, refused) = mcpref_resources::Resources::new(kind, files);
        (
            mcpref_content_oci::Served::resources(Arc::new(found)),
            refused,
        )
    }),
    // end: resources
    // only: skills
    #[cfg(feature = "skills")]
    (Kind::Skills, |kind, files, lost| {
        let (found, refused) = mcpref_skills::Skills::new(kind, &files, lost);
        (mcpref_content_oci::Served::skills(Arc::new(found)), refused)
    }),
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
        if mounts.is_empty() {
            return Ok(builder);
        }
        let mut faults = Faults::default();
        let domains = Arc::new(Domains::default());
        for mount in &mounts {
            let loaded = Domain::load(mount, &limits, MAKERS).and_then(|(domain, refused)| {
                faults.refuse(&mount.domain, refused);
                domains.add(&mount.domain, domain)
            });
            if let Err(fault) = loaded {
                faults.add(&mount.domain, &fault);
            }
        }
        faults.settle()?;
        join(builder, &domains)
    }
}

/// Adds every domain to the server, unless another source gives one of its names.
fn join(builder: ServerBuilder, domains: &Arc<Domains>) -> Result<ServerBuilder, StartError> {
    let serves = |kind| MAKERS.iter().any(|(built, _)| *built == kind);
    let mut joined = builder.clone();
    if serves(Kind::Resources) || serves(Kind::Skills) {
        joined = joined.resources(Arc::clone(domains) as _);
    }
    if serves(Kind::Prompts) {
        joined = joined.prompts(Arc::clone(domains) as _);
    }
    if serves(Kind::Skills) {
        joined = joined.skills(Arc::clone(domains) as _);
    }
    // The core finds a name that two providers give. This feature is the last one, so every other
    // provider is there. A fault that was there before the mounts is not theirs.
    let before = builder.build().err();
    let what = match joined.clone().build().err() {
        after if after == before => return Ok(joined),
        Some(BuildError::ResourceTwice { uri }) => format!("the resource '{uri}'"),
        Some(BuildError::PromptTwice { name }) => format!("the prompt '{name}'"),
        Some(BuildError::SkillTwice { uri }) => format!("the skill '{uri}'"),
        _ => return Ok(joined),
    };
    Err(StartError::Clash { what })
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
    /// Content that cannot be served.
    files: Vec<BadFile>,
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

    /// Keeps what a mount cannot serve, with its domain.
    fn refuse(&mut self, domain: &str, refused: Vec<Refused>) {
        self.files.extend(refused.into_iter().map(|file| BadFile {
            path: format!("mount '{domain}': {}", file.path),
            reason: file.reason,
        }));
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
        if !self.files.is_empty() {
            return Err(StartError::MountContent { files: self.files });
        }
        Ok(())
    }
}
