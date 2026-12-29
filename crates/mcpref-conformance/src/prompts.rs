//! The prompts that the suite gets.

use mcpref_core::{Answer, AskError, CallContext, Changes, PromptProvider};
use mcpref_input::{Reply, form};
use rmcp::ErrorData;
use rmcp::model::{
    ContentBlock, GetPromptRequestParams, GetPromptResponse, GetPromptResult, Prompt,
    PromptArgument, PromptMessage, ResourceContents, Role,
};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::PICTURE;

const SIMPLE: &str = "test_simple_prompt";
const ARGUMENTS: &str = "test_prompt_with_arguments";
const RESOURCE: &str = "test_prompt_with_embedded_resource";
const IMAGE: &str = "test_prompt_with_image";
const INPUT: &str = "test_input_required_result_prompt";

/// Holds where it says that the list changed. A tool does that, when the suite asks for it.
pub struct Prompts(pub Changes);

/// What the user is asked for.
#[derive(Deserialize, JsonSchema)]
struct Context {
    context: String,
}

fn ask(context: &CallContext) -> Result<Vec<ContentBlock>, AskError> {
    let question = "What context should the prompt use?";
    let text = match form::<Context>(context, "user_context", question)? {
        Reply::Accepted(given) => format!("Use this context: {}", given.context),
        _ => "Use no context".to_owned(),
    };
    Ok(vec![ContentBlock::text(text)])
}

fn get(
    request: &GetPromptRequestParams,
    context: &CallContext,
) -> Result<GetPromptResponse, ErrorData> {
    let value = |name: &str| {
        let given = request.arguments.as_ref().and_then(|all| all.get(name));
        let text = given.and_then(|value| value.as_str()).map(str::to_owned);
        text.ok_or_else(|| ErrorData::invalid_params(format!("'{name}' is missing"), None))
    };
    let blocks = match request.name.as_str() {
        SIMPLE => vec![ContentBlock::text("This is a simple prompt for testing.")],
        ARGUMENTS => {
            let (one, two) = (value("arg1")?, value("arg2")?);
            let text = format!("Prompt with arguments: arg1='{one}', arg2='{two}'");
            vec![ContentBlock::text(text)]
        },
        RESOURCE => {
            let text = "Embedded resource content for testing.";
            let resource = ResourceContents::text(text, value("resourceUri")?);
            vec![
                ContentBlock::resource(resource.with_mime_type("text/plain")),
                ContentBlock::text("Please process the embedded resource above."),
            ]
        },
        IMAGE => vec![
            ContentBlock::image(PICTURE, "image/png"),
            ContentBlock::text("Please analyze the image above."),
        ],
        INPUT => match ask(context) {
            Ok(blocks) => blocks,
            Err(AskError::Waiting) => return context.input.respond(),
            Err(error) => return Err(ErrorData::internal_error(error.to_string(), None)),
        },
        _ => return Err(ErrorData::invalid_params("no such prompt", None)),
    };
    let messages = blocks
        .into_iter()
        .map(|block| PromptMessage::new(Role::User, block));
    Ok(GetPromptResult::new(messages.collect()).into())
}

impl PromptProvider for Prompts {
    fn prompts(&self) -> Vec<Prompt> {
        let names: [(&str, &[&str]); 5] = [
            (SIMPLE, &[]),
            (ARGUMENTS, &["arg1", "arg2"]),
            (RESOURCE, &["resourceUri"]),
            (IMAGE, &[]),
            (INPUT, &[]),
        ];
        let argument = |name: &&str| PromptArgument::new(*name).with_required(true);
        let prompt = |(name, arguments): (&str, &[&str])| {
            let arguments = arguments.iter().map(argument).collect();
            Prompt::new(name, Some("A prompt for the suite"), Some(arguments))
        };
        names.into_iter().map(prompt).collect()
    }

    fn get(
        &self,
        request: GetPromptRequestParams,
        context: CallContext,
    ) -> Answer<'_, GetPromptResponse> {
        Box::pin(async move { get(&request, &context) })
    }

    fn changes(&self) -> Option<Changes> {
        Some(self.0.clone())
    }
}
