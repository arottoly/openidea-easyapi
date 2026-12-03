//! OpenAPI, JSON examples, Markdown, cURL, and an IntelliJ HTTP request.

mod openapi;
mod text;

pub use openapi::{openapi_json, openapi_yaml};
pub use text::{
    call_target, curl, http_request, json_schema, markdown, rendered_example, request_schema,
    sample_text_of,
};
