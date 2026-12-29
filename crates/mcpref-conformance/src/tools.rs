//! The tools that the suite calls.
//!
//! Four of its scenarios need Sampling or Roots, which this project leaves out. Their tools are missing, so
//! they fail, as `design.md` says.

use std::time::Duration;

use mcpref_core::{Answer, CallContext, Change, Changes, ToolProvider};
use mcpref_input::{Reply, form};
use mcpref_tools::{Limits, Output, ReadTool, Registry, RegistryError, Text, ToolError, Tools};
use rmcp::ErrorData;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ClientCapabilities, ContentBlock,
    ResourceContents, SamplingCapability, Tool,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{PICTURE, SOUND};

/// Refuses a client that does not offer Sampling. No tool of this project uses that, so the suite's tool for
/// the refusal is answered here.
const NEEDS_SAMPLING: &str = "test_missing_capability";

/// The tools, and where they say that a list changed.
pub struct Suite {
    tools: Tools,
    changes: Changes,
}

impl Suite {
    pub fn new(prompts: Changes) -> Result<Self, RegistryError> {
        let changes = Changes::default();
        let mut registry = Registry::new();
        registry
            .read(First)
            .read(SimpleText)
            .read(Region)
            .read(Image)
            .read(Audio)
            .read(Embedded)
            .read(Mixed)
            .read(Failure)
            .read(Slow)
            .read(Logging)
            .read(Capability)
            .read(AskName)
            .read(Streaming)
            .read(AskConfirm)
            .read(AskTampered)
            .read(AskTwice)
            .read(ChangeTools(changes.clone()))
            .read(ChangePrompts(prompts));
        crate::tasks::register(&mut registry);
        let tools = registry.offer(Limits::default(), None)?;
        Ok(Self { tools, changes })
    }
}

impl ToolProvider for Suite {
    fn tools(&self) -> Vec<Tool> {
        self.tools.tools()
    }

    fn call(
        &self,
        request: CallToolRequestParams,
        context: CallContext,
    ) -> Answer<'_, CallToolResponse> {
        if request.name == NEEDS_SAMPLING && context.capabilities.sampling.is_none() {
            let mut needs = ClientCapabilities::default();
            needs.sampling = Some(SamplingCapability::default());
            let refusal = ErrorData::missing_required_client_capability(needs);
            return Box::pin(async { Err(refusal) });
        }
        self.tools.call(request, context)
    }

    fn changes(&self) -> Option<Changes> {
        Some(self.changes.clone())
    }
}

#[derive(Serialize, Deserialize, JsonSchema)]
pub struct Nothing {}

/// Anything that a result can hold.
struct Blocks(Vec<ContentBlock>);

impl Output for Blocks {
    fn into_result(self) -> Result<CallToolResult, ToolError> {
        Ok(CallToolResult::success(self.0))
    }
}

pub fn text(text: &str) -> Text {
    Text(text.to_owned())
}

/// A tool without arguments that changes nothing outside this server.
macro_rules! tool {
    ($tool:ident, $name:expr, $output:ty, |$self:ident, $context:ident| $work:expr) => {
        impl ReadTool for $tool {
            const NAME: &'static str = $name;
            const DESCRIPTION: &'static str = "A tool for the conformance suite.";
            const OPEN_WORLD: bool = false;
            type Input = Nothing;
            type Output = $output;

            fn sample() -> Nothing {
                Nothing {}
            }

            async fn run(&$self, _: Nothing, $context: CallContext) -> Result<$output, ToolError> {
                $work
            }
        }
    };
}

/// The suite compares the header with the argument, whatever the tool is called.
struct Region;

#[derive(Serialize, Deserialize, JsonSchema)]
struct Place {
    #[schemars(extend("x-mcp-header" = "Region"))]
    region: String,
}

impl ReadTool for Region {
    const NAME: &'static str = "test_header";
    const DESCRIPTION: &'static str = "A tool for the conformance suite.";
    const OPEN_WORLD: bool = false;
    type Input = Place;
    type Output = Text;

    fn sample() -> Place {
        Place {
            region: "north".to_owned(),
        }
    }

    async fn run(&self, input: Place, _: CallContext) -> Result<Text, ToolError> {
        Ok(Text(input.region))
    }
}

pub(crate) use tool;

/// The suite calls whichever tool is first in the list, to see that a request gets through.
struct First;
tool!(First, "a_first_tool", Text, |self, _context| Ok(text(
    "done"
)));

struct SimpleText;
tool!(SimpleText, "test_simple_text", Text, |self, _context| Ok(
    text("This is a simple text response for testing.")
));

struct Image;
tool!(Image, "test_image_content", Blocks, |self, _context| {
    Ok(Blocks(vec![ContentBlock::image(PICTURE, "image/png")]))
});

struct Audio;
tool!(Audio, "test_audio_content", Blocks, |self, _context| {
    Ok(Blocks(vec![ContentBlock::audio(SOUND, "audio/wav")]))
});

struct Embedded;
tool!(
    Embedded,
    "test_embedded_resource",
    Blocks,
    |self, _context| {
        let content = "This is an embedded resource content.";
        let resource = ResourceContents::text(content, "test://embedded-resource");
        let resource = resource.with_mime_type("text/plain");
        Ok(Blocks(vec![ContentBlock::resource(resource)]))
    }
);

struct Mixed;
tool!(
    Mixed,
    "test_multiple_content_types",
    Blocks,
    |self, _context| {
        let content = r#"{"test":"data","value":123}"#;
        let resource = ResourceContents::text(content, "test://mixed-content-resource");
        Ok(Blocks(vec![
            ContentBlock::text("Multiple content types test:"),
            ContentBlock::image(PICTURE, "image/png"),
            ContentBlock::resource(resource.with_mime_type("application/json")),
        ]))
    }
);

struct Failure;
tool!(Failure, "test_error_handling", Text, |self, _context| Err(
    ToolError::new("This tool intentionally returns an error for testing")
));

struct Slow;
tool!(Slow, "test_tool_with_progress", Text, |self, context| {
    for done in [0.0, 50.0, 100.0] {
        context.progress.report(done, Some(100.0)).await;
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    Ok(text("done"))
});

/// The suite checks that this sends no log message, because the client did not ask for any.
struct Logging;
tool!(Logging, "test_logging_tool", Text, |self, _context| Ok(
    text("done")
));

/// Only a client with Sampling gets here.
struct Capability;
tool!(Capability, NEEDS_SAMPLING, Text, |self, _context| Ok(text(
    "done"
)));

#[derive(Deserialize, JsonSchema)]
struct Name {
    name: String,
}

pub fn ask_name(context: &CallContext, key: &str, question: &str) -> Result<String, ToolError> {
    match form::<Name>(context, key, question)? {
        Reply::Accepted(given) => Ok(given.name),
        _ => Err(ToolError::new("no name was given")),
    }
}

struct AskName;
tool!(
    AskName,
    "test_input_required_result_elicitation",
    Text,
    |self, context| {
        let name = ask_name(&context, "user_name", "What is your name?")?;
        Ok(Text(format!("Hello, {name}!")))
    }
);

/// The suite checks that the stream holds no request of the server's own.
struct Streaming;
tool!(
    Streaming,
    "test_streaming_elicitation",
    Text,
    |self, context| ask_name(&context, "user_name", "What is your name?").map(Text)
);

#[derive(Deserialize, JsonSchema)]
struct Confirm {
    ok: bool,
}

fn confirm(context: &CallContext) -> Result<Text, ToolError> {
    match form::<Confirm>(context, "confirm", "Please confirm")? {
        Reply::Accepted(Confirm { ok: true }) => Ok(text("state-ok")),
        _ => Err(ToolError::new("not confirmed")),
    }
}

struct AskConfirm;
tool!(
    AskConfirm,
    "test_input_required_result_request_state",
    Text,
    |self, context| confirm(&context)
);

struct AskTampered;
tool!(
    AskTampered,
    "test_input_required_result_tampered_state",
    Text,
    |self, context| confirm(&context)
);

#[derive(Deserialize, JsonSchema)]
struct Color {
    color: String,
}

struct AskTwice;
tool!(
    AskTwice,
    "test_input_required_result_multi_round",
    Text,
    |self, context| {
        let name = ask_name(&context, "step1", "Step 1: What is your name?")?;
        match form::<Color>(&context, "step2", "Step 2: What is your favorite color?")? {
            Reply::Accepted(given) => Ok(Text(format!("{name} likes {}", given.color))),
            _ => Err(ToolError::new("no color was given")),
        }
    }
);

struct ChangeTools(Changes);
tool!(
    ChangeTools,
    "test_trigger_tool_change",
    Text,
    |self, _context| {
        self.0.report(&Change::Tools);
        Ok(text("reported"))
    }
);

struct ChangePrompts(Changes);
tool!(
    ChangePrompts,
    "test_trigger_prompt_change",
    Text,
    |self, _context| {
        self.0.report(&Change::Prompts);
        Ok(text("reported"))
    }
);
