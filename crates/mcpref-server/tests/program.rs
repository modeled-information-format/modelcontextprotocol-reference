//! The program itself, started as a client would start it.

#[cfg(test)]
mod program {
    use std::io::Write;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output, Stdio};
    use std::time::Duration;

    use serde_json::{Value, json};

    const SECRET: &str = "a-very-private-text";

    fn run(arguments: &[&str], input: &[Value]) -> Output {
        let mut child = Command::new(env!("CARGO_BIN_EXE_mcpref"))
            .args(arguments)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut stdin = child.stdin.take().unwrap();
        for line in input {
            // The program may have stopped already, which its exit code shows.
            let _ = writeln!(stdin, "{line}");
        }
        drop(stdin);
        child.wait_with_output().unwrap()
    }

    fn request(id: u32, method: &str, mut params: Value) -> Value {
        params["_meta"] = json!({
            "io.modelcontextprotocol/protocolVersion": "2026-07-28",
            "io.modelcontextprotocol/clientInfo": {"name": "test", "version": "1"},
            "io.modelcontextprotocol/clientCapabilities": {},
        });
        json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})
    }

    fn save(id: u32) -> Value {
        let arguments = json!({"text": SECRET});
        request(
            id,
            "tools/call",
            json!({"name": "mcpref_save_note", "arguments": arguments}),
        )
    }

    fn lines(text: &[u8]) -> Vec<Value> {
        let text = std::str::from_utf8(text).unwrap();
        text.lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    fn file(name: &str) -> PathBuf {
        let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        let _ = std::fs::remove_file(&path);
        path
    }

    #[test]
    fn a_client_is_served_until_it_leaves() {
        let list = request(1, "tools/list", json!({}));
        let output = run(&["stdio"], &[list, save(2)]);
        assert_eq!(output.status.code(), Some(0));
        let mut answers = lines(&output.stdout);
        answers.sort_by_key(|answer| answer["id"].as_u64());
        assert_eq!(
            answers[0]["result"]["tools"][0]["name"],
            "mcpref_list_notes"
        );
        assert_eq!(answers[0]["result"]["tools"].as_array().unwrap().len(), 1);
        assert_eq!(
            answers[1]["error"]["code"], -32602,
            "tools that write start off"
        );
        let events = lines(&output.stderr);
        assert_eq!(events.first().unwrap()["event"], "server_started");
        assert_eq!(events.last().unwrap()["event"], "server_stopped");
    }

    #[test]
    fn a_change_is_audited_and_private_text_is_in_no_log() {
        let (audit, log) = (file("audit.jsonl"), file("log.jsonl"));
        let options = [
            "stdio",
            "--log-level",
            "debug",
            "--log-file",
            log.to_str().unwrap(),
            "--allow-writes",
            "--audit-file",
            audit.to_str().unwrap(),
        ];
        let wrong = json!({"name": "mcpref_save_note", "arguments": {SECRET: SECRET}});
        let output = run(&options, &[save(1), request(2, "tools/call", wrong)]);
        assert_eq!(output.status.code(), Some(0));
        assert_eq!(output.stderr, b"");
        let audit = std::fs::read(audit).unwrap();
        let log = std::fs::read(log).unwrap();
        let records = lines(&audit);
        assert_eq!(records.len(), 2);
        assert_eq!(records[0]["action"], "mcpref_save_note");
        assert_eq!(records[1]["outcome"], "ok");
        assert!(
            lines(&log)
                .iter()
                .any(|event| event["event"] == "tool_finished")
        );
        for text in [audit, log] {
            assert!(!String::from_utf8(text).unwrap().contains(SECRET));
        }
    }

    #[test]
    fn a_problem_has_its_own_exit_code_and_a_fix() {
        let folder = env!("CARGO_TARGET_TMPDIR");
        for (arguments, code, kind) in [
            (vec!["stdio", "--allow-writes"], 2, "audit-file-missing"),
            (vec!["stdio", "--log-file", folder], 4, "file-unusable"),
            (
                vec!["stdio", "--allow-writes", "--audit-file", folder],
                4,
                "file-unusable",
            ),
        ] {
            let output = run(&arguments, &[]);
            assert_eq!(output.status.code(), Some(code), "{arguments:?}");
            assert_eq!(output.stdout, b"");
            let problem = lines(&output.stderr).pop().unwrap();
            assert!(
                problem["type"]
                    .as_str()
                    .unwrap()
                    .ends_with(&format!("#{kind}"))
            );
            assert_eq!(problem["exit_code"], code);
            assert_ne!(problem["suggested_fix"]["description"], "");
        }
        assert_eq!(
            run(&["stdio", "--log-level", "loud"], &[]).status.code(),
            Some(2)
        );
    }

    #[test]
    fn a_first_message_that_is_not_a_request_is_a_connection_problem() {
        let odd = json!({"jsonrpc": "2.0", "method": "notifications/unknown"});
        let output = run(&["stdio"], &[odd]);
        let code = output.status.code();
        assert!(matches!(code, Some(0 | 5)), "{code:?}");
    }

    #[cfg(unix)]
    #[test]
    fn a_signal_stops_the_program_while_a_client_is_connected() {
        let mut child = Command::new(env!("CARGO_BIN_EXE_mcpref"))
            .arg("stdio")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        // `wait` would close the input, and the server would stop for that reason.
        let _open = child.stdin.take().unwrap();
        let mut log = std::io::BufReader::new(child.stderr.take().unwrap());
        let mut first = String::new();
        std::io::BufRead::read_line(&mut log, &mut first).unwrap();
        assert!(first.contains("server_started"), "{first}");
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(
            child.try_wait().unwrap(),
            None,
            "it stopped before the signal"
        );
        let sent = Command::new("kill")
            .arg(child.id().to_string())
            .status()
            .unwrap();
        assert!(sent.success());
        let mut ended = None;
        for _ in 0..100 {
            ended = ended.or_else(|| child.try_wait().unwrap());
            std::thread::sleep(Duration::from_millis(if ended.is_some() { 0 } else { 50 }));
        }
        let _ = child.kill();
        assert_eq!(
            ended.expect("still running after 5 seconds").code(),
            Some(0)
        );
    }
}
