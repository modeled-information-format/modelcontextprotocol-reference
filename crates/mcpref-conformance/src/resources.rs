//! The resources that the suite reads.

use std::collections::BTreeMap;

use mcpref_core::{Answer, CallContext, ResourceProvider};
use rmcp::ErrorData;
use rmcp::model::{
    ReadResourceRequestParams, ReadResourceResponse, ReadResourceResult, Resource,
    ResourceContents, ResourceTemplate,
};
use serde_json::json;

use crate::PICTURE;

const TEXT: &str = "test://static-text";
const BINARY: &str = "test://static-binary";
const TEMPLATE: &str = "test://template/{id}/data";

pub struct Resources;

/// The part of an address that stands for `{id}`.
fn id(uri: &str) -> Option<&str> {
    let id = uri
        .strip_prefix("test://template/")?
        .strip_suffix("/data")?;
    (!id.is_empty() && !id.contains('/')).then_some(id)
}

fn read(uri: &str) -> Option<ResourceContents> {
    let (contents, kind) = match (uri, id(uri)) {
        (TEXT, _) => {
            let text = "This is the content of the static text resource.";
            (ResourceContents::text(text, uri), "text/plain")
        },
        (BINARY, _) => (ResourceContents::blob(PICTURE, uri), "image/png"),
        (_, Some(id)) => {
            let data = format!("Data for ID: {id}");
            let text = json!({"id": id, "templateTest": true, "data": data}).to_string();
            (ResourceContents::text(text, uri), "application/json")
        },
        _ => return None,
    };
    Some(contents.with_mime_type(kind))
}

impl ResourceProvider for Resources {
    fn resources(&self) -> Vec<Resource> {
        let text = Resource::new(TEXT, "static-text").with_description("A text");
        let binary = Resource::new(BINARY, "static-binary").with_description("A picture");
        vec![
            text.with_mime_type("text/plain"),
            binary.with_mime_type("image/png"),
        ]
    }

    fn templates(&self) -> Vec<ResourceTemplate> {
        let template = ResourceTemplate::new(TEMPLATE, "template-data");
        vec![template.with_mime_type("application/json")]
    }

    fn owns(&self, uri: &str) -> bool {
        read(uri).is_some()
    }

    fn read(
        &self,
        request: ReadResourceRequestParams,
        _: CallContext,
    ) -> Answer<'_, ReadResourceResponse> {
        Box::pin(async move {
            let missing = || ErrorData::invalid_params("no such resource", None);
            let contents = read(&request.uri).ok_or_else(missing)?;
            Ok(ReadResourceResult::new(vec![contents]).into())
        })
    }

    fn values(&self, uri: &str, name: &str, _: &BTreeMap<String, String>) -> Option<Vec<String>> {
        (uri == TEMPLATE && name == "id").then(|| vec!["123".to_owned()])
    }
}
