//! Mounting at run time, in the program itself. Every layout here is invented.

#[cfg(test)]
mod runtime_mounts {
    use std::fs;
    use std::io::Write;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output, Stdio};

    use serde_json::{Value, json};

    /// A folder for one test.
    fn folder(name: &str) -> PathBuf {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("runtime-{name}"));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        root
    }

    /// Runs the program over this transport with these options, and sends it these requests.
    fn run(transport: &str, options: &[&str], requests: &[(&str, Value)]) -> Output {
        let mut child = Command::new(env!("CARGO_BIN_EXE_mcpref-server"))
            .arg(transport)
            .args(options)
            .env_remove("MCPREF_MOUNT")
            .env_remove("MCPREF_MOUNTS_FILE")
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
        let lines = text.lines().map(|line| serde_json::from_str(line).unwrap());
        let mut answers: Vec<Value> = lines.filter(|one: &Value| one["id"].is_u64()).collect();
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

    /// The names of the tools that the program lists.
    fn tools(output: &Output) -> Vec<String> {
        let answers = read(output);
        let tools = answers[0]["result"]["tools"].as_array().unwrap().iter();
        tools
            .map(|tool| tool["name"].as_str().unwrap().to_owned())
            .collect()
    }

    /// The options that turn on the tools that write, with an audit file in this folder.
    fn writing(root: &Path) -> [String; 3] {
        let audit = root.join("audit.jsonl");
        [
            "--allow-writes".to_owned(),
            "--audit-file".to_owned(),
            audit.to_str().unwrap().to_owned(),
        ]
    }

    #[test]
    fn without_the_switch_neither_tool_is_listed_or_run() {
        let root = folder("off");
        let writing = writing(&root);
        let options: Vec<&str> = writing.iter().map(String::as_str).collect();
        let call = json!({"name": "mount_artifact", "arguments": {"source": "/x", "domain": "a"}});
        let gone = json!({"name": "unmount_artifact", "arguments": {"domain": "a"}});
        let requests = [
            ("tools/list", json!({})),
            ("tools/call", call),
            ("tools/call", gone),
        ];
        let output = run("stdio", &options, &requests);
        assert_eq!(output.status.code(), Some(0), "{:?}", problem(&output));
        let listed = tools(&output);
        // The tools that write are on, so only the switch keeps these two away.
        assert!(
            listed.contains(&"mcpref_save_note".to_owned()),
            "{listed:?}"
        );
        assert!(!listed.contains(&"mount_artifact".to_owned()), "{listed:?}");
        assert!(
            !listed.contains(&"unmount_artifact".to_owned()),
            "{listed:?}"
        );
        for answer in &read(&output)[1..] {
            assert!(answer["error"].is_object(), "{answer}");
        }
    }

    #[test]
    fn the_switch_without_a_source_stops_the_server() {
        let root = folder("no-source");
        let writing = writing(&root);
        let mut options: Vec<&str> = writing.iter().map(String::as_str).collect();
        options.push("--allow-runtime-mounts");
        let output = run("stdio", &options, &[]);
        assert_eq!(output.status.code(), Some(2));
        assert_eq!(output.stdout, b"");
        let (kind, detail) = problem(&output);
        assert_eq!(kind, "runtime-mounts-refused");
        assert!(detail.contains("allows no source"), "{detail}");
        // A source that names nothing would allow every source.
        options.extend(["--runtime-source", "/"]);
        let output = run("stdio", &options, &[]);
        assert_eq!(output.status.code(), Some(2));
        let (kind, detail) = problem(&output);
        assert_eq!(kind, "runtime-mounts-refused");
        assert!(detail.contains("would allow every source"), "{detail}");
    }

    #[test]
    fn a_source_without_the_switch_is_a_mistake_of_the_command_line() {
        let root = folder("no-switch");
        let output = run("stdio", &["--runtime-source", root.to_str().unwrap()], &[]);
        assert_eq!(output.status.code(), Some(2));
        assert_eq!(problem(&output).0, "usage-invalid");
    }

    #[test]
    fn the_switch_without_the_tools_that_write_stops_the_server() {
        let root = folder("no-writes");
        let source = root.to_str().unwrap();
        let options = ["--allow-runtime-mounts", "--runtime-source", source];
        let output = run("stdio", &options, &[]);
        assert_eq!(output.status.code(), Some(2));
        let (kind, detail) = problem(&output);
        assert_eq!(kind, "runtime-mounts-refused");
        assert!(detail.contains("--allow-writes"), "{detail}");
    }

    /// A mount at run time lives in one copy of the program, and several copies can serve one
    /// client over HTTP.
    #[test]
    fn the_switch_on_a_transport_that_copies_share_stops_the_server() {
        let root = folder("shared");
        let writing = writing(&root);
        let mut options: Vec<&str> = writing.iter().map(String::as_str).collect();
        let source = root.to_str().unwrap();
        options.extend(["--allow-runtime-mounts", "--runtime-source", source]);
        options.extend(["--listen", "127.0.0.1:0"]);
        // What the other features need over HTTP, so that only the switch stops the server.
        let key = root.join("state.key");
        fs::write(&key, "0123456789abcdef0123456789abcdef").unwrap();
        // only: input
        if cfg!(feature = "input") {
            options.extend(["--state-key-file", key.to_str().unwrap()]);
        }
        // end: input
        // only: server-card
        if cfg!(feature = "server-card") {
            options.extend(["--public-url", "http://localhost:8080/mcp"]);
        }
        // end: server-card
        let output = run("http", &options, &[]);
        assert_eq!(output.status.code(), Some(2));
        let (kind, detail) = problem(&output);
        assert_eq!(kind, "runtime-mounts-refused");
        assert!(detail.contains("several copies"), "{detail}");
    }
}
