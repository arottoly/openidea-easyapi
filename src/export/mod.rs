//! OpenAPI, JSON examples, Markdown, cURL, TypeScript, and an IntelliJ HTTP request.

mod markup;
mod openapi;
mod postman;
mod text;
mod typescript;

pub use markup::{markdown_table, xml_example, yaml_example};
pub use openapi::{openapi_json, openapi_yaml};
pub use postman::postman_collection;
pub(crate) use text::blocks;
pub use text::{
    call_note, call_target, curl, http_request, json_schema, markdown, rendered_example,
    request_schema, sample_text_of,
};
pub use typescript::typescript;
