//! What the program serves from mounts of OCI artifacts. Every layout here is invented.

#[cfg(test)]
mod mounted {
    use std::fs;
    use std::io::Write;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output, Stdio};

    use mcpref_content_oci::Digest;
    use serde_json::{Value, json};

    const PROMPT: &str = "---\ndescription: Sums up a text\narguments:\n  - name: text\n    required: true\n    suggestions: [a letter]\n---\nSum up {{text}}.\n";
    const SKILL: &str = "---\nname: review-text\ndescription: Reviews a text\n---\nSteps\n";
    const NOTES: &str = "[files.\"guides/start.md\"]\ntitle = \"Start here\"\n\n[templates.\"guides/{topic}.md\"]\ntitle = \"A guide\"\n";

    /// A pack with one file of each kind, in the layout of a content folder.
    const PACK: [(&str, &str); 6] = [
        ("prompts/summarize.md", PROMPT),
        ("resources/guides/start.md", "Start with the guide."),
        ("resources/resources.toml", NOTES),
        ("skills/review-text/SKILL.md", SKILL),
        ("skills/review-text/references/style.md", "Short sentences."),
        ("skills/review-text/data.bin", "\u{0}\u{1}"),
    ];

    /// Runs the program with these options and variables, and sends it these requests.
    fn run(options: &[&str], variables: &[(&str, &str)], requests: &[(&str, Value)]) -> Output {
        let mut child = Command::new(env!("CARGO_BIN_EXE_mcpref"))
            .arg("stdio")
            .args(options)
            .env_remove("MCPREF_MOUNT")
            .env_remove("MCPREF_MOUNTS_FILE")
            .envs(variables.iter().copied())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut stdin = child.stdin.take().unwrap();
        for (id, (method, params)) in requests.iter().enumerate() {
            let mut params = params.clone();
            params["_meta"] = json!({
                "io.modelcontextprotocol/protocolVersion": "2026-07-28",
                "io.modelcontextprotocol/clientInfo": {"name": "test", "version": "1"},
                "io.modelcontextprotocol/clientCapabilities": {},
            });
            let line = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
            // The program may have stopped already, which its exit code shows.
            let _ = writeln!(stdin, "{line}");
        }
        drop(stdin);
        child.wait_with_output().unwrap()
    }

    /// The answers, in the order of the requests.
    fn read(output: &Output) -> Vec<Value> {
        let text = std::str::from_utf8(&output.stdout).unwrap();
        let mut answers: Vec<Value> = text
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        answers.sort_by_key(|answer| answer["id"].as_u64());
        answers
    }

    /// The problem that stopped the program: the end of its type, and its detail.
    fn problem(output: &Output) -> (String, String) {
        let text = std::str::from_utf8(&output.stderr).unwrap();
        let last = text.lines().last().unwrap_or_default();
        let problem: Value = serde_json::from_str(last).unwrap_or_default();
        let kind = problem["type"].as_str().unwrap_or_default();
        let kind = kind.rsplit_once('#').unwrap_or_default().1.to_owned();
        (
            kind,
            problem["detail"].as_str().unwrap_or_default().to_owned(),
        )
    }

    /// A folder for one test.
    fn folder(name: &str) -> PathBuf {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("mounted-{name}"));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        root
    }

    /// A layout with one manifest, whose layers are plain files with these paths and contents.
    fn layout(name: &str, files: &[(&str, &str)]) -> (PathBuf, Digest) {
        let root = folder(name);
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

    /// The three lists, as a client asks for them.
    fn lists() -> [(&'static str, Value); 4] {
        [
            ("resources/list", json!({})),
            ("resources/templates/list", json!({})),
            ("prompts/list", json!({})),
            ("skills/list", json!({})),
        ]
    }

    /// The URIs or the names in a list.
    fn named<'a>(answer: &'a Value, list: &str, name: &str) -> Vec<&'a str> {
        let all = answer["result"][list].as_array().unwrap().iter();
        all.map(|one| one[name].as_str().unwrap()).collect()
    }

    #[test]
    fn every_uri_and_every_name_of_a_mount_carries_its_domain() {
        let (pack, digest) = layout("pack", &PACK);
        let output = run(
            &["--mount", &mount(&pack, &digest, "handbook")],
            &[],
            &lists(),
        );
        assert_eq!(output.status.code(), Some(0), "{:?}", problem(&output));
        let answers = read(&output);
        assert_eq!(
            named(&answers[0], "resources", "uri"),
            [
                "content:///handbook/guides/start.md",
                "skill://handbook/review-text/SKILL.md"
            ]
        );
        assert_eq!(answers[0]["result"]["resources"][0]["title"], "Start here");
        assert_eq!(
            named(&answers[1], "resourceTemplates", "uriTemplate"),
            ["content:///handbook/guides/{topic}.md"]
        );
        assert_eq!(
            named(&answers[2], "prompts", "name"),
            ["handbook_summarize"]
        );
        assert_eq!(
            named(&answers[3], "skills", "uri"),
            ["skill://handbook/review-text/SKILL.md"]
        );
        let skill = &answers[3]["result"]["skills"][0];
        assert_eq!(skill["frontmatter"]["name"], "review-text");
        let files = skill["resources"].as_array().unwrap().iter();
        let files: Vec<_> = files.map(|file| file["uri"].as_str().unwrap()).collect();
        assert_eq!(
            files,
            [
                "skill://handbook/review-text/SKILL.md",
                "skill://handbook/review-text/data.bin",
                "skill://handbook/review-text/references/style.md"
            ]
        );
    }

    #[test]
    fn what_a_mount_lists_can_be_read() {
        let (pack, digest) = layout("read", &PACK);
        let requests = [
            (
                "resources/read",
                json!({"uri": "content:///handbook/guides/start.md"}),
            ),
            (
                "resources/read",
                json!({"uri": "skill://handbook/review-text/references/style.md"}),
            ),
            (
                "prompts/get",
                json!({"name": "handbook_summarize", "arguments": {"text": "a letter"}}),
            ),
            (
                "skills/get",
                json!({"uri": "skill://handbook/review-text/SKILL.md"}),
            ),
            (
                "resources/directory/read",
                json!({"uri": "skill://handbook/review-text"}),
            ),
            (
                "resources/read",
                json!({"uri": "content:///guides/start.md"}),
            ),
            (
                "prompts/get",
                json!({"name": "summarize", "arguments": {"text": "a letter"}}),
            ),
            (
                "prompts/get",
                json!({"name": "other_summarize", "arguments": {"text": "a letter"}}),
            ),
            (
                "prompts/get",
                json!({"name": "handbook_other", "arguments": {}}),
            ),
        ];
        let output = run(
            &["--mount", &mount(&pack, &digest, "handbook")],
            &[],
            &requests,
        );
        assert_eq!(output.status.code(), Some(0), "{:?}", problem(&output));
        let answers = read(&output);
        assert_eq!(
            answers[0]["result"]["contents"][0]["text"],
            "Start with the guide."
        );
        assert_eq!(
            answers[1]["result"]["contents"][0]["text"],
            "Short sentences."
        );
        assert_eq!(
            answers[2]["result"]["messages"][0]["content"]["text"],
            "Sum up a letter."
        );
        assert_eq!(
            answers[3]["result"]["skill"]["frontmatter"]["name"],
            "review-text"
        );
        let inside = named(&answers[4], "resources", "uri");
        assert!(
            inside.contains(&"skill://handbook/review-text/references"),
            "{inside:?}"
        );
        // Without the domain, or under another one, there is nothing.
        for answer in &answers[5..] {
            assert!(answer["error"].is_object(), "{answer}");
        }
    }

    #[test]
    fn two_domains_serve_the_same_artifact_side_by_side() {
        let (pack, digest) = layout("two", &PACK);
        let docs = format!(
            "{},path=resources/guides,kind=resources",
            mount(&pack, &digest, "docs")
        );
        let options = [
            "--mount",
            &mount(&pack, &digest, "handbook"),
            "--mount",
            &docs,
        ];
        let output = run(&options, &[], &lists());
        assert_eq!(output.status.code(), Some(0), "{:?}", problem(&output));
        let answers = read(&output);
        assert_eq!(
            named(&answers[0], "resources", "uri"),
            [
                "content:///docs/start.md",
                "content:///handbook/guides/start.md",
                "skill://handbook/review-text/SKILL.md"
            ]
        );
        // Two domains may each have a skill and a prompt of one name.
        let skills = format!(
            "{},path=skills,kind=skills",
            mount(&pack, &digest, "second")
        );
        let prompts = format!(
            "{},path=prompts,kind=prompts",
            mount(&pack, &digest, "third")
        );
        let options = [
            options.as_slice(),
            &["--mount", &skills, "--mount", &prompts],
        ]
        .concat();
        let output = run(&options, &[], &lists());
        assert_eq!(output.status.code(), Some(0), "{:?}", problem(&output));
        let answers = read(&output);
        assert_eq!(
            named(&answers[3], "skills", "uri"),
            [
                "skill://handbook/review-text/SKILL.md",
                "skill://second/review-text/SKILL.md"
            ]
        );
        assert_eq!(
            named(&answers[2], "prompts", "name"),
            ["handbook_summarize", "third_summarize"]
        );
    }

    #[test]
    fn the_same_mounts_in_each_of_the_three_forms_serve_the_same() {
        let (pack, digest) = layout("forms", &PACK);
        let first = format!(
            "{},path=resources,kind=resources",
            mount(&pack, &digest, "zeta")
        );
        let second = mount(&pack, &digest, "alpha");
        let file = pack.join("mounts.toml");
        let table = |mount: &str| {
            let pairs = mount.split(',').map(|pair| pair.split_once('=').unwrap());
            let lines: Vec<String> = pairs
                .map(|(key, value)| format!("{key} = {value:?}"))
                .collect();
            format!("[[mount]]\n{}\n", lines.join("\n"))
        };
        // The file names them in the other order, which must not change the lists.
        fs::write(&file, format!("{}\n{}", table(&second), table(&first))).unwrap();
        let served = |options: &[&str], variables: &[(&str, &str)]| {
            let output = run(options, variables, &lists());
            assert_eq!(output.status.code(), Some(0), "{:?}", problem(&output));
            let answers = read(&output);
            let results: Vec<Value> = answers
                .iter()
                .map(|answer| answer["result"].clone())
                .collect();
            results
        };
        let arguments = served(&["--mount", &first, "--mount", &second], &[]);
        let variable = served(&[], &[("MCPREF_MOUNT", &format!("{first};{second}"))]);
        let from_file = served(&[], &[("MCPREF_MOUNTS_FILE", file.to_str().unwrap())]);
        assert_eq!(arguments[0]["resources"].as_array().unwrap().len(), 3);
        assert_eq!(arguments[2]["prompts"].as_array().unwrap().len(), 1);
        assert_eq!(arguments, variable);
        assert_eq!(arguments, from_file);
    }

    #[test]
    fn a_name_that_the_content_folder_also_gives_stops_the_server() {
        let (pack, digest) = layout("clash", &PACK);
        let mounted = mount(&pack, &digest, "handbook");
        let stopped = |name: &str, file: (&str, &str), what: &str| {
            let content = folder(name);
            let path = content.join(file.0);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, file.1).unwrap();
            let content = content.to_str().unwrap();
            let output = run(&["--content", content, "--mount", &mounted], &[], &[]);
            assert_eq!(output.status.code(), Some(2));
            assert_eq!(output.stdout, b"");
            let (kind, detail) = problem(&output);
            assert_eq!(kind, "content-clash", "{detail}");
            assert!(detail.contains(what), "{detail}");
            // Each source alone is served.
            let alone = run(&["--content", content], &[], &[]);
            assert_eq!(alone.status.code(), Some(0), "{:?}", problem(&alone));
        };
        stopped(
            "clash-resource",
            ("resources/handbook/guides/start.md", "another guide"),
            "the resource 'content:///handbook/guides/start.md'",
        );
        stopped(
            "clash-prompt",
            ("prompts/handbook_summarize.md", PROMPT),
            "the prompt 'handbook_summarize'",
        );
        stopped(
            "clash-skill",
            ("skills/handbook/review-text/SKILL.md", SKILL),
            "'skill://handbook/review-text/SKILL.md'",
        );
        let alone = run(&["--mount", &mounted], &[], &[]);
        assert_eq!(alone.status.code(), Some(0), "{:?}", problem(&alone));
    }

    #[test]
    fn a_mount_and_the_content_folder_are_served_together() {
        let (pack, digest) = layout("together", &PACK);
        let content = folder("together-content");
        fs::create_dir_all(content.join("resources/guides")).unwrap();
        fs::write(
            content.join("resources/guides/start.md"),
            "the folder's guide",
        )
        .unwrap();
        fs::create_dir_all(content.join("prompts")).unwrap();
        fs::write(content.join("prompts/summarize.md"), PROMPT).unwrap();
        let options = [
            "--content",
            content.to_str().unwrap(),
            "--mount",
            &mount(&pack, &digest, "handbook"),
        ];
        let output = run(&options, &[], &lists());
        assert_eq!(output.status.code(), Some(0), "{:?}", problem(&output));
        let answers = read(&output);
        let resources = named(&answers[0], "resources", "uri");
        assert!(
            resources.contains(&"content:///guides/start.md"),
            "{resources:?}"
        );
        assert!(
            resources.contains(&"content:///handbook/guides/start.md"),
            "{resources:?}"
        );
        let prompts = named(&answers[2], "prompts", "name");
        assert!(
            prompts.contains(&"summarize") && prompts.contains(&"handbook_summarize"),
            "{prompts:?}"
        );
    }

    #[test]
    fn content_of_a_mount_that_cannot_be_served_stops_the_server() {
        let files = [
            ("resources/good.md", "good"),
            ("resources/.env", "hidden"),
            ("prompts/broken.md", "no header"),
            ("skills/review-text/SKILL.md", SKILL),
            ("skills/review-text/.git", "hidden"),
            ("skills/SKILL.md", SKILL),
            ("notes/a.md", "another folder"),
        ];
        let (pack, digest) = layout("bad", &files);
        let mounted = format!("{},path=/", mount(&pack, &digest, "handbook"));
        let output = run(&["--mount", &mounted], &[], &[]);
        assert_eq!(output.status.code(), Some(4));
        assert_eq!(output.stdout, b"");
        let (kind, detail) = problem(&output);
        assert_eq!(kind, "content-invalid");
        for path in [
            "resources/.env",
            "prompts/broken.md",
            "skills/review-text/.git",
            "skills/review-text/SKILL.md",
            "skills/SKILL.md",
            "notes",
        ] {
            let line = format!("\n  mount 'handbook': {path}: ");
            assert_eq!(detail.matches(&line).count(), 1, "{path}: {detail}");
        }
        assert_eq!(detail.lines().count(), 7, "{detail}");
        assert!(!detail.contains("hidden\n"), "{detail}");
    }
}
