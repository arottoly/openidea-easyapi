//! Markdown, cURL, JSON examples, and an IntelliJ `.http` request.

use serde_json::{Map, Value, json};

use crate::export::openapi::schema_value;
use crate::model::{ApiFile, HttpMethod, Operation, ParamIn, Schema};

pub fn markdown(api: &ApiFile) -> String {
    let mut out = format!("# {}\n\n", api.title);
    if api.operations.is_empty() {
        out.push_str("No Spring MVC endpoints were selected.\n");
        return out;
    }
    for operation in &api.operations {
        for line in &operation.urls {
            out.push_str(&format!("## {line}\n\n"));
        }
        if !operation.summary.is_empty() {
            out.push_str(&operation.summary);
            out.push_str("\n\n");
        }
        if !operation.description.is_empty() {
            out.push_str(&operation.description);
            out.push_str("\n\n");
        }
        if !operation.parameters.is_empty() {
            out.push_str("| Name | In | Required |\n| --- | --- | --- |\n");
            for parameter in &operation.parameters {
                let location = match parameter.location {
                    ParamIn::Path => "path",
                    ParamIn::Query => "query",
                    ParamIn::Header => "header",
                };
                out.push_str(&format!(
                    "| {} | {location} | {} |\n",
                    parameter.name,
                    if parameter.required { "yes" } else { "no" }
                ));
            }
            out.push('\n');
        }
        if let Some(body) = &operation.body {
            out.push_str("### Request\n\n```json\n");
            out.push_str(&json_example(body, api));
            out.push_str("\n```\n\n");
        }
        if let Some(response) = &operation.response {
            out.push_str("### Response\n\n```json\n");
            out.push_str(&json_example(response, api));
            out.push_str("\n```\n\n");
        }
    }
    if !api.warnings.is_empty() {
        out.push_str("## Warnings\n\n");
        for warning in &api.warnings {
            out.push_str(&format!("- {warning}\n"));
        }
    }
    out
}

pub fn curl(operation: &Operation, api: &ApiFile, headers: &[(String, String)]) -> String {
    let verb = operation
        .http_methods
        .first()
        .copied()
        .unwrap_or(HttpMethod::Get);
    let path = operation
        .paths
        .first()
        .cloned()
        .unwrap_or_else(|| "/".into());
    let mut lines = vec![format!(
        "curl -X {} '{}{}'",
        verb.as_str(),
        api.server.trim_end_matches('/'),
        fill_path(&path, false)
    )];
    for (name, value) in headers {
        lines.push(format!("  -H '{}: {}'", name, value));
    }
    for parameter in operation
        .parameters
        .iter()
        .filter(|parameter| parameter.location == ParamIn::Header)
    {
        if headers.iter().any(|(name, _)| name == &parameter.name) {
            continue;
        }
        lines.push(format!("  -H '{}: '", parameter.name));
    }
    if operation.authenticated {
        lines.push("  -H 'Authorization: Bearer '".into());
    }
    if let Some(body) = &operation.body {
        lines.push("  -H 'Content-Type: application/json'".into());
        lines.push(format!(
            "  -d '{}'",
            json_example(body, api).replace('\'', "'\\''")
        ));
    }
    lines.join(" \\\n")
}

pub fn http_request(operation: &Operation, api: &ApiFile, headers: &[(String, String)]) -> String {
    let verb = operation
        .http_methods
        .first()
        .copied()
        .unwrap_or(HttpMethod::Get);
    let path = operation
        .paths
        .first()
        .cloned()
        .unwrap_or_else(|| "/".into());
    let mut out = format!("@baseUrl = {}\n", api.server.trim_end_matches('/'));
    for name in path_names(&path) {
        out.push_str(&format!("@{name} = 1\n"));
    }
    if operation.authenticated {
        out.push_str("@token = \n");
    }
    out.push_str(&format!("\n### {}\n", operation.summary));
    out.push_str(&format!(
        "{} {{{{baseUrl}}}}{}\n",
        verb.as_str(),
        fill_path(&path, true)
    ));
    for (name, value) in headers {
        out.push_str(&format!("{name}: {value}\n"));
    }
    for parameter in operation
        .parameters
        .iter()
        .filter(|parameter| parameter.location == ParamIn::Header)
    {
        if headers.iter().any(|(name, _)| name == &parameter.name) {
            continue;
        }
        out.push_str(&format!("{}: \n", parameter.name));
    }
    if operation.authenticated {
        out.push_str("Authorization: Bearer {{token}}\n");
    }
    if let Some(body) = &operation.body {
        out.push_str("Content-Type: application/json\n\n");
        out.push_str(&json_example(body, api));
        out.push('\n');
    }
    out
}

pub fn json_example(schema: &Schema, api: &ApiFile) -> String {
    let mut warnings = Vec::new();
    let value = crate::model::example(schema, &api.schemas, &mut Vec::new(), &mut warnings);
    serde_json::to_string_pretty(&value).unwrap_or_else(|_| "null".into())
}

pub fn json_schema(schema: &Schema, api: &ApiFile) -> String {
    let mut defs = Map::new();
    for (name, item) in &api.schemas {
        defs.insert(name.clone(), schema_value(item));
    }
    let mut root = Map::new();
    root.insert(
        "$schema".into(),
        json!("https://json-schema.org/draft/2020-12/schema"),
    );
    let body = schema_value(schema);
    if let Value::Object(body) = body {
        for (key, value) in body {
            root.insert(key, value);
        }
    }
    if !defs.is_empty() {
        root.insert("$defs".into(), Value::Object(defs));
    }
    serde_json::to_string_pretty(&Value::Object(root)).unwrap_or_else(|_| "{}".into())
}

fn fill_path(path: &str, templated: bool) -> String {
    let mut out = String::new();
    let mut rest = path;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        rest = &rest[start + 1..];
        let Some(end) = rest.find('}') else {
            out.push('{');
            out.push_str(rest);
            return out;
        };
        let name = &rest[..end];
        rest = &rest[end + 1..];
        if templated {
            out.push_str(&format!("{{{{{name}}}}}"));
        } else {
            out.push('1');
        }
    }
    out.push_str(rest);
    out
}

fn path_names(path: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut rest = path;
    while let Some(start) = rest.find('{') {
        rest = &rest[start + 1..];
        let Some(end) = rest.find('}') else { break };
        names.push(rest[..end].to_owned());
        rest = &rest[end + 1..];
    }
    names
}
