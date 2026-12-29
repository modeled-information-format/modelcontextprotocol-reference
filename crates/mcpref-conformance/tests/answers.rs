//! What the suite does not look at: that this server offers all it lists, and refuses the rest.

#[cfg(test)]
mod answers {
    use serde_json::{Value, json};
    use tokio_util::sync::CancellationToken;

    /// The tools that need something from the client that this one does not offer.
    const NEEDS_MORE: [&str; 6] = [
        "confirm_delete",
        "failing_job",
        "multi_input",
        "protocol_error_job",
        "test_missing_capability",
        "test_tool_with_task",
    ];

    async fn ask(requests: &[(&str, Value)]) -> Vec<Value> {
        let mut input = Vec::new();
        for (id, (method, params)) in requests.iter().enumerate() {
            let mut params = params.clone();
            params["_meta"] = json!({
                "io.modelcontextprotocol/protocolVersion": "2026-07-28",
                "io.modelcontextprotocol/clientInfo": {"name": "test", "version": "1"},
                "io.modelcontextprotocol/clientCapabilities": {"elicitation": {}},
            });
            let request = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
            input.extend(format!("{request}\n").into_bytes());
        }
        let (mut near, far) = tokio::io::duplex(1 << 20);
        let server = mcpref_conformance::server().unwrap();
        let input = std::io::Cursor::new(input);
        mcpref_stdio::serve_on(server, input, far, CancellationToken::new())
            .await
            .unwrap();
        let mut output = String::new();
        tokio::io::AsyncReadExt::read_to_string(&mut near, &mut output)
            .await
            .unwrap();
        let lines = output
            .lines()
            .map(|line| serde_json::from_str(line).unwrap());
        let mut answers: Vec<Value> = lines.filter(|line: &Value| line["id"].is_u64()).collect();
        answers.sort_by_key(|answer| answer["id"].as_u64());
        assert_eq!(answers.len(), requests.len(), "{output}");
        answers
    }

    #[tokio::test]
    async fn every_tool_prompt_and_resource_in_the_lists_answers() {
        let lists = ["tools/list", "prompts/list", "resources/list"];
        let lists = ask(&lists.map(|method| (method, json!({})))).await;
        let items = |at: usize, kind: &str| lists[at]["result"][kind].as_array().unwrap().clone();
        let given = json!({"arg1": "a", "arg2": "b", "resourceUri": "test://x"});
        let mut requests = Vec::new();
        for tool in items(0, "tools") {
            let mut arguments = json!({"region": "north", "name": "Ana", "seconds": 0});
            let known = &tool["inputSchema"]["properties"];
            arguments
                .as_object_mut()
                .unwrap()
                .retain(|name, _| known[name].is_object());
            requests.push((
                "tools/call",
                json!({"name": tool["name"], "arguments": arguments}),
            ));
        }
        for prompt in items(1, "prompts") {
            requests.push((
                "prompts/get",
                json!({"name": prompt["name"], "arguments": given}),
            ));
        }
        for resource in items(2, "resources") {
            requests.push(("resources/read", json!({"uri": resource["uri"]})));
        }
        assert_eq!(requests.len(), 25 + 5 + 4);
        for (request, answer) in requests.iter().zip(ask(&requests).await) {
            let name = request.1["name"].as_str().unwrap_or_default();
            // This client has no Sampling and takes no tasks.
            let refused = NEEDS_MORE.contains(&name);
            assert_eq!(answer["error"]["code"] == -32021, refused, "{answer}");
            assert_eq!(answer["result"].is_object(), !refused, "{answer}");
            let fails = answer["result"]["isError"] == true;
            assert_eq!(fails, name == "test_error_handling", "{answer}");
        }
    }

    #[tokio::test]
    async fn what_is_not_there_is_refused() {
        let requests = [
            (
                "prompts/get",
                json!({"name": "test_prompt_with_arguments", "arguments": {"arg1": "a"}}),
            ),
            ("prompts/get", json!({"name": "other"})),
            ("resources/read", json!({"uri": "test://template//data"})),
            ("resources/read", json!({"uri": "test://template/a/b/data"})),
        ];
        for answer in ask(&requests).await {
            assert_eq!(answer["error"]["code"], -32602, "{answer}");
        }
    }
}
