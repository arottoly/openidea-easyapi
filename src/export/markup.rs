//! YAML, XML, and Markdown field tables from the same JSON example model.

use serde_json::Value;

use crate::export::text::rendered_example;
use crate::model::{ApiFile, Schema, SchemaBody};

pub fn yaml_example(schema: &Schema, api: &ApiFile) -> String {
    let (json, warnings) = rendered_example(schema, api);
    let value: Value = serde_json::from_str(&json).unwrap_or(Value::Null);
    let mut out = to_yaml(&value, 0);
    if !warnings.is_empty() {
        out.push_str("\n# ");
        out.push_str(&warnings.join("\n# "));
        out.push('\n');
    }
    out
}

pub fn markdown_table(schema: &Schema, api: &ApiFile) -> String {
    let mut out = String::new();
    write_table(&mut out, "Fields", schema, api, &mut Vec::new());
    if out.is_empty() {
        out.push_str("No fields were parsed.\n");
    }
    out
}

fn write_table(
    out: &mut String,
    title: &str,
    schema: &Schema,
    api: &ApiFile,
    seen: &mut Vec<String>,
) {
    let schema = match schema {
        Schema::Ref(name) => {
            if seen.iter().any(|item| item == name) {
                return;
            }
            seen.push(name.clone());
            match api.schemas.get(name) {
                Some(target) => target,
                None => return,
            }
        }
        other => other,
    };
    let Schema::Inline(inline) = schema else {
        return;
    };
    let SchemaBody::Object { fields } = &inline.body else {
        return;
    };
    out.push_str(&format!("## {title}\n\n"));
    out.push_str("| Field | Type | Required | Description |\n| --- | --- | --- | --- |\n");
    for field in fields {
        out.push_str(&format!(
            "| {} | {} | {} | {} |\n",
            cell(&field.name),
            cell(&type_label(&field.schema)),
            if field.required { "yes" } else { "no" },
            cell(field.description.as_deref().unwrap_or("")),
        ));
    }
    out.push('\n');
    for field in fields {
        if let Schema::Ref(name) = &field.schema {
            write_table(out, name, &field.schema, api, seen);
        }
    }
}

fn type_label(schema: &Schema) -> String {
    match schema {
        Schema::Ref(name) => name.clone(),
        Schema::Inline(inline) => match &inline.body {
            SchemaBody::String => "string".into(),
            SchemaBody::Integer => "integer".into(),
            SchemaBody::Number => "number".into(),
            SchemaBody::Boolean => "boolean".into(),
            SchemaBody::Enum(values) => format!("enum({})", values.join("|")),
            SchemaBody::Array(_) => "array".into(),
            SchemaBody::Map(_) => "object".into(),
            SchemaBody::Object { .. } => "object".into(),
            SchemaBody::Unresolved(name) => format!("unresolved {name}"),
        },
    }
}

/// A generic XML sample. This is not a Jackson XML contract.
pub fn xml_example(schema: &Schema, api: &ApiFile, root: &str) -> String {
    let (json, _) = rendered_example(schema, api);
    let value: Value = serde_json::from_str(&json).unwrap_or(Value::Null);
    let root = if root.is_empty() { "object" } else { root };
    let mut out = String::from(
        "<!-- Generic XML sample. This is not the Jackson XML shape of the API. -->\n",
    );
    out.push_str(&format!("<{root}>\n"));
    write_xml(&mut out, &value, 1);
    out.push_str(&format!("</{root}>\n"));
    out
}

fn write_xml(out: &mut String, value: &Value, indent: usize) {
    let pad = "  ".repeat(indent);
    match value {
        Value::Object(fields) => {
            for (name, child) in fields {
                let tag = xml_name(name);
                match child {
                    Value::Object(_) | Value::Array(_) => {
                        out.push_str(&format!("{pad}<{tag}>\n"));
                        write_xml(out, child, indent + 1);
                        out.push_str(&format!("{pad}</{tag}>\n"));
                    }
                    _ => {
                        out.push_str(&format!("{pad}<{tag}>{}</{tag}>\n", xml_text(child)));
                    }
                }
            }
        }
        Value::Array(items) => {
            for item in items {
                out.push_str(&format!("{pad}<item>\n"));
                write_xml(out, item, indent + 1);
                out.push_str(&format!("{pad}</item>\n"));
            }
        }
        other => out.push_str(&format!("{pad}{}\n", xml_text(other))),
    }
}

fn xml_text(value: &Value) -> String {
    match value {
        Value::String(text) => escape_xml(text),
        Value::Null => String::new(),
        other => escape_xml(&other.to_string()),
    }
}

fn xml_name(name: &str) -> String {
    let mut out = String::new();
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
            out.push(ch);
        } else {
            out.push('_');
        }
    }
    if out.is_empty() || out.starts_with(|ch: char| ch.is_ascii_digit()) {
        out.insert(0, '_');
    }
    out
}

fn escape_xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn cell(text: &str) -> String {
    text.replace('|', "\\|").replace(['\n', '\r'], " ")
}

fn to_yaml(value: &Value, indent: usize) -> String {
    let pad = "  ".repeat(indent);
    match value {
        Value::Object(fields) if fields.is_empty() => "{}\n".into(),
        Value::Object(fields) => {
            let mut out = String::new();
            for (key, child) in fields {
                match child {
                    Value::Object(nested) if !nested.is_empty() => {
                        out.push_str(&format!("{pad}{key}:\n{}", to_yaml(child, indent + 1)));
                    }
                    Value::Array(items) if !items.is_empty() => {
                        out.push_str(&format!("{pad}{key}:\n"));
                        for item in items {
                            if item.is_object() || item.is_array() {
                                let nested = to_yaml(item, indent + 2);
                                let mut lines = nested.lines();
                                if let Some(first) = lines.next() {
                                    out.push_str(&format!("{pad}  - {}\n", first.trim()));
                                }
                                for line in lines {
                                    out.push_str(&format!("{pad}    {line}\n"));
                                }
                            } else {
                                out.push_str(&format!("{pad}  - {}\n", yaml_scalar(item)));
                            }
                        }
                    }
                    _ => out.push_str(&format!("{pad}{key}: {}\n", yaml_scalar(child))),
                }
            }
            out
        }
        Value::Array(_) => format!("{pad}{value}\n"),
        other => format!("{pad}{}\n", yaml_scalar(other)),
    }
}

fn yaml_scalar(value: &Value) -> String {
    match value {
        Value::String(text) => {
            if text.is_empty() || text.contains([':', '#', '\n', '"', '\'']) {
                format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
            } else {
                text.clone()
            }
        }
        Value::Null => "null".into(),
        Value::Bool(flag) => flag.to_string(),
        Value::Number(number) => number.to_string(),
        other => other.to_string(),
    }
}
