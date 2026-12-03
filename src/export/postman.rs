//! Postman Collection v2.1 from the shared API model.
//!
//! Tokens are environment placeholders. This file never contains a credential.

use serde_json::{Map, Value, json};

use crate::export::text::json_example;
use crate::model::{ApiFile, HttpMethod, Operation, ParamIn};

const SCHEMA: &str = "https://schema.getpostman.com/json/collection/v2.1.0/collection.json";

pub fn postman_collection(api: &ApiFile) -> String {
    serde_json::to_string_pretty(&collection(api)).unwrap_or_else(|_| "{}".into())
}

pub fn collection(api: &ApiFile) -> Value {
    let mut groups: BTreeGroup = BTreeGroup::new();
    for operation in &api.operations {
        if operation.outbound {
            continue;
        }
        let folder = operation
            .tags
            .first()
            .cloned()
            .unwrap_or_else(|| operation.class_name.clone());
        let blocks = super::text::blocks(operation);
        let many = blocks.len() > 1;
        for (verb, path) in blocks {
            groups
                .entry(folder.clone())
                .or_default()
                .push(request_item(operation, api, verb, &path, many));
        }
    }
    let item = groups
        .into_iter()
        .map(|(name, item)| json!({"name": name, "item": item}))
        .collect::<Vec<_>>();
    json!({
        "info": {
            "name": api.title,
            "schema": SCHEMA,
        },
        "item": item,
        "variable": [
            {"key": "baseUrl", "value": api.server},
            {"key": "token", "value": ""}
        ]
    })
}

fn request_item(
    operation: &Operation,
    api: &ApiFile,
    verb: HttpMethod,
    path: &str,
    many: bool,
) -> Value {
    let mut headers = Vec::new();
    if operation.authenticated {
        headers.push(json!({"key": "Authorization", "value": "Bearer {{token}}"}));
    }
    headers.push(json!({"key": "Accept", "value": "application/json"}));
    for parameter in &operation.parameters {
        if parameter.location == ParamIn::Header {
            headers.push(json!({
                "key": parameter.name,
                "value": "",
                "description": parameter.description,
            }));
        }
    }
    let mut query = Vec::new();
    for parameter in &operation.parameters {
        if parameter.location == ParamIn::Query {
            query.push(json!({
                "key": parameter.name,
                "value": "",
                "description": parameter.description,
            }));
        }
    }
    let cookies: Vec<String> = operation
        .parameters
        .iter()
        .filter(|parameter| parameter.location == ParamIn::Cookie)
        .map(|parameter| format!("{}=", parameter.name))
        .collect();
    if !cookies.is_empty() {
        headers.push(json!({
            "key": "Cookie",
            "value": cookies.join("; "),
            "description": "cookie parameters",
        }));
    }
    let segments: Vec<&str> = path
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect();
    let mut url = Map::new();
    url.insert("raw".into(), json!(format!("{{{{baseUrl}}}}{path}")));
    url.insert("host".into(), json!(["{{baseUrl}}"]));
    url.insert(
        "path".into(),
        Value::Array(segments.into_iter().map(|segment| json!(segment)).collect()),
    );
    if !query.is_empty() {
        url.insert("query".into(), Value::Array(query));
    }
    let mut request = Map::new();
    request.insert("method".into(), json!(verb.as_str()));
    request.insert("header".into(), Value::Array(headers));
    request.insert("url".into(), Value::Object(url));
    if let Some(body) = &operation.body {
        request.insert("body".into(), postman_body(operation, body, api));
    }
    let summary = if operation.summary.is_empty() {
        operation.method_name.clone()
    } else {
        operation.summary.clone()
    };
    let name = if many {
        format!("{summary} {} {path}", verb.as_str())
    } else {
        summary
    };
    json!({
        "name": name,
        "request": Value::Object(request),
    })
}

fn postman_body(operation: &Operation, body: &crate::model::Schema, api: &ApiFile) -> Value {
    let content = operation.body_content.as_str();
    if content.contains("multipart") {
        return json!({
            "mode": "formdata",
            "formdata": form_fields(body, api, true),
        });
    }
    if content.contains("form") {
        return json!({
            "mode": "urlencoded",
            "urlencoded": form_fields(body, api, false),
        });
    }
    json!({
        "mode": "raw",
        "raw": json_example(body, api),
        "options": {"raw": {"language": "json"}}
    })
}

fn form_fields(schema: &crate::model::Schema, api: &ApiFile, multipart: bool) -> Vec<Value> {
    use crate::model::{Schema, SchemaBody};
    let Schema::Inline(inline) = schema else {
        return vec![json!({
            "key": "body",
            "value": json_example(schema, api),
            "type": "text",
        })];
    };
    let SchemaBody::Object { fields } = &inline.body else {
        return vec![json!({
            "key": "body",
            "value": json_example(schema, api),
            "type": "text",
        })];
    };
    fields
        .iter()
        .map(|field| {
            let file = multipart
                && matches!(
                    &field.schema,
                    Schema::Inline(inner) if inner.constraints.format.as_deref() == Some("binary")
                );
            if file {
                json!({
                    "key": field.name,
                    "type": "file",
                    "src": [],
                    "description": field.description.clone().unwrap_or_default(),
                })
            } else {
                json!({
                    "key": field.name,
                    "value": json_example(&field.schema, api),
                    "type": "text",
                    "description": field.description.clone().unwrap_or_default(),
                })
            }
        })
        .collect()
}

type BTreeGroup = std::collections::BTreeMap<String, Vec<Value>>;
