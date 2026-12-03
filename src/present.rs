//! Text the user copies or inspects. All of it comes from the parsed API.

use serde_json::Value;

use crate::config::{Config, Profile, Wrapper};
use crate::model::{ApiFile, HttpMethod, Operation, ParamIn, Schema, SchemaBody};

pub fn api_paths(operation: &Operation) -> String {
    operation.paths.join("\n")
}

pub fn full_url(operation: &Operation, config: &Config) -> String {
    operation
        .paths
        .iter()
        .map(|path| join_url(&config.server, &config.context_path, path))
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn join_url(server: &str, context: &str, path: &str) -> String {
    let server = server.trim_end_matches('/');
    let context = normalize_prefix(context);
    let path = if path.starts_with('/') {
        path.to_owned()
    } else {
        format!("/{path}")
    };
    let prefix = if context.is_empty() || server.ends_with(&context) {
        server.to_owned()
    } else {
        format!("{server}{context}")
    };
    let path = if !context.is_empty() && path.starts_with(&context) {
        path[context.len()..].to_owned()
    } else {
        path
    };
    format!("{prefix}{path}")
}

fn normalize_prefix(context: &str) -> String {
    let context = context.trim();
    if context.is_empty() || context == "/" {
        return String::new();
    }
    let context = context.trim_end_matches('/');
    if context.starts_with('/') {
        context.to_owned()
    } else {
        format!("/{context}")
    }
}

pub fn signature(operation: &Operation) -> String {
    let verb = if operation.http_methods.is_empty() {
        "*".to_owned()
    } else {
        operation
            .http_methods
            .iter()
            .map(HttpMethod::as_str)
            .collect::<Vec<_>>()
            .join(", ")
    };
    let path = if operation.paths.is_empty() {
        "/".to_owned()
    } else {
        operation.paths.join(", ")
    };
    let mut out = format!("{verb} {path}\n\n{}", operation.summary);
    if !operation.description.is_empty() {
        out.push_str("\n\n");
        out.push_str(&operation.description);
    }
    let mut groups = [
        (ParamIn::Path, "Path"),
        (ParamIn::Query, "Query"),
        (ParamIn::Header, "Header"),
        (ParamIn::Cookie, "Cookie"),
    ];
    for (location, title) in &mut groups {
        let params: Vec<_> = operation
            .parameters
            .iter()
            .filter(|parameter| parameter.location == *location)
            .collect();
        if params.is_empty() {
            continue;
        }
        out.push_str(&format!("\n\n{title}:"));
        for parameter in params {
            out.push_str(&format!(
                "\n  {}: {}",
                parameter.name,
                schema_word(&parameter.schema)
            ));
        }
    }
    out.push_str("\n\nResponse:\n  ");
    if operation.response_type.is_empty() {
        out.push_str(
            &operation
                .response
                .as_ref()
                .map(schema_word)
                .unwrap_or_else(|| "void".into()),
        );
    } else {
        out.push_str(&operation.response_type);
    }
    if !operation.throws.is_empty() {
        out.push_str("\n\nThrows (not an HTTP status):");
        for item in &operation.throws {
            out.push_str("\n  ");
            out.push_str(item);
        }
    }
    out.push('\n');
    out
}

fn schema_word(schema: &Schema) -> String {
    match schema {
        Schema::Ref(name) => name.clone(),
        Schema::Inline(inline) => match &inline.body {
            SchemaBody::String => "string".into(),
            SchemaBody::Integer => "integer".into(),
            SchemaBody::Number => "number".into(),
            SchemaBody::Boolean => "boolean".into(),
            SchemaBody::Enum(_) => "string".into(),
            SchemaBody::Array(_) => "array".into(),
            SchemaBody::Map(_) | SchemaBody::Object { .. } => "object".into(),
            SchemaBody::Unresolved(name) => name.clone(),
        },
    }
}

/// Copies the configured wrapper's data field. A `data` field alone is not a wrapper.
pub fn response_data(
    operation: &Operation,
    api: &ApiFile,
    wrappers: &[Wrapper],
) -> Result<String, String> {
    let Some(schema) = &operation.response else {
        return Err("this API has no response body to unwrap".into());
    };
    let wrapper = wrappers
        .iter()
        .find(|wrapper| type_matches(&wrapper.type_name, &operation.response_type));
    let Some(wrapper) = wrapper else {
        return Err(
            "this response is not a configured wrapper. Set response.wrappers with the wrapper type and data-path."
                .into(),
        );
    };
    let object = object_fields(schema, api).ok_or_else(|| {
        format!(
            "`{}` is configured as a wrapper, but its schema is not an object",
            wrapper.type_name
        )
    })?;
    let field = object.iter().find(|field| field.0 == wrapper.data_path);
    let Some((_, child)) = field else {
        return Err(format!(
            "`{}` has no `{}` field to unwrap",
            wrapper.type_name, wrapper.data_path
        ));
    };
    let (text, _) = crate::export::rendered_example(child, api);
    Ok(text)
}

fn type_matches(configured: &str, actual: &str) -> bool {
    if actual.is_empty() {
        return false;
    }
    let actual_outer = actual.split('<').next().unwrap_or(actual).trim();
    configured == actual
        || configured == actual_outer
        || configured.ends_with(&format!(".{actual_outer}"))
        || actual_outer.ends_with(&format!(".{configured}"))
}

fn object_fields<'a>(schema: &'a Schema, api: &'a ApiFile) -> Option<Vec<(&'a str, &'a Schema)>> {
    let inline = match schema {
        Schema::Ref(name) => match api.schemas.get(name)? {
            Schema::Inline(inline) => inline,
            Schema::Ref(_) => return None,
        },
        Schema::Inline(inline) => inline,
    };
    match &inline.body {
        SchemaBody::Object { fields } => Some(
            fields
                .iter()
                .map(|field| (field.name.as_str(), &field.schema))
                .collect(),
        ),
        _ => None,
    }
}

pub fn category_of(
    package_name: &str,
    class_name: &str,
    path: &str,
    module_name: &str,
    profile: &Profile,
) -> String {
    let strategy = if profile.category_strategy.is_empty() {
        "controller"
    } else {
        profile.category_strategy.as_str()
    };
    let raw = match strategy {
        "package" => {
            let package_name = package_name
                .strip_prefix(&profile.strip_prefix)
                .unwrap_or(package_name)
                .trim_matches('.');
            package_name.replace('.', "/")
        }
        "module" => module_name.to_owned(),
        "path" => path.trim_matches('/').to_owned(),
        "controller" => class_name.to_owned(),
        other => other.to_owned(),
    };
    alias_path(&raw, &profile.aliases)
}

pub fn category_from_config(
    package_name: &str,
    class_name: &str,
    path: &str,
    module_name: &str,
    config: &Config,
) -> String {
    if config.category_strategy.is_empty() {
        return String::new();
    }
    let profile = Profile {
        id: String::new(),
        name: String::new(),
        platform: String::new(),
        server: String::new(),
        project_id: String::new(),
        token_ref: String::new(),
        priority: 0,
        paths: Vec::new(),
        packages: Vec::new(),
        modules: Vec::new(),
        methods: Vec::new(),
        strategy: String::new(),
        category_strategy: config.category_strategy.clone(),
        strip_prefix: config.category_strip.clone(),
        aliases: config.category_aliases.clone(),
    };
    category_of(package_name, class_name, path, module_name, &profile)
}

fn alias_path(raw: &str, aliases: &std::collections::BTreeMap<String, String>) -> String {
    if raw.is_empty() {
        return raw.to_owned();
    }
    raw.split('/')
        .map(|part| aliases.get(part).map(String::as_str).unwrap_or(part))
        .collect::<Vec<_>>()
        .join("/")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Error,
    Warning,
    Info,
}

pub fn diagnostic_level(message: &str) -> Level {
    let lower = message.to_ascii_lowercase();
    if lower.starts_with("skipped `")
        || lower.contains("could not be resolved")
        || lower.contains("refers to itself") && lower.contains("constant")
        || lower.contains("syntax error")
        || lower.contains("was not applied")
    {
        Level::Error
    } else if lower.contains("unresolved")
        || lower.contains("not in the project")
        || lower.contains("stand-in")
        || lower.contains("cannot")
        || lower.contains("ambiguous")
    {
        Level::Warning
    } else {
        Level::Info
    }
}

pub fn inspect(api: &ApiFile) -> String {
    let mut out = String::from("# EasyApi inspect\n\n");
    if api.operations.is_empty() {
        out.push_str(
            "No endpoint was selected. A data type can still be previewed from Fields to…\n\n",
        );
    }
    for operation in &api.operations {
        out.push_str(&format!("## {}\n\n", operation.urls.join(", ")));
        out.push_str(&format!("- File: `{}`\n", operation.file));
        out.push_str(&format!(
            "- Position: {}:{}\n",
            operation.start_line + 1,
            operation.start_column + 1
        ));
        if operation.outbound {
            out.push_str(
                "- Kind: outbound Feign client. It is not uploaded with server controllers.\n",
            );
        }
        if !operation.package_name.is_empty() {
            out.push_str(&format!("- Package: `{}`\n", operation.package_name));
        }
        if !operation.module_name.is_empty() {
            out.push_str(&format!("- Module: `{}`\n", operation.module_name));
        }
        out.push('\n');
    }
    if api.warnings.is_empty() {
        out.push_str("No diagnostics.\n");
        return out;
    }
    out.push_str("## Diagnostics\n\n");
    for (index, warning) in api.warnings.iter().enumerate() {
        let level = diagnostic_level(warning);
        let code = format!("E{:04}", index + 1);
        let label = match level {
            Level::Error => "ERROR",
            Level::Warning => "WARNING",
            Level::Info => "INFO",
        };
        out.push_str(&format!("- [{label}] {code}: {warning}\n"));
    }
    out.push_str(
        "\nAn ERROR blocks upload. A WARNING can be confirmed. A path that failed to parse is returned as an error and is not uploaded by ignoring the warning.\n",
    );
    out
}

pub fn blocks_upload(api: &ApiFile) -> bool {
    api.warnings
        .iter()
        .any(|warning| diagnostic_level(warning) == Level::Error)
}

/// Pick a platform link from an upload response. Only hosts under Apifox or the
/// configured upload base are accepted, so a phishing URL in JSON is not opened.
pub fn find_returned_url(body: &str, request_body: &str, allowed_bases: &[&str]) -> Option<String> {
    let value: Value = serde_json::from_str(body).ok()?;
    let mut found = None;
    walk_url(&value, &mut found, allowed_bases);
    found.filter(|url| !request_body.contains(url))
}

fn walk_url(value: &Value, found: &mut Option<String>, allowed_bases: &[&str]) {
    if found.is_some() {
        return;
    }
    match value {
        Value::String(text) if text.starts_with("https://") || text.starts_with("http://") => {
            if url_host_allowed(text, allowed_bases) {
                *found = Some(text.clone());
            }
        }
        Value::Array(items) => {
            for item in items {
                walk_url(item, found, allowed_bases);
            }
        }
        Value::Object(map) => {
            for (key, child) in map {
                if key == "input" || key == "json" {
                    continue;
                }
                walk_url(child, found, allowed_bases);
            }
        }
        _ => {}
    }
}

/// Whether a saved or returned remote link may be opened or remembered.
pub fn remote_link_allowed(url: &str, allowed_bases: &[&str]) -> bool {
    url_host_allowed(url, allowed_bases)
}

fn url_host_allowed(url: &str, allowed_bases: &[&str]) -> bool {
    let Some(host) = url_host(url) else {
        return false;
    };
    let host = host.to_ascii_lowercase();
    if host == "apifox.com"
        || host.ends_with(".apifox.com")
        || host == "apifox.cn"
        || host.ends_with(".apifox.cn")
    {
        return true;
    }
    for base in allowed_bases {
        if let Some(base_host) = url_host(base)
            && host == base_host.to_ascii_lowercase()
        {
            return true;
        }
    }
    false
}

fn url_host(url: &str) -> Option<&str> {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let hostport = rest.split(['/', '?', '#']).next()?;
    let hostport = hostport.rsplit('@').next()?;
    if hostport.starts_with('[') {
        let end = hostport.find(']')?;
        Some(&hostport[1..end])
    } else {
        hostport.split(':').next()
    }
}

pub fn upload_counters(body: &str) -> Option<String> {
    let value: Value = serde_json::from_str(body).ok()?;
    let counters = value
        .pointer("/data/counters")
        .or_else(|| value.get("counters"))
        .or_else(|| value.pointer("/data"))?;
    let mut parts = Vec::new();
    for key in [
        "endpointCreated",
        "endpointUpdated",
        "endpointFailed",
        "created",
        "updated",
        "skipped",
        "failed",
    ] {
        if let Some(count) = counters.get(key).and_then(Value::as_i64) {
            parts.push(format!("{key}: {count}"));
        }
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join(", "))
    }
}
