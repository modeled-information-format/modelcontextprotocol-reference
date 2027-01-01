//! Joins the OCI artifacts that an operator names to the program.

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use clap::parser::ValueSource;
use clap::{Arg, ArgAction, ArgGroup, ArgMatches, Args, Command, FromArgMatches};
use mcpref_content::Refused;
use mcpref_content_oci::{Domain, Domains, Kind, Limits, Make, Mounts, OciError, Sources};
use mcpref_core::log::Event;
use mcpref_core::{BuildError, ServerBuilder};
use tracing::Level;

use crate::{App, BadFile, Feature, StartError, Transport};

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

/// The option that starts the server without bad content, as the content feature names it.
const SKIP: &str = "skip_bad_content";

/// The options that name content: the folder, and the mounts.
const SOURCES: &str = "content_sources";

/// The target of this program's own events, which `mcpref_core::log` writes and nothing else.
const EVENTS: &str = "mcpref::event";

/// The artifacts that the operator names, each with a mount.
pub struct Artifacts;

#[derive(Args)]
struct MountOptions {
    /// Load the OCI artifact that this mount names, such as
    /// type=oci,source=/layout@sha256:DIGEST,domain=handbook. Give the option once for each artifact. The
    /// variable is read only without the option, and has ';' between its mounts.
    #[arg(long, value_name = "MOUNT", hide_env_values = true)]
    mount: Vec<String>,
    /// Add the mounts of this TOML file, which has one [[mount]] table for each.
    #[arg(long, value_name = "FILE", hide_env_values = true)]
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
    /// Let a client mount and unmount artifacts while the server runs. Needs --runtime-source, --allow-writes,
    /// and a transport that only one copy of the program serves, such as stdio.
    #[arg(long)]
    allow_runtime_mounts: bool,
    /// A source that a client may mount from while the server runs: a folder that holds layouts. Give the
    /// option once for each.
    #[arg(long, value_name = "PREFIX", requires = "allow_runtime_mounts")]
    runtime_source: Vec<String>,
}

impl Feature for Artifacts {
    fn options(&self, app: &App, command: Command) -> Command {
        // The option of the content folder is for the content of a mount too. It asked for a folder, and now
        // asks for a folder or a mount. The content feature comes first, so the option is there.
        let skip = Arg::new(SKIP)
            .long("skip-bad-content")
            .action(ArgAction::SetTrue)
            .requires(SOURCES)
            .help("Start without the files that cannot be served, instead of stopping");
        let sources = ArgGroup::new(SOURCES)
            .args(["content", "mount", "mounts"])
            .multiple(true);
        // The variables carry the name of the project, which only the program knows.
        MountOptions::augment_args(command)
            .mut_arg("mount", |arg| arg.env(app.variable("MOUNT")))
            .mut_arg("mounts", |arg| arg.env(app.variable("MOUNTS_FILE")))
            .mut_arg(SKIP, |_| skip)
            .group(sources)
    }

    fn check(&self, options: &ArgMatches, transport: &dyn Transport) -> Result<(), StartError> {
        let chosen = MountOptions::from_arg_matches(options).map_err(StartError::parts)?;
        if !chosen.allow_runtime_mounts {
            return Ok(());
        }
        let refused = |reason: String| StartError::RuntimeMounts { reason };
        Sources::new(&chosen.runtime_source).map_err(|fault| refused(fault.to_string()))?;
        if transport.is_shared() {
            return Err(refused(format!(
                "several copies of the program can serve one client over '{}', and a mount at run time lives in one copy only",
                transport.name()
            )));
        }
        // The two tools change what the server serves, so they are tools that write. The option of those
        // tools is there only when they are built in.
        let reason = match options.try_get_one::<bool>("allow_writes") {
            Ok(Some(true)) => return Ok(()),
            Ok(_) => {
                "the two tools change what is served, so they need --allow-writes and --audit-file"
            },
            Err(_) => {
                "this program was built without the Cargo feature 'tools', which the two tools need"
            },
        };
        Err(refused(reason.to_owned()))
    }

    fn add(
        &self,
        _: &App,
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
        let mut loaded = Vec::new();
        let domains = Arc::new(Domains::default());
        for mount in &mounts {
            let added = Domain::load(mount, &limits, MAKERS).and_then(|(domain, refused)| {
                faults.refuse(&mount.domain, refused);
                loaded.push(Loaded::new(&mount.domain, &domain));
                domains.add(&mount.domain, domain)
            });
            if let Err(fault) = added {
                faults.add(&mount.domain, &fault);
            }
        }
        faults.settle(options.get_flag(SKIP))?;
        let builder = join(builder, &domains)?;
        loaded.iter().for_each(Loaded::log);
        Ok(builder)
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

/// What the log says about a mount that was loaded: nothing that its files hold.
struct Loaded {
    domain: String,
    digest: String,
    /// How many files it holds of each kind, in the order of [`Kind::ALL`].
    counts: [u64; 3],
}

impl Loaded {
    fn new(name: &str, domain: &Domain) -> Self {
        let count = |kind| u64::try_from(domain.count(kind)).unwrap_or(u64::MAX);
        Self {
            domain: name.to_owned(),
            digest: domain.digest().to_string(),
            counts: Kind::ALL.map(count),
        }
    }

    /// The event of the core has no place for a domain or a digest, so this one is written here. The log takes
    /// only texts and numbers from it, as from every event.
    fn log(&self) {
        let [prompts, resources, skills] = self.counts;
        tracing::event!(
            target: EVENTS,
            Level::INFO,
            event = "mount_loaded",
            domain = self.domain.as_str(),
            digest = self.digest.as_str(),
            prompts,
            resources,
            skills,
        );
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

    /// Stops for a wrong mount first: the operator can correct it without a new artifact. Only content that
    /// cannot be served is passed over when the operator asks for that: a wrong mount, manifest, or digest
    /// always stops the server.
    fn settle(self, skip_bad_content: bool) -> Result<(), StartError> {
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
        if self.files.is_empty() {
            return Ok(());
        }
        if skip_bad_content {
            let count = u64::try_from(self.files.len()).unwrap_or(u64::MAX);
            Event::new("content_skipped")
                .subject("mounts")
                .count(count)
                .warn();
            return Ok(());
        }
        Err(StartError::MountContent { files: self.files })
    }
}
