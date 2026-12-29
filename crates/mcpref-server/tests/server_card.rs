//! The program with a server card.

#[cfg(test)]
mod server_card {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpStream;
    use std::process::{Command, Stdio};

    use serde_json::Value;

    // only: input
    /// Written once, because another test could read it at the same time.
    static KEY: std::sync::LazyLock<&str> = std::sync::LazyLock::new(|| {
        let key = concat!(env!("CARGO_TARGET_TMPDIR"), "/key-card");
        std::fs::write(key, "a".repeat(32)).unwrap();
        key
    });
    // end: input

    fn program(more: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_mcpref"));
        command
            .args(["http", "--listen", "127.0.0.1:0"])
            .args(more)
            .stderr(Stdio::piped());
        // only: input
        if cfg!(feature = "input") {
            command.args(["--state-key-file", *KEY]);
        }
        // end: input
        command
    }

    #[test]
    fn a_server_that_does_not_know_its_address_does_not_start() {
        let output = program(&[]).output().unwrap();
        let text = String::from_utf8(output.stderr).unwrap();
        assert_eq!(output.status.code(), Some(2), "{text}");
        assert!(text.contains("#public-url-missing"), "{text}");
    }

    // only: stdio
    #[cfg(feature = "stdio")]
    #[test]
    fn standard_input_needs_no_address() {
        let mut command = Command::new(env!("CARGO_BIN_EXE_mcpref"));
        let output = command.arg("stdio").stdin(Stdio::null()).output().unwrap();
        assert_eq!(output.status.code(), Some(0));
    }
    // end: stdio

    #[test]
    fn a_client_finds_the_server_from_its_host_alone() {
        let address = "http://localhost:8080/mcp";
        let mut child = program(&["--public-url", address]).spawn().unwrap();
        let mut log = BufReader::new(child.stderr.take().unwrap()).lines();
        let port = log.find_map(|line| {
            let event: Value = serde_json::from_str(&line.unwrap()).unwrap();
            event["port"].as_u64()
        });
        let port = u16::try_from(port.unwrap()).unwrap();
        let read = |path: &str| {
            let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
            let end = "Host: localhost\r\nOrigin: https://any.example\r\nConnection: close\r\n\r\n";
            write!(stream, "GET {path} HTTP/1.1\r\n{end}").unwrap();
            let mut answer = String::new();
            stream.read_to_string(&mut answer).unwrap();
            assert!(answer.starts_with("HTTP/1.1 200 "), "{answer}");
            let body = answer.split_once("\r\n\r\n").unwrap().1;
            serde_json::from_str::<Value>(body).unwrap()
        };
        let catalog = read("/.well-known/ai-catalog.json");
        let card = catalog["entries"][0]["url"].as_str().unwrap();
        let card = read(card.strip_prefix("http://localhost:8080").unwrap());
        assert_eq!(card["remotes"][0]["url"], address);
        child.kill().unwrap();
        child.wait().unwrap();
    }
}
