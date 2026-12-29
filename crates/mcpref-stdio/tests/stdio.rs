//! The transport, as a client on the other end of a pipe sees it.

#[cfg(test)]
mod stdio {
    use std::sync::Arc;

    use mcpref_core::{Identity, ServerBuilder};
    use mcpref_stdio::{StdioError, serve_on};
    use mcpref_tools::{Limits, Registry};
    use serde_json::{Value, json};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio_util::sync::CancellationToken;

    /// Sends the lines, ends the input, and gives every answer and how the server stopped.
    async fn talk(lines: &[Value]) -> (Vec<Value>, Result<(), StdioError>) {
        let tools = Registry::new().offer(Limits::default(), None).unwrap();
        let identity = Identity::new("com.example", "test", "1.2.3", "A test server").unwrap();
        let server = ServerBuilder::new(identity)
            .tools(Arc::new(tools))
            .build()
            .unwrap();
        let (mut near, far) = tokio::io::duplex(1 << 20);
        let (read, write) = tokio::io::split(far);
        let running = tokio::spawn(serve_on(server, read, write, CancellationToken::new()));
        for line in lines {
            near.write_all(format!("{line}\n").as_bytes())
                .await
                .unwrap();
        }
        near.shutdown().await.unwrap();
        let mut answers = String::new();
        near.read_to_string(&mut answers).await.unwrap();
        let answers = answers
            .lines()
            .map(|line| serde_json::from_str(line).unwrap());
        (answers.collect(), running.await.unwrap())
    }

    fn request(id: u32, method: &str, version: &str) -> Value {
        json!({"jsonrpc": "2.0", "id": id, "method": method, "params": {"_meta": {
            "io.modelcontextprotocol/protocolVersion": version,
            "io.modelcontextprotocol/clientInfo": {"name": "test", "version": "1"},
            "io.modelcontextprotocol/clientCapabilities": {},
        }}})
    }

    fn initialize(id: u32) -> Value {
        json!({"jsonrpc": "2.0", "id": id, "method": "initialize", "params": {
            "protocolVersion": "2025-06-18", "capabilities": {},
            "clientInfo": {"name": "old", "version": "1"},
        }})
    }

    fn ping(id: u32) -> Value {
        json!({"jsonrpc": "2.0", "id": id, "method": "ping"})
    }

    #[tokio::test]
    async fn older_requests_are_refused_and_the_client_can_go_on() {
        let current = |id| request(id, "tools/list", "2026-07-28");
        let lines = [
            ping(1),
            initialize(2),
            current(3),
            ping(4),
            initialize(5),
            current(6),
        ];
        let (mut answers, ended) = talk(&lines).await;
        answers.sort_by_key(|answer| answer["id"].as_u64());
        assert_eq!(answers.len(), 6, "{answers:?}");
        for at in [0, 3] {
            assert_eq!(answers[at]["error"]["code"], -32601);
        }
        for at in [1, 4] {
            assert_eq!(answers[at]["error"]["code"], -32022);
            assert_eq!(
                answers[at]["error"]["data"]["supported"],
                json!(["2026-07-28"])
            );
        }
        for at in [2, 5] {
            assert_eq!(answers[at]["result"]["tools"], json!([]));
        }
        assert!(ended.is_ok());
    }

    #[tokio::test]
    async fn a_request_without_metadata_or_a_known_version_is_refused() {
        let bare = json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"});
        let first = request(1, "tools/list", "2026-07-28");
        let (mut answers, _) = talk(&[first, bare, request(3, "tools/list", "2027-01-01")]).await;
        answers.sort_by_key(|answer| answer["id"].as_u64());
        assert_eq!(answers[1]["error"]["code"], -32602, "{answers:?}");
        assert_eq!(answers[2]["error"]["code"], -32022, "{answers:?}");
    }

    #[tokio::test]
    async fn an_input_that_ends_at_once_is_no_failure() {
        let (answers, ended) = talk(&[]).await;
        assert_eq!(answers, Vec::<Value>::new());
        assert!(ended.is_ok());
    }

    #[tokio::test]
    async fn a_first_request_without_metadata_is_refused() {
        let bare = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"});
        let (answers, _) = talk(&[bare]).await;
        assert_eq!(answers[0]["error"]["code"], -32602, "{answers:?}");
    }
}
