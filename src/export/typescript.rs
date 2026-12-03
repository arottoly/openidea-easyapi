//! TypeScript types from the shared schema. This is not a second Java parser.

use std::collections::{BTreeMap, BTreeSet};

use crate::config::Config;
use crate::export::openapi::reachable;
use crate::model::{ApiFile, Schema, SchemaBody};

pub fn typescript(schema: &Schema, api: &ApiFile, config: &Config) -> String {
    let mut used = reachable(schema, &api.schemas);
    if let Schema::Ref(name) = schema {
        used.insert(name.clone());
    }
    if !config.typescript_dependencies
        && let Schema::Ref(name) = schema
    {
        used = BTreeSet::from([name.clone()]);
    }
    let mut out = String::new();
    if schema_has_integer(schema, api) {
        out.push_str("// JSON numbers are IEEE-754. Integer fields above 2^53 are not exact.\n");
        if config
            .typescript_mappings
            .values()
            .any(|value| value == "string")
        {
            out.push_str("// A typescript.type-mappings entry of string is applied only when that Java type is still a named schema.\n");
        }
        out.push('\n');
    }
    if !config.typescript_dependencies {
        out.push_str("// Dependencies were left undeclared because typescript.include-dependencies is false.\n\n");
    }
    let mut names = BTreeMap::new();
    for name in &used {
        names.insert(name.clone(), ts_type_name(name, &used));
    }
    let root_inline = !matches!(schema, Schema::Ref(_));
    if root_inline {
        out.push_str(&render_alias("Selection", schema, api, config, &names));
    }
    for name in &used {
        let Some(item) = api.schemas.get(name) else {
            continue;
        };
        let ts_name = names.get(name).map(String::as_str).unwrap_or(name);
        out.push_str(&render_decl(ts_name, name, item, api, config, &names));
        out.push('\n');
    }
    if out.is_empty() {
        out.push_str("export type Empty = Record<string, never>;\n");
    }
    out
}

fn render_decl(
    ts_name: &str,
    schema_name: &str,
    schema: &Schema,
    api: &ApiFile,
    config: &Config,
    names: &BTreeMap<String, String>,
) -> String {
    let params = api
        .type_params
        .get(schema_name)
        .map(|params| {
            if params.is_empty() {
                String::new()
            } else {
                format!("<{}>", params.join(", "))
            }
        })
        .unwrap_or_default();
    match schema {
        Schema::Inline(inline) => match &inline.body {
            SchemaBody::Enum(values) if config.typescript_enum != "enum" => {
                let arms = if values.is_empty() {
                    "never".into()
                } else {
                    values
                        .iter()
                        .map(|value| format!("\"{}\"", escape_string(value)))
                        .collect::<Vec<_>>()
                        .join(" | ")
                };
                format!("export type {ts_name}{params} = {arms};\n")
            }
            SchemaBody::Enum(values) => {
                let mut out = format!("export enum {ts_name} {{\n");
                let mut used = BTreeSet::new();
                for value in values {
                    let member = unique_enum_member(value, &mut used);
                    out.push_str(&format!("  {member} = \"{}\",\n", escape_string(value)));
                }
                out.push_str("}\n");
                out
            }
            SchemaBody::Object { fields } => {
                let keyword = if config.typescript_style == "type" {
                    "type"
                } else {
                    "interface"
                };
                let mut out = if keyword == "type" {
                    format!("export type {ts_name}{params} = {{\n")
                } else {
                    format!("export interface {ts_name}{params} {{\n")
                };
                for field in fields {
                    if config.typescript_comments
                        && let Some(description) = &field.description
                    {
                        out.push_str(&format!("  /** {} */\n", description.replace('\n', " ")));
                    }
                    let optional = if field.required { "" } else { "?" };
                    let mut ty = ts_of(&field.schema, api, config, names);
                    if field_nullable(&field.schema) {
                        ty = format!("{ty} | null");
                    }
                    out.push_str(&format!("  {}{optional}: {ty};\n", ts_prop(&field.name)));
                }
                out.push_str("}\n");
                out
            }
            _ => format!(
                "export type {ts_name}{params} = {};\n",
                ts_of(schema, api, config, names)
            ),
        },
        Schema::Ref(target) => format!("export type {ts_name}{params} = {target};\n"),
    }
}

fn render_alias(
    name: &str,
    schema: &Schema,
    api: &ApiFile,
    config: &Config,
    names: &BTreeMap<String, String>,
) -> String {
    format!(
        "export type {name} = {};\n\n",
        ts_of(schema, api, config, names)
    )
}

fn ts_of(
    schema: &Schema,
    api: &ApiFile,
    config: &Config,
    names: &BTreeMap<String, String>,
) -> String {
    match schema {
        Schema::Ref(name) => names
            .get(name)
            .cloned()
            .or_else(|| mapped_name(name, config))
            .unwrap_or_else(|| ts_type_name(name, &BTreeSet::new())),
        Schema::Inline(inline) => match &inline.body {
            SchemaBody::String => "string".into(),
            SchemaBody::Integer | SchemaBody::Number => "number".into(),
            SchemaBody::Boolean => "boolean".into(),
            SchemaBody::Enum(values) => {
                if values.is_empty() {
                    "never".into()
                } else {
                    values
                        .iter()
                        .map(|value| format!("\"{}\"", escape_string(value)))
                        .collect::<Vec<_>>()
                        .join(" | ")
                }
            }
            SchemaBody::Array(item) => {
                let inner = ts_of(item, api, config, names);
                if inner.contains('|') || inner.contains(' ') {
                    format!("({inner})[]")
                } else {
                    format!("{inner}[]")
                }
            }
            SchemaBody::Map(value) => {
                format!("Record<string, {}>", ts_of(value, api, config, names))
            }
            SchemaBody::Object { .. } => render_inline_object(schema, api, config, names),
            SchemaBody::Unresolved(name) => {
                mapped_name(name, config).unwrap_or_else(|| "unknown".into())
            }
        },
    }
}

fn render_inline_object(
    schema: &Schema,
    api: &ApiFile,
    config: &Config,
    names: &BTreeMap<String, String>,
) -> String {
    let Schema::Inline(inline) = schema else {
        return "unknown".into();
    };
    let SchemaBody::Object { fields } = &inline.body else {
        return "unknown".into();
    };
    let mut out = String::from("{\n");
    for field in fields {
        let optional = if field.required { "" } else { "?" };
        out.push_str(&format!(
            "  {}{optional}: {};\n",
            ts_prop(&field.name),
            ts_of(&field.schema, api, config, names)
        ));
    }
    out.push('}');
    out
}

fn mapped_name(name: &str, config: &Config) -> Option<String> {
    config
        .typescript_mappings
        .iter()
        .find(|(java, _)| *java == name || java.rsplit('.').next() == Some(name))
        .map(|(_, value)| value.clone())
}

fn field_nullable(schema: &Schema) -> bool {
    match schema {
        Schema::Inline(inline) => inline.nullable,
        Schema::Ref(_) => false,
    }
}

fn schema_has_integer(schema: &Schema, api: &ApiFile) -> bool {
    let mut seen = BTreeSet::new();
    has_integer(schema, api, &mut seen)
}

fn has_integer(schema: &Schema, api: &ApiFile, seen: &mut BTreeSet<String>) -> bool {
    match schema {
        Schema::Ref(name) => {
            if !seen.insert(name.clone()) {
                return false;
            }
            api.schemas
                .get(name)
                .is_some_and(|target| has_integer(target, api, seen))
        }
        Schema::Inline(inline) => match &inline.body {
            SchemaBody::Integer => true,
            SchemaBody::Array(item) | SchemaBody::Map(item) => has_integer(item, api, seen),
            SchemaBody::Object { fields } => fields
                .iter()
                .any(|field| has_integer(&field.schema, api, seen)),
            _ => false,
        },
    }
}

fn ts_type_name(name: &str, _used: &BTreeSet<String>) -> String {
    let clean: String = name
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '_' {
                ch
            } else {
                '_'
            }
        })
        .collect();
    if clean.is_empty() {
        "Type".into()
    } else if clean.starts_with(|ch: char| ch.is_ascii_digit()) {
        format!("T{clean}")
    } else {
        clean
    }
}

fn ts_prop(name: &str) -> String {
    if is_ident(name) {
        name.to_owned()
    } else {
        format!("\"{}\"", escape_string(name))
    }
}

fn is_ident(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(first) if first == '_' || first.is_ascii_alphabetic() => {
            chars.all(|ch| ch == '_' || ch.is_ascii_alphanumeric())
        }
        _ => false,
    }
}

fn unique_enum_member(value: &str, used: &mut BTreeSet<String>) -> String {
    let mut base: String = value
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '_' {
                ch
            } else {
                '_'
            }
        })
        .collect();
    if base.is_empty() || base.starts_with(|ch: char| ch.is_ascii_digit()) {
        base.insert(0, '_');
    }
    if is_ident(value) {
        base = value.to_owned();
    }
    if is_reserved_word(&base) {
        base = format!("_{base}");
    }
    let mut candidate = base.clone();
    let mut n = 2u32;
    while !used.insert(candidate.clone()) {
        candidate = format!("{base}_{n}");
        n += 1;
    }
    candidate
}

fn is_reserved_word(name: &str) -> bool {
    matches!(
        name,
        "break"
            | "case"
            | "catch"
            | "class"
            | "const"
            | "continue"
            | "debugger"
            | "default"
            | "delete"
            | "do"
            | "else"
            | "enum"
            | "export"
            | "extends"
            | "false"
            | "finally"
            | "for"
            | "function"
            | "if"
            | "import"
            | "in"
            | "instanceof"
            | "new"
            | "null"
            | "return"
            | "super"
            | "switch"
            | "this"
            | "throw"
            | "true"
            | "try"
            | "typeof"
            | "var"
            | "void"
            | "while"
            | "with"
            | "as"
            | "implements"
            | "interface"
            | "let"
            | "package"
            | "private"
            | "protected"
            | "public"
            | "static"
            | "yield"
            | "any"
            | "boolean"
            | "constructor"
            | "declare"
            | "get"
            | "module"
            | "require"
            | "number"
            | "set"
            | "string"
            | "symbol"
            | "type"
            | "from"
            | "of"
            | "async"
            | "await"
            | "namespace"
            | "keyof"
            | "readonly"
            | "unique"
            | "infer"
            | "override"
            | "satisfies"
            | "using"
    )
}

fn escape_string(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}
