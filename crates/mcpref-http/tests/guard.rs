//! What the transport does with a guard. This one knows two tokens by heart.

#[cfg(test)]
mod guard {
    use std::sync::Arc;

    use axum::http::header::AUTHORIZATION;
    use axum::http::{HeaderMap, HeaderValue, StatusCode};
    use mcpref_core::{Answer, CallContext, Caller, Identity, Server, ServerBuilder, ToolProvider};
    use mcpref_http::{Checked, Guard, Http, Refusal, Settings};
    use rmcp::model::{
        CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, JsonObject, Tool,
        ToolAnnotations,
    };
    use serde_json::json;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpStream;
    use tokio_util::sync::CancellationToken;

    #[derive(Debug)]
    struct ByHeart;

    impl Guard for ByHeart {
        fn check<'a>(&'a self, headers: &'a HeaderMap, writes: bool) -> Checked<'a> {
            let sent = headers.get(AUTHORIZATION).map(HeaderValue::as_bytes);
            let answer = match (sent, writes) {
                (Some(b"Bearer reads"), false) => Ok(Caller::verified("ana")),
                (Some(b"Bearer writes"), _) => Ok(Caller::verified("bob")),
                (Some(b"Bearer reads"), true) => Err(StatusCode::FORBIDDEN),
                _ => Err(StatusCode::UNAUTHORIZED),
            };
            let answer = answer.map_err(|status| Refusal {
                status,
                challenge: Some(HeaderValue::from_static("Bearer")),
            });
            Box::pin(std::future::ready(answer))
        }

        fn metadata(&self) -> String {
            r#"{"resource":"here"}"#.to_owned()
        }
    }

    /// Tools that say who called them.
    struct Tools;

    impl ToolProvider for Tools {
        fn tools(&self) -> Vec<Tool> {
            let tool = |name| Tool::new(name, "Says who", JsonObject::new());
            vec![
                tool("reads").annotate(ToolAnnotations::new().read_only(true)),
                tool("writes").annotate(ToolAnnotations::new().read_only(false)),
                tool("silent"),
            ]
        }

        fn call(
            &self,
            _: CallToolRequestParams,
            context: CallContext,
        ) -> Answer<'_, CallToolResponse> {
            Box::pin(async move {
                let text = format!("{:?}", context.caller);
                Ok(CallToolResult::success(vec![ContentBlock::text(text)]).into())
            })
        }
    }

    async fn start() -> u16 {
        let identity = Identity::new("com.example", "test", "1.0.0", "A test").unwrap();
        let server: Server = ServerBuilder::new(identity)
            .tools(Arc::new(Tools))
            .build()
            .unwrap();
        let mut settings = Settings::new("127.0.0.1:0".parse().unwrap());
        settings.public_url = Some("https://mcp.example.com/mcp".parse().unwrap());
        settings.guard = Some(Arc::new(ByHeart));
        let http = Http::listen(settings).await.unwrap();
        let port = http.port();
        tokio::spawn(http.serve(server, CancellationToken::new()));
        port
    }

    async fn send(port: u16, text: &str) -> (u16, String) {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
        stream.write_all(text.as_bytes()).await.unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).await.unwrap();
        (answer.split(' ').nth(1).unwrap().parse().unwrap(), answer)
    }

    async fn call(port: u16, token: &str, headers: &str, tool: &str) -> (u16, String) {
        let body = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {
            "name": tool,
            "_meta": {
                "io.modelcontextprotocol/protocolVersion": "2026-07-28",
                "io.modelcontextprotocol/clientInfo": {"name": "test", "version": "1"},
                "io.modelcontextprotocol/clientCapabilities": {},
            },
        }})
        .to_string();
        let length = body.len();
        let text = format!(
            "POST /mcp HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\
             Accept: application/json, text/event-stream\r\nContent-Type: application/json\r\n\
             MCP-Protocol-Version: 2026-07-28\r\nAuthorization: Bearer {token}\r\n\
             Content-Length: {length}\r\n{headers}\r\n{body}"
        );
        send(port, &text).await
    }

    fn named(tool: &str) -> String {
        format!("Mcp-Method: tools/call\r\nMcp-Name: {tool}\r\n")
    }

    #[tokio::test]
    async fn a_tool_that_is_not_known_to_only_read_counts_as_one_that_writes() {
        let port = start().await;
        for (token, tool, want) in [
            ("reads", "reads", 200),
            ("reads", "writes", 403),
            ("reads", "silent", 403),
            ("reads", "unknown", 403),
            ("writes", "writes", 200),
            ("other", "reads", 401),
        ] {
            let (status, answer) = call(port, token, &named(tool), tool).await;
            assert_eq!(status, want, "{token} {tool}: {answer}");
            let told = answer.contains("www-authenticate: Bearer\r\n");
            assert_eq!(told, want != 200, "{answer}");
        }
    }

    #[tokio::test]
    async fn headers_cannot_hide_a_tool_that_writes() {
        let port = start().await;
        let list = "Mcp-Method: tools/list\r\n".to_owned();
        let second = "Mcp-Name: writes\r\n";
        for headers in [
            named("reads"),
            named("reads") + second,
            format!("{list}{second}"),
            list.clone() + &named("writes"),
            second.to_owned(),
            String::new(),
        ] {
            let (status, answer) = call(port, "reads", &headers, "writes").await;
            assert_eq!(status, 400, "{headers}: {answer}");
        }
    }

    #[tokio::test]
    async fn a_tool_learns_the_caller() {
        let port = start().await;
        let (_, answer) = call(port, "reads", &named("reads"), "reads").await;
        let caller = format!("{:?}", Caller::verified("ana"));
        let caller = serde_json::to_string(&caller).unwrap();
        assert!(answer.contains(&caller), "{answer}");
    }

    #[tokio::test]
    async fn only_the_protocol_needs_a_token() {
        let port = start().await;
        let metadata = "/.well-known/oauth-protected-resource";
        for (path, want) in [
            ("/readyz", 200),
            (metadata, 200),
            (&format!("{metadata}/mcp"), 200),
            ("/mcp", 401),
        ] {
            let ask =
                format!("GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n");
            let (status, answer) = send(port, &ask).await;
            assert_eq!(status, want, "{path}: {answer}");
            let shown = answer.ends_with(r#"{"resource":"here"}"#);
            assert_eq!(shown, path.starts_with(metadata), "{answer}");
        }
    }
}
