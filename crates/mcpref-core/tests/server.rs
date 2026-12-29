//! The server, as a client on the other end of a pipe sees it.

#[cfg(test)]
mod server {
    use std::sync::Arc;
    use std::time::Duration;

    use mcpref_core::{
        Answer, BuildError, CallContext, ExtensionProvider, Identity, ResourceProvider, Server,
        ServerBuilder, ToolProvider,
    };
    use rmcp::ErrorData;
    use rmcp::model::{
        CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, JsonObject,
        ReadResourceRequestParams, ReadResourceResponse, ReadResourceResult, Resource,
        ResourceContents, ResourceTemplate, Tool,
    };
    use serde_json::{Value, json};
    use tokio::io::{
        AsyncBufReadExt, AsyncWriteExt, BufReader, DuplexStream, Lines, ReadHalf, WriteHalf,
    };

    use tokio::sync::Notify;

    #[derive(Default)]
    struct Tools {
        /// Is told when the tool `wait` sees that it was cancelled.
        stopped: Arc<Notify>,
    }

    impl ToolProvider for Tools {
        fn tools(&self) -> Vec<Tool> {
            let names = (0..150).rev().map(|number| format!("tool_{number:03}"));
            names
                .map(|name| Tool::new(name, "A tool", JsonObject::new()))
                .collect()
        }

        fn call(
            &self,
            request: CallToolRequestParams,
            context: CallContext,
        ) -> Answer<'_, CallToolResponse> {
            if request.name == "wait" {
                return Box::pin(until_cancelled(context, &self.stopped));
            }
            Box::pin(async move {
                context.progress.report(1.0, Some(2.0)).await;
                let text = format!("{} for {}", request.name, context.caller.name());
                Ok(CallToolResult::success(vec![ContentBlock::text(text)]).into())
            })
        }
    }

    /// Lists these resources, and owns every URI with this start.
    struct Shelf(&'static str, &'static [&'static str]);

    impl ResourceProvider for Shelf {
        fn resources(&self) -> Vec<Resource> {
            self.1.iter().map(|uri| Resource::new(*uri, *uri)).collect()
        }

        fn templates(&self) -> Vec<ResourceTemplate> {
            vec![ResourceTemplate::new(format!("{}{{name}}", self.0), "all")]
        }

        fn owns(&self, uri: &str) -> bool {
            uri.starts_with(self.0)
        }

        fn read(
            &self,
            request: ReadResourceRequestParams,
            _: CallContext,
        ) -> Answer<'_, ReadResourceResponse> {
            let text = ResourceContents::text(self.0, request.uri);
            Box::pin(async move { Ok(ReadResourceResult::new(vec![text]).into()) })
        }
    }

    struct Extension(&'static str, &'static [&'static str]);

    impl ExtensionProvider for Extension {
        fn identifier(&self) -> &'static str {
            self.0
        }

        fn methods(&self) -> &'static [&'static str] {
            self.1
        }

        fn handle(
            &self,
            method: &'static str,
            params: Option<Value>,
            _: CallContext,
        ) -> Answer<'_, JsonObject> {
            Box::pin(async move {
                let params = params.ok_or_else(|| ErrorData::invalid_params("no params", None))?;
                Ok(JsonObject::from_iter([
                    ("method".to_owned(), Value::from(method)),
                    ("given".to_owned(), params["given"].clone()),
                ]))
            })
        }
    }

    fn builder() -> ServerBuilder {
        let identity = Identity::new("com.example", "test", "1.2.3", "A test server").unwrap();
        ServerBuilder::new(identity)
    }

    async fn until_cancelled(
        context: CallContext,
        stopped: &Notify,
    ) -> Result<CallToolResponse, ErrorData> {
        context.cancelled.cancelled().await;
        stopped.notify_one();
        Err(ErrorData::internal_error("stopped", None))
    }

    struct Client {
        lines: Lines<BufReader<ReadHalf<DuplexStream>>>,
        out: WriteHalf<DuplexStream>,
    }

    impl Client {
        fn connect(server: Server) -> Self {
            let (near, far) = tokio::io::duplex(1 << 20);
            tokio::spawn(async move {
                rmcp::serve_server(server, far)
                    .await
                    .ok()?
                    .waiting()
                    .await
                    .ok()
            });
            let (read, out) = tokio::io::split(near);
            Self {
                lines: BufReader::new(read).lines(),
                out,
            }
        }

        async fn send(&mut self, message: Value) {
            self.out
                .write_all(format!("{message}\n").as_bytes())
                .await
                .unwrap();
        }

        async fn next(&mut self) -> Value {
            serde_json::from_str(&self.lines.next_line().await.unwrap().unwrap()).unwrap()
        }

        /// Sends a request with complete metadata, and returns the answer.
        async fn ask(&mut self, method: &str, params: Value) -> Value {
            self.send(request(method, params)).await;
            self.next().await
        }
    }

    fn request(method: &str, mut params: Value) -> Value {
        params["_meta"] = json!({
            "io.modelcontextprotocol/protocolVersion": "2026-07-28",
            "io.modelcontextprotocol/clientInfo": {"name": "tester", "version": "1"},
            "io.modelcontextprotocol/clientCapabilities": {},
        });
        json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params})
    }

    #[tokio::test]
    async fn discover_gives_the_version_capabilities_and_identity() {
        let server = builder()
            .instructions("Use it well")
            .tools(Arc::new(Tools::default()))
            .build()
            .unwrap();
        let answer = Client::connect(server)
            .ask("server/discover", json!({}))
            .await;
        let result = &answer["result"];
        assert_eq!(result["supportedVersions"], json!(["2026-07-28"]));
        assert_eq!(result["capabilities"], json!({"tools": {}}));
        assert_eq!(result["instructions"], "Use it well");
        assert_eq!(result["cacheScope"], "private");
        assert!(result["ttlMs"].is_u64());
        let about = &result["_meta"]["io.modelcontextprotocol/serverInfo"];
        assert_eq!(about["name"], "com.example/test");
        assert_eq!(about["version"], "1.2.3");
        assert_eq!(about["description"], "A test server");
    }

    #[tokio::test]
    async fn a_method_with_no_provider_is_not_found_and_not_advertised() {
        let mut client = Client::connect(builder().build().unwrap());
        let discover = client.ask("server/discover", json!({})).await;
        assert_eq!(discover["result"]["capabilities"], json!({}));
        for (method, params) in [
            ("tools/list", json!({})),
            ("tools/call", json!({"name": "x"})),
            ("prompts/list", json!({})),
            ("prompts/get", json!({"name": "x"})),
            ("resources/list", json!({})),
            ("resources/templates/list", json!({})),
            ("resources/read", json!({"uri": "file:///x"})),
            (
                "completion/complete",
                json!({"ref": {"type": "ref/prompt", "name": "x"}, "argument": {"name": "a", "value": "b"}}),
            ),
            ("subscriptions/listen", json!({"notifications": {}})),
            ("tasks/get", json!({"taskId": "x"})),
            ("skills/list", json!({})),
            ("logging/setLevel", json!({"level": "info"})),
            ("events/list", json!({})),
            ("ping", json!({})),
        ] {
            let answer = client.ask(method, params).await;
            assert_eq!(answer["error"]["code"], -32601, "{method}: {answer}");
        }
    }

    #[tokio::test]
    async fn another_version_is_refused_and_the_supported_one_is_named() {
        let mut client = Client::connect(builder().build().unwrap());
        for version in ["2025-11-25", "2099-01-01"] {
            let mut message = request("server/discover", json!({}));
            message["params"]["_meta"]["io.modelcontextprotocol/protocolVersion"] = version.into();
            client.send(message).await;
            let answer = client.next().await;
            assert_eq!(answer["error"]["code"], -32022, "{answer}");
            assert_eq!(answer["error"]["data"]["supported"], json!(["2026-07-28"]));
        }
    }

    #[tokio::test]
    async fn initialize_is_refused_and_the_supported_version_is_named() {
        let old = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": "2025-11-25", "capabilities": {},
            "clientInfo": {"name": "old", "version": "1"}}});
        let mut client = Client::connect(builder().build().unwrap());
        client.send(old).await;
        let answer = client.next().await;
        assert_eq!(answer["error"]["code"], -32022, "{answer}");
        assert_eq!(answer["error"]["data"]["supported"], json!(["2026-07-28"]));
    }

    #[tokio::test]
    async fn a_request_that_lacks_metadata_is_refused() {
        let mut client =
            Client::connect(builder().tools(Arc::new(Tools::default())).build().unwrap());
        for field in ["protocolVersion", "clientCapabilities"] {
            let mut message = request("tools/list", json!({}));
            let meta = message["params"]["_meta"].as_object_mut().unwrap();
            meta.remove(&format!("io.modelcontextprotocol/{field}"))
                .unwrap();
            client.send(message).await;
            let answer = client.next().await;
            assert_eq!(answer["error"]["code"], -32602, "{answer}");
        }
    }

    #[tokio::test]
    async fn tools_are_listed_in_order_over_pages_with_caching_hints() {
        let mut client =
            Client::connect(builder().tools(Arc::new(Tools::default())).build().unwrap());
        let first = client.ask("tools/list", json!({})).await["result"].take();
        assert_eq!(first["tools"].as_array().unwrap().len(), 100);
        assert_eq!(first["tools"][0]["name"], "tool_000");
        assert_eq!(first["cacheScope"], "private");
        assert!(first["ttlMs"].is_u64());
        let next = json!({"cursor": first["nextCursor"]});
        let last = client.ask("tools/list", next).await["result"].take();
        assert_eq!(last["tools"][0]["name"], "tool_100");
        assert_eq!(last["tools"].as_array().unwrap().len(), 50);
        assert!(last.get("nextCursor").is_none());
    }

    #[tokio::test]
    async fn a_call_reports_progress_and_knows_who_called() {
        let mut client =
            Client::connect(builder().tools(Arc::new(Tools::default())).build().unwrap());
        let mut message = request("tools/call", json!({"name": "tool_001"}));
        message["params"]["_meta"]["progressToken"] = "p1".into();
        client.send(message).await;
        let progress = client.next().await;
        assert_eq!(progress["method"], "notifications/progress");
        assert_eq!(progress["params"]["progressToken"], "p1");
        assert_eq!(progress["params"]["progress"].as_f64(), Some(1.0));
        assert_eq!(progress["params"]["total"].as_f64(), Some(2.0));
        let answer = client.next().await;
        assert_eq!(
            answer["result"]["content"][0]["text"],
            "tool_001 for tester"
        );
    }

    #[tokio::test]
    async fn cancelling_a_request_reaches_the_tool() {
        let stopped = Arc::new(Notify::new());
        let tools = Tools {
            stopped: Arc::clone(&stopped),
        };
        let mut client = Client::connect(builder().tools(Arc::new(tools)).build().unwrap());
        client
            .send(request("tools/call", json!({"name": "wait"})))
            .await;
        let params = json!({"requestId": 1});
        client
            .send(json!({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": params}))
            .await;
        tokio::time::timeout(Duration::from_secs(5), stopped.notified())
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn an_extension_is_advertised_and_answers_its_methods() {
        let events = Extension("com.example/echo", &["echo/say"]);
        let server = builder().extension(Arc::new(events)).build().unwrap();
        let mut client = Client::connect(server);
        let discover = client.ask("server/discover", json!({})).await;
        assert_eq!(
            discover["result"]["capabilities"],
            json!({"extensions": {"com.example/echo": {}}})
        );
        let answer = client.ask("echo/say", json!({"given": 5})).await;
        assert_eq!(answer["result"]["given"], 5);
        assert_eq!(answer["result"]["resultType"], "complete");
        assert_eq!(
            client.ask("echo/other", json!({})).await["error"]["code"],
            -32601
        );
    }

    #[test]
    fn parts_that_do_not_fit_together_are_refused() {
        let twice = builder()
            .tools(Arc::new(Tools::default()))
            .tools(Arc::new(Tools::default()))
            .build();
        assert_eq!(twice.err(), Some(BuildError::ToolsTwice));
        let same = |a, b| {
            builder()
                .extension(Arc::new(a))
                .extension(Arc::new(b))
                .build()
                .err()
        };
        assert_eq!(
            same(Extension("a/a", &[]), Extension("a/a", &[])),
            Some(BuildError::ExtensionTwice { identifier: "a/a" })
        );
        assert_eq!(
            same(Extension("a/a", &["x/y"]), Extension("b/b", &["x/y"])),
            Some(BuildError::MethodTaken {
                identifier: "b/b",
                method: "x/y"
            })
        );
        for method in ["tools/call", "tasks/get", "server/discover", "ping"] {
            let taken = Extension("a/a", Box::leak(Box::new([method])));
            let error = builder().extension(Arc::new(taken)).build().err();
            assert_eq!(
                error,
                Some(BuildError::MethodTaken {
                    identifier: "a/a",
                    method
                })
            );
        }
        let near = Extension("a/a", &["pings/list"]);
        assert!(builder().extension(Arc::new(near)).build().is_ok());
    }

    #[tokio::test]
    async fn each_resource_is_read_by_the_provider_that_owns_it() {
        let server = builder()
            .resources(Arc::new(Shelf("b:", &["b:2", "b:1"])))
            .resources(Arc::new(Shelf("a:", &["a:1"])))
            .build()
            .unwrap();
        let mut client = Client::connect(server);
        let discover = client.ask("server/discover", json!({})).await;
        assert_eq!(discover["result"]["capabilities"], json!({"resources": {}}));

        let list = client.ask("resources/list", json!({})).await;
        let uris: Vec<_> = list["result"]["resources"]
            .as_array()
            .unwrap()
            .iter()
            .map(|one| &one["uri"])
            .collect();
        assert_eq!(uris, ["a:1", "b:1", "b:2"]);
        assert_eq!(list["result"]["cacheScope"], "private");
        let templates = client.ask("resources/templates/list", json!({})).await;
        let first = &templates["result"]["resourceTemplates"][0];
        assert_eq!(first["uriTemplate"], "a:{name}");

        let read = client.ask("resources/read", json!({"uri": "b:9"})).await;
        assert_eq!(read["result"]["contents"][0]["text"], "b:");
        assert_eq!(read["result"]["ttlMs"], 0);
        assert_eq!(read["result"]["cacheScope"], "private");
        let error = client.ask("resources/read", json!({"uri": "c:1"})).await;
        assert_eq!(error["error"]["code"], -32602);
        assert_eq!(error["error"]["data"]["uri"], "c:1");
    }

    #[test]
    fn a_resource_with_two_owners_or_none_stops_the_server() {
        let build = |shelves: Vec<Shelf>| {
            let all = shelves.into_iter().map(Arc::new);
            all.fold(builder(), |builder, shelf| builder.resources(shelf))
                .build()
                .err()
        };
        let uri = || "a:1".to_owned();
        assert_eq!(
            build(vec![Shelf("a:", &["a:1"]), Shelf("a:", &[])]),
            Some(BuildError::ResourceTwice { uri: uri() })
        );
        assert_eq!(
            build(vec![Shelf("a:", &["a:1", "a:1"])]),
            Some(BuildError::ResourceTwice { uri: uri() })
        );
        assert_eq!(
            build(vec![Shelf("b:", &["a:1"])]),
            Some(BuildError::ResourceNotOwned { uri: uri() })
        );
        assert_eq!(build(vec![Shelf("a:", &["a:1"]), Shelf("b:", &[])]), None);
    }
}
