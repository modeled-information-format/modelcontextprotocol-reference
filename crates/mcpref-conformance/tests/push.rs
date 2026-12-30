//! Events over HTTP and beside tools. Their own crate cannot test this, because a project may have events without
//! either.

#[cfg(test)]
mod push {
    use std::sync::{Arc, LazyLock};
    use std::time::Duration;

    use jiff::Timestamp;
    use mcpref_core::{CallContext, Caller, Identity, ServerBuilder};
    use mcpref_events::{Access, Event, Feed, Registry};
    use mcpref_http::{Http, Settings};
    use mcpref_tools::{Limits, ReadTool, Text, ToolError};
    use schemars::JsonSchema;
    use serde::{Deserialize, Serialize};
    use serde_json::{Value, json};
    use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
    use tokio::net::TcpStream;
    use tokio_util::sync::CancellationToken;

    struct Rain;

    #[derive(Deserialize, JsonSchema)]
    #[serde(deny_unknown_fields)]
    struct Place {
        town: String,
    }

    #[derive(Serialize, JsonSchema)]
    struct Fell {
        town: String,
    }

    impl Event for Rain {
        const NAME: &'static str = "rain.fell";
        const DESCRIPTION: &'static str = "It rained.";
        type Arguments = Place;
        type Payload = Fell;

        async fn access(&self, _: &Caller, _: &Place) -> Access {
            Access::Allowed
        }

        fn matches(&self, place: &Place, fell: &Fell) -> bool {
            place.town == fell.town
        }
    }

    struct Tool;

    #[derive(Serialize, Deserialize, JsonSchema)]
    struct Nothing {}

    impl ReadTool for Tool {
        const NAME: &'static str = "test_hello";
        const DESCRIPTION: &'static str = "Says hello.";
        type Input = Nothing;
        type Output = Text;

        fn sample() -> Nothing {
            Nothing {}
        }

        async fn run(&self, _: Nothing, _: CallContext) -> Result<Text, ToolError> {
            Ok(Text("hello".to_owned()))
        }
    }

    fn rain(feed: &Feed<Rain>, id: &str, town: &str) {
        let town = town.to_owned();
        feed.publish(id, Timestamp::UNIX_EPOCH, Fell { town })
            .unwrap();
    }

    async fn start(feed: &Feed<Rain>) -> (u16, CancellationToken) {
        let mut registry = Registry::new();
        registry.add(feed);
        let events = registry.offer(STREAMS, Timestamp::now).unwrap();
        let identity = Identity::new("com.example", "test", "1.0.0", "Test").unwrap();
        let mut tools = mcpref_tools::Registry::new();
        tools.read(Tool);
        let limits = Limits {
            calls: 1,
            ..Limits::default()
        };
        let server = ServerBuilder::new(identity)
            .tools(Arc::new(tools.offer(limits, None).unwrap()))
            .extension(Arc::new(events));
        let settings = Settings::new("127.0.0.1:0".parse().unwrap());
        let http = Http::listen(settings).await.unwrap();
        let port = http.port();
        let stop = CancellationToken::new();
        tokio::spawn(http.serve(server.build().unwrap(), stop.clone()));
        (port, stop)
    }

    fn request(method: &str, name: &str, town: &str) -> String {
        let body = json!({"jsonrpc": "2.0", "id": 7, "method": method, "params": {
            "name": "rain.fell",
            "arguments": {"town": town},
            "_meta": {
                "io.modelcontextprotocol/protocolVersion": "2026-07-28",
                "io.modelcontextprotocol/clientInfo": {"name": "test", "version": "1"},
                "io.modelcontextprotocol/clientCapabilities": {},
            },
        }})
        .to_string();
        format!(
            "POST /mcp HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\nContent-Type: application/json\r\n\
             Accept: application/json, text/event-stream\r\nMCP-Protocol-Version: 2026-07-28\r\n\
             Mcp-Method: {method}\r\n{name}Content-Length: {}\r\n\r\n{body}",
            body.len()
        )
    }

    /// Asks for the rain in Oslo.
    async fn ask(port: u16, name: &str) -> TcpStream {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
        let ask = request("events/stream", name, "oslo");
        stream.write_all(ask.as_bytes()).await.unwrap();
        stream
    }

    /// Whether there is room for one more stream.
    async fn opens(port: u16) -> bool {
        let mut start = [0; 4096];
        let read = ask(port, NAMED).await.read(&mut start).await.unwrap();
        String::from_utf8_lossy(&start[..read]).contains("text/event-stream")
    }

    /// The next message of a stream.
    async fn next(answer: &mut BufReader<TcpStream>) -> Value {
        loop {
            let mut line = String::new();
            let read = answer.read_line(&mut line);
            let read = tokio::time::timeout(Duration::from_secs(60), read).await;
            assert_ne!(read.unwrap().unwrap(), 0, "the stream ended");
            let data = line.strip_prefix("data:").map(str::trim);
            if let Some(data) = data.filter(|data| !data.is_empty()) {
                return serde_json::from_str(data).unwrap();
            }
        }
    }

    const STREAMS: usize = 2;
    const NAMED: &str = "Mcp-Name: rain.fell\r\n";

    #[tokio::test]
    async fn events_arrive_on_the_open_answer_until_the_server_stops() {
        static FEED: LazyLock<Feed<Rain>> = LazyLock::new(|| Feed::new(Rain, 10));
        let (port, stop) = start(&FEED).await;
        rain(&FEED, "before", "oslo");
        let mut answer = BufReader::new(ask(port, NAMED).await);
        let active = next(&mut answer).await;
        assert_eq!(active["method"], "notifications/events/active", "{active}");

        // Each one is there before the next one happens, so nothing waits for the end of the answer.
        for id in ["one", "two"] {
            rain(&FEED, "elsewhere", "rome");
            rain(&FEED, id, "oslo");
            let event = next(&mut answer).await;
            assert_eq!(event["method"], "notifications/events/event");
            assert_eq!(event["params"]["eventId"], id);
            let of = &event["params"]["_meta"]["io.modelcontextprotocol/subscriptionId"];
            assert_eq!(*of, 7);
        }
        stop.cancel();
        let last = next(&mut answer).await;
        assert_eq!(last["id"], 7, "{last}");
        assert_eq!(last["result"]["resultType"], "complete");
        let mut rest = String::new();
        answer.read_to_string(&mut rest).await.unwrap();
    }

    #[tokio::test]
    async fn open_streams_do_not_count_towards_the_limit_on_calls() {
        let feed = Feed::new(Rain, 10);
        let (port, _stop) = start(&feed).await;
        let mut streams = Vec::new();
        for _ in 0..STREAMS {
            let mut answer = BufReader::new(ask(port, NAMED).await);
            assert_eq!(
                next(&mut answer).await["method"],
                "notifications/events/active"
            );
            streams.push(answer);
        }
        // The server runs one call at a time.
        let call = request("tools/call", "Mcp-Name: test_hello\r\n", "oslo")
            .replace("rain.fell", "test_hello")
            .replace("{\"town\":\"oslo\"}", "{}");
        let (head, body) = call.split_once("\r\n\r\n").unwrap();
        let head: Vec<_> = head
            .lines()
            .filter(|line| !line.starts_with("Content-Length"))
            .collect();
        let head = head.join("\r\n");
        let call = format!("{head}\r\nContent-Length: {}\r\n\r\n{body}", body.len());
        let mut answer = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
        answer.write_all(call.as_bytes()).await.unwrap();
        let mut text = String::new();
        answer.read_to_string(&mut text).await.unwrap();
        assert!(text.contains("\"isError\":false"), "{text}");
        drop(streams);
    }

    #[tokio::test]
    async fn a_client_that_leaves_makes_room_for_another() {
        let feed = Feed::new(Rain, 10);
        let (port, _stop) = start(&feed).await;
        let mut first = BufReader::new(ask(port, NAMED).await);
        let mut second = BufReader::new(ask(port, NAMED).await);
        for answer in [&mut first, &mut second] {
            assert_eq!(next(answer).await["method"], "notifications/events/active");
        }
        let mut full = String::new();
        let mut answer = ask(port, NAMED).await;
        answer.read_to_string(&mut full).await.unwrap();
        assert!(full.contains("-32025"), "{full}");
        drop(first);
        let since = std::time::Instant::now();
        while !opens(port).await {
            assert!(since.elapsed() < Duration::from_secs(60), "no room");
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        drop(second);
    }
}
