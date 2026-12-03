//! OpenAPI, JSON examples, Markdown, cURL, and an IntelliJ HTTP request.

mod openapi;
mod text;

pub use openapi::{openapi_json, openapi_yaml};
pub use text::{curl, http_request, json_example, json_schema, markdown};
