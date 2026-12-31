//! The program with mounts of OCI artifacts. Every layout here is invented.

#[cfg(test)]
mod mounts {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output, Stdio};

    use mcpref_content_oci::Digest;
    use serde_json::Value;

    /// Runs the program with these options, and with nothing to read.
    fn run(options: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_mcpref"))
            .arg("stdio")
            .args(options)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .unwrap()
    }

    /// The problem that stopped the program: the end of its type, and its detail.
    fn problem(output: &Output) -> (String, String) {
        let text = std::str::from_utf8(&output.stderr).unwrap();
        let last = text.lines().last().unwrap_or_default();
        let problem: Value = serde_json::from_str(last).unwrap();
        let kind = problem["type"].as_str().unwrap();
        let kind = kind.rsplit_once('#').unwrap().1.to_owned();
        (kind, problem["detail"].as_str().unwrap().to_owned())
    }

    /// A layout with one manifest, whose layers are plain files with these paths and contents.
    fn layout(name: &str, files: &[(&str, &str)]) -> (PathBuf, Digest) {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("mounts-{name}"));
        let _ = fs::remove_dir_all(&root);
        let blobs = root.join("blobs/sha256");
        fs::create_dir_all(&blobs).unwrap();
        let store = |bytes: &[u8]| {
            let digest = Digest::of(bytes);
            fs::write(blobs.join(digest.hex()), bytes).unwrap();
            digest
        };
        let layers: Vec<String> = files
            .iter()
            .map(|(path, text)| {
                let digest = store(text.as_bytes());
                format!(
                    r#"{{"mediaType":"text/markdown","digest":"{digest}","annotations":{{"org.opencontainers.image.title":"{path}"}}}}"#
                )
            })
            .collect();
        let manifest =
            store(format!(r#"{{"schemaVersion":2,"layers":[{}]}}"#, layers.join(",")).as_bytes());
        fs::write(root.join("oci-layout"), r#"{"imageLayoutVersion":"1.0.0"}"#).unwrap();
        let index = format!(r#"{{"manifests":[{{"digest":"{manifest}"}}]}}"#);
        fs::write(root.join("index.json"), index).unwrap();
        (root, manifest)
    }

    fn mount(folder: &Path, digest: &Digest, domain: &str) -> String {
        format!(
            "type=oci,source={}@{digest},domain={domain}",
            folder.display()
        )
    }

    #[test]
    fn one_start_names_every_mount_that_breaks_a_rule() {
        let (folder, digest) = layout("rules", &[]);
        let good = mount(&folder, &digest, "good");
        let no_digest = format!("type=oci,source={},domain=a", folder.display());
        let output = run(&[
            "--mount",
            &no_digest,
            "--mount",
            &good,
            "--mount",
            &format!("{good},colour=red"),
            "--mount",
            &format!("{good},kind=tools"),
        ]);
        assert_eq!(output.status.code(), Some(2));
        assert_eq!(output.stdout, b"");
        let (kind, detail) = problem(&output);
        assert_eq!(kind, "mount-invalid");
        for fault in [
            "\n  mount 1 cannot be used: its source has no sha256 digest",
            "\n  mount 3 cannot be used: it has the unknown key 'colour'",
            "\n  mount 4 cannot be used: its kind is 'tools'",
        ] {
            assert!(detail.contains(fault), "{fault}: {detail}");
        }
        assert_eq!(detail.lines().count(), 4, "{detail}");
    }

    #[test]
    fn the_file_of_mounts_adds_its_mounts_to_those_of_the_arguments() {
        let (folder, digest) = layout("file", &[]);
        let file = folder.join("mounts.toml");
        let table = |domain: &str| {
            let source = format!("{}@{digest}", folder.display());
            format!("[[mount]]\ntype = \"oci\"\nsource = {source:?}\ndomain = \"{domain}\"\n")
        };
        fs::write(&file, format!("{}\n{}", table("two"), table("one"))).unwrap();
        let file = file.to_str().unwrap();
        let both = run(&["--mounts", file, "--mount", &mount(&folder, &digest, "one")]);
        assert_eq!(both.status.code(), Some(2));
        let (kind, detail) = problem(&both);
        assert_eq!(kind, "mount-invalid");
        assert!(
            detail.contains("mounts 1 and 3 both have the domain 'one'"),
            "{detail}"
        );
        let alone = run(&["--mounts", file]);
        assert_eq!(alone.status.code(), Some(0), "{:?}", problem(&alone));
    }

    #[test]
    fn a_file_of_mounts_that_cannot_be_read_or_used_stops_the_server() {
        let (folder, _) = layout("no-file", &[]);
        let gone = run(&["--mounts", folder.join("gone.toml").to_str().unwrap()]);
        assert_eq!(gone.status.code(), Some(2));
        let (kind, detail) = problem(&gone);
        assert_eq!(kind, "mount-invalid");
        assert!(detail.contains("cannot be read"), "{detail}");
        let file = folder.join("mounts.toml");
        fs::write(&file, "[[mount]]\ncolour = \"red\"\n").unwrap();
        let wrong = run(&["--mounts", file.to_str().unwrap()]);
        assert_eq!(wrong.status.code(), Some(2));
        let (_, detail) = problem(&wrong);
        assert!(detail.contains("line 2: unknown field"), "{detail}");
    }

    #[test]
    fn an_artifact_that_its_digest_does_not_name_stops_the_server() {
        let (folder, digest) = layout("changed", &[("resources/a.md", "approved")]);
        let blob = folder
            .join("blobs/sha256")
            .join(Digest::of(b"approved").hex());
        fs::write(blob, "changed").unwrap();
        let output = run(&["--mount", &mount(&folder, &digest, "handbook")]);
        assert_eq!(output.status.code(), Some(4));
        let (kind, detail) = problem(&output);
        assert_eq!(kind, "artifact-invalid");
        assert!(
            detail.contains("the domain 'handbook': the content has the digest"),
            "{detail}"
        );
        assert!(!detail.contains("changed"), "{detail}");
    }

    #[test]
    fn a_path_that_the_artifact_does_not_hold_stops_the_server() {
        let (folder, digest) = layout("nowhere", &[("docs/a.md", "a")]);
        let mount = format!("{},path=elsewhere", mount(&folder, &digest, "handbook"));
        let output = run(&["--mount", &mount]);
        assert_eq!(output.status.code(), Some(2));
        let (kind, detail) = problem(&output);
        assert_eq!(kind, "mount-invalid");
        assert!(
            detail.contains("has nothing at the path 'elsewhere'"),
            "{detail}"
        );
    }

    #[test]
    fn each_limit_holds_until_an_option_raises_it() {
        let files: Vec<(String, &str)> =
            (0..3).map(|at| (format!("docs/{at}.md"), "text")).collect();
        let files: Vec<(&str, &str)> = files
            .iter()
            .map(|(path, text)| (path.as_str(), *text))
            .collect();
        let (folder, digest) = layout("limits", &files);
        let mount = format!("{},path=docs,kind=resources", mount(&folder, &digest, "d"));
        let stopped = |options: &[&str], kind: &str, word: &str| {
            let output = run(&[&["--mount", &mount], options].concat());
            let (found, detail) = problem(&output);
            assert_eq!(found, kind, "{detail}");
            assert!(detail.contains(word), "{detail}");
        };
        stopped(
            &["--max-mount-files", "2"],
            "artifact-invalid",
            "more than 2 files",
        );
        stopped(
            &["--max-mount-bytes", "3"],
            "artifact-invalid",
            "more than 3 bytes",
        );
        stopped(&["--max-mounts", "0"], "mount-invalid", "the limit is 0");
        let started = run(&["--mount", &mount, "--max-mount-files", "3"]);
        assert_eq!(started.status.code(), Some(0), "{:?}", problem(&started));
        // Seventeen mounts are one more than the limit allows.
        let many: Vec<String> = (0..17)
            .map(|at| {
                format!(
                    "{},path=docs,kind=resources",
                    self::mount(&folder, &digest, &format!("d{at}"))
                )
            })
            .collect();
        let many: Vec<&str> = many
            .iter()
            .flat_map(|one| ["--mount", one.as_str()])
            .collect();
        let (kind, detail) = problem(&run(&many));
        assert_eq!(kind, "mount-invalid");
        assert!(
            detail.contains("17 artifacts were named, and the limit is 16"),
            "{detail}"
        );
        let raised = run(&[many.as_slice(), &["--max-mounts", "17"]].concat());
        assert_eq!(raised.status.code(), Some(0), "{:?}", problem(&raised));
    }
}
