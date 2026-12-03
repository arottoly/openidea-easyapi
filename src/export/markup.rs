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
    match value {
        Value::Object(map) if map.is_empty() => "{}\n".into(),
        Value::Array(items) if items.is_empty() => "[]\n".into(),
        Value::Object(map) => {
            let mut out = String::new();
            let pad = " ".repeat(indent);
            for (key, child) in map {
                match child {
                    Value::Object(nested) if nested.is_empty() => {
                        out.push_str(&format!("{pad}{}: {{}}\n", yaml_key(key)));
                    }
                    Value::Array(items) if items.is_empty() => {
                        out.push_str(&format!("{pad}{}: []\n", yaml_key(key)));
                    }
                    Value::Object(nested) if !nested.is_empty() => {
                        out.push_str(&format!(
                            "{pad}{}:\n{}",
                            yaml_key(key),
                            to_yaml(child, indent + 2)
                        ));
                    }
                    Value::Array(items) if !items.is_empty() => {
                        out.push_str(&format!("{pad}{}:\n", yaml_key(key)));
                        for item in items {
                            push_yaml_sequence_item(&mut out, &pad, item, indent);
                        }
                    }
                    _ => out.push_str(&format!("{pad}{}: {}\n", yaml_key(key), yaml_scalar(child))),
                }
            }
            out
        }
        Value::Array(items) => {
            let mut out = String::new();
            let pad = " ".repeat(indent);
            for item in items {
                push_yaml_sequence_item(&mut out, &pad, item, indent);
            }
            out
        }
        other => format!("{}\n", yaml_scalar(other)),
    }
}

fn push_yaml_sequence_item(out: &mut String, pad: &str, item: &Value, indent: usize) {
    if matches!(item, Value::Object(_) | Value::Array(_)) {
        let child_indent = indent + 2;
        let child_pad = " ".repeat(child_indent);
        let rendered = to_yaml(item, child_indent);
        let mut lines = rendered.lines();
        if let Some(first) = lines.next() {
            let first = first
                .strip_prefix(&child_pad)
                .unwrap_or_else(|| first.trim_start());
            out.push_str(&format!("{pad}- {first}\n"));
        }
        for line in lines {
            let rest = line
                .strip_prefix(&child_pad)
                .unwrap_or_else(|| line.trim_start());
            out.push_str(&format!("{pad}  {rest}\n"));
        }
    } else {
        out.push_str(&format!("{pad}- {}\n", yaml_scalar(item)));
    }
}

fn yaml_key(key: &str) -> String {
    if key
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
    {
        key.to_owned()
    } else {
        format!("\"{}\"", key.replace('\\', "\\\\").replace('"', "\\\""))
    }
}

fn yaml_scalar(value: &Value) -> String {
    match value {
        Value::Null => "null".into(),
        Value::Bool(value) => value.to_string(),
        Value::Number(value) => value.to_string(),
        Value::String(value) => quote_yaml_string(value),
        Value::Array(_) | Value::Object(_) => quote_yaml_string(&value.to_string()),
    }
}

fn quote_yaml_string(value: &str) -> String {
    if needs_yaml_quotes(value) {
        format!(
            "\"{}\"",
            value
                .replace('\\', "\\\\")
                .replace('"', "\\\"")
                .replace('\n', "\\n")
        )
    } else {
        value.to_owned()
    }
}

pub fn needs_yaml_quotes(value: &str) -> bool {
    if value.is_empty() {
        return true;
    }
    if value
        .chars()
        .any(|ch| ch.is_whitespace() || "{}[]&*#?|>!%@`'\",:".contains(ch))
    {
        return true;
    }
    if matches!(
        value.to_ascii_lowercase().as_str(),
        "null" | "true" | "false" | "yes" | "no" | "on" | "off"
    ) {
        return true;
    }
    // Integers, floats, and ISO dates are re-parsed as non-strings by YAML.
    let bytes = value.as_bytes();
    if bytes.iter().all(|byte| byte.is_ascii_digit()) {
        return true;
    }
    if looks_like_yaml_number(value) || looks_like_yaml_timestamp(value) {
        return true;
    }
    false
}

fn looks_like_yaml_number(value: &str) -> bool {
    let rest = value.strip_prefix(['+', '-']).unwrap_or(value);
    if rest.is_empty() {
        return false;
    }
    if rest.eq_ignore_ascii_case(".inf")
        || rest.eq_ignore_ascii_case(".nan")
        || rest.eq_ignore_ascii_case("inf")
        || rest.eq_ignore_ascii_case("nan")
    {
        return true;
    }
    rest.parse::<f64>().is_ok() && rest.chars().any(|ch| ch.is_ascii_digit())
}

fn looks_like_yaml_timestamp(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() < 10 {
        return false;
    }
    bytes[0].is_ascii_digit()
        && bytes[1].is_ascii_digit()
        && bytes[2].is_ascii_digit()
        && bytes[3].is_ascii_digit()
        && bytes[4] == b'-'
        && bytes[5].is_ascii_digit()
        && bytes[6].is_ascii_digit()
        && bytes[7] == b'-'
        && bytes[8].is_ascii_digit()
        && bytes[9].is_ascii_digit()
}

#[cfg(test)]
mod tests {
    use super::{quote_yaml_string, to_yaml, yaml_key};
    use serde_json::json;

    #[test]
    fn yaml_keeps_boolean_looking_strings_and_odd_keys() {
        let text = to_yaml(
            &json!({
                "flag": "true",
                "off": "no",
                "user:name": "a b",
                "ok": "plain"
            }),
            0,
        );
        assert!(text.contains("flag: \"true\""), "{text}");
        assert!(text.contains("off: \"no\""), "{text}");
        assert!(text.contains("\"user:name\": \"a b\""), "{text}");
        assert!(text.contains("ok: plain"), "{text}");
        assert_eq!(yaml_key("user:name"), "\"user:name\"");
        assert_eq!(quote_yaml_string("TRUE"), "\"TRUE\"");
        assert_eq!(quote_yaml_string("123"), "\"123\"");
        assert_eq!(quote_yaml_string("2020-01-01"), "\"2020-01-01\"");
        assert_eq!(quote_yaml_string("1.5"), "\"1.5\"");
        assert_eq!(quote_yaml_string("plain"), "plain");
    }
}
