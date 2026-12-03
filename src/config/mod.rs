//! Project `.easy-api.yaml`.
//!
//! Tokens are not fields of this file. Apifox and YApi credentials stay in
//! OpenIDEA's secret store (`apifox-token`, `yapi-token`).

use std::collections::BTreeMap;

/// Rules applied while parsing. Missing keys keep the defaults.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub title: String,
    pub version: String,
    pub server: String,
    pub group: String,
    pub ignore_types: Vec<String>,
    pub ignore_fields: Vec<String>,
    pub ignore_operations: Vec<String>,
    /// Java type name to a schema kind: `string`, `integer`, `number`, `boolean`,
    /// or `string:date-time`.
    pub type_mappings: BTreeMap<String, String>,
    pub headers: Vec<(String, String)>,
    /// Simple names of annotations that mark an authenticated operation.
    pub auth_annotations: Vec<String>,
    pub apifox_project_id: String,
    pub apifox_overwrite: String,
    pub yapi_server: String,
    pub yapi_merge: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            title: "API".into(),
            version: "0.0.0".into(),
            server: "http://localhost:8080".into(),
            group: String::new(),
            ignore_types: default_ignored_types(),
            ignore_fields: vec!["serialVersionUID".into()],
            ignore_operations: Vec::new(),
            type_mappings: BTreeMap::new(),
            headers: Vec::new(),
            auth_annotations: Vec::new(),
            apifox_project_id: String::new(),
            apifox_overwrite: "AUTO_MERGE".into(),
            yapi_server: String::new(),
            yapi_merge: "good".into(),
        }
    }
}

impl Config {
    pub fn ignores_type(&self, name: &str) -> bool {
        self.ignore_types
            .iter()
            .any(|ignored| ignored == name || ignored.rsplit('.').next() == Some(name))
    }

    pub fn ignores_field(&self, name: &str) -> bool {
        self.ignore_fields.iter().any(|ignored| ignored == name)
    }

    pub fn ignores_operation(&self, class_name: &str, method_name: &str) -> bool {
        let id = format!("{class_name}.{method_name}");
        self.ignore_operations
            .iter()
            .any(|ignored| ignored == &id || ignored == method_name)
    }
}

pub fn default_ignored_types() -> Vec<String> {
    [
        "HttpServletRequest",
        "HttpServletResponse",
        "ServletRequest",
        "ServletResponse",
        "HttpSession",
        "BindingResult",
        "Errors",
        "Model",
        "ModelMap",
        "RedirectAttributes",
        "Principal",
        "Authentication",
        "Locale",
        "InputStream",
        "OutputStream",
        "Reader",
        "Writer",
        "UriComponentsBuilder",
        "WebRequest",
        "NativeWebRequest",
        "PushBuilder",
        "Pageable",
        "Sort",
        "SessionStatus",
        "ServerWebExchange",
        "ServerHttpRequest",
        "ServerHttpResponse",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect()
}

/// Reads the restricted YAML this plugin accepts: nested mappings, lists of
/// scalars, and comments. Anchors and multiline strings are rejected.
pub fn parse_yaml(text: &str) -> Result<Config, String> {
    let value = parse_value(text)?;
    let mut config = Config::default();
    let Some(root) = value.as_map() else {
        return Err(".easy-api.yaml must be a mapping".into());
    };
    if let Some(info) = root.get("info").and_then(Yaml::as_map) {
        if let Some(title) = info.get("title").and_then(Yaml::as_str) {
            config.title = title.to_owned();
        }
        if let Some(version) = info.get("version").and_then(Yaml::as_str) {
            config.version = version.to_owned();
        }
    }
    if let Some(server) = root.get("server").and_then(Yaml::as_str) {
        config.server = server.to_owned();
    }
    if let Some(group) = root.get("group").and_then(Yaml::as_str) {
        config.group = group.to_owned();
    }
    extend_strings(&mut config.ignore_types, root.get("ignoreTypes"));
    extend_strings(&mut config.ignore_fields, root.get("ignoreFields"));
    extend_strings(&mut config.ignore_operations, root.get("ignoreOperations"));
    extend_strings(&mut config.auth_annotations, root.get("authAnnotations"));
    if let Some(mappings) = root.get("typeMappings").and_then(Yaml::as_map) {
        for (key, value) in mappings {
            let Some(value) = value.as_str() else {
                return Err(format!("typeMappings.{key} must be a string"));
            };
            config.type_mappings.insert(key.clone(), value.to_owned());
        }
    }
    if let Some(headers) = root.get("headers").and_then(Yaml::as_list) {
        for header in headers {
            let Some(header) = header.as_map() else {
                return Err("each headers entry must be a mapping with name and value".into());
            };
            let name = header
                .get("name")
                .and_then(Yaml::as_str)
                .ok_or("a header is missing name")?;
            let value = header
                .get("value")
                .and_then(Yaml::as_str)
                .ok_or("a header is missing value")?;
            config.headers.push((name.to_owned(), value.to_owned()));
        }
    }
    if let Some(apifox) = root.get("apifox").and_then(Yaml::as_map) {
        if let Some(id) = apifox.get("projectId").and_then(Yaml::as_str) {
            config.apifox_project_id = id.to_owned();
        }
        if let Some(mode) = apifox.get("overwrite").and_then(Yaml::as_str) {
            config.apifox_overwrite = mode.to_owned();
        }
    }
    if let Some(yapi) = root.get("yapi").and_then(Yaml::as_map) {
        if let Some(server) = yapi.get("server").and_then(Yaml::as_str) {
            config.yapi_server = server.to_owned();
        }
        if let Some(merge) = yapi.get("merge").and_then(Yaml::as_str) {
            config.yapi_merge = merge.to_owned();
        }
    }
    Ok(config)
}

fn extend_strings(into: &mut Vec<String>, value: Option<&Yaml>) {
    let Some(list) = value.and_then(Yaml::as_list) else {
        return;
    };
    for item in list {
        if let Some(text) = item.as_str()
            && !into.iter().any(|existing| existing == text)
        {
            into.push(text.to_owned());
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Yaml {
    Scalar(String),
    List(Vec<Yaml>),
    Map(BTreeMap<String, Yaml>),
}

impl Yaml {
    fn as_str(&self) -> Option<&str> {
        match self {
            Self::Scalar(value) => Some(value),
            _ => None,
        }
    }

    fn as_list(&self) -> Option<&[Yaml]> {
        match self {
            Self::List(values) => Some(values),
            _ => None,
        }
    }

    fn as_map(&self) -> Option<&BTreeMap<String, Yaml>> {
        match self {
            Self::Map(values) => Some(values),
            _ => None,
        }
    }
}

fn parse_value(text: &str) -> Result<Yaml, String> {
    let mut lines = Vec::new();
    for (number, raw) in text.lines().enumerate() {
        let code = raw.split('#').next().unwrap_or("");
        if code.trim().is_empty() {
            continue;
        }
        let indent = code.chars().take_while(|ch| *ch == ' ').count();
        if code.contains('\t') {
            return Err(format!(
                "line {}: tabs are not allowed in .easy-api.yaml",
                number + 1
            ));
        }
        lines.push((number + 1, indent, code.trim().to_owned()));
    }
    let mut index = 0;
    parse_block(&lines, 0, &mut index)
}

fn parse_block(
    lines: &[(usize, usize, String)],
    indent: usize,
    index: &mut usize,
) -> Result<Yaml, String> {
    if *index >= lines.len() {
        return Ok(Yaml::Map(BTreeMap::new()));
    }
    let first = &lines[*index].2;
    if first.starts_with("- ") || first == "-" {
        let mut items = Vec::new();
        while *index < lines.len() && lines[*index].1 == indent && lines[*index].2.starts_with("- ")
        {
            let (number, _, text) = &lines[*index];
            let item = text[2..].trim();
            *index += 1;
            if item.is_empty() {
                items.push(parse_block(lines, indent + 2, index)?);
            } else if item.contains(':') && !item.starts_with('"') && !item.starts_with('\'') {
                let mut nested = Vec::new();
                nested.push((*number, indent + 2, item.to_owned()));
                while *index < lines.len() && lines[*index].1 > indent {
                    nested.push(lines[*index].clone());
                    *index += 1;
                }
                let mut nested_index = 0;
                items.push(parse_block(&nested, indent + 2, &mut nested_index)?);
            } else {
                items.push(Yaml::Scalar(unquote(item)));
            }
        }
        return Ok(Yaml::List(items));
    }
    let mut map = BTreeMap::new();
    while *index < lines.len() && lines[*index].1 == indent {
        let (number, _, text) = &lines[*index];
        let Some((key, rest)) = text.split_once(':') else {
            return Err(format!("line {number}: expected key: value"));
        };
        let key = unquote(key.trim());
        if key.is_empty() {
            return Err(format!("line {number}: empty key"));
        }
        let rest = rest.trim();
        *index += 1;
        let value = if rest.is_empty() {
            if *index < lines.len() && lines[*index].1 > indent {
                parse_block(lines, lines[*index].1, index)?
            } else {
                Yaml::Scalar(String::new())
            }
        } else if rest.starts_with('[') && rest.ends_with(']') {
            let inner = &rest[1..rest.len() - 1];
            let items = if inner.trim().is_empty() {
                Vec::new()
            } else {
                inner
                    .split(',')
                    .map(|item| Yaml::Scalar(unquote(item.trim())))
                    .collect()
            };
            Yaml::List(items)
        } else {
            Yaml::Scalar(unquote(rest))
        };
        map.insert(key, value);
    }
    Ok(Yaml::Map(map))
}

fn unquote(text: &str) -> String {
    let text = text.trim();
    if text.len() >= 2 {
        let bytes = text.as_bytes();
        if (bytes[0] == b'"' && bytes[text.len() - 1] == b'"')
            || (bytes[0] == b'\'' && bytes[text.len() - 1] == b'\'')
        {
            return text[1..text.len() - 1].to_owned();
        }
    }
    text.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_project_rules() {
        let config = parse_yaml(
            r#"
info:
  title: Shop
  version: "1.2"
server: http://localhost:9090
ignoreTypes:
  - Pageable
ignoreFields: [password]
typeMappings:
  com.example.Money: number
headers:
  - name: X-Tenant
    value: demo
authAnnotations: [PreAuthorize]
apifox:
  projectId: "42"
yapi:
  server: https://yapi.example.com
  merge: merge
"#,
        )
        .unwrap();
        assert_eq!(config.title, "Shop");
        assert_eq!(config.version, "1.2");
        assert_eq!(config.server, "http://localhost:9090");
        assert!(config.ignores_type("Pageable"));
        assert!(config.ignores_field("password"));
        assert_eq!(config.type_mappings["com.example.Money"], "number");
        assert_eq!(config.headers, vec![("X-Tenant".into(), "demo".into())]);
        assert_eq!(config.auth_annotations, vec![String::from("PreAuthorize")]);
        assert_eq!(config.apifox_project_id, "42");
        assert_eq!(config.yapi_server, "https://yapi.example.com");
        assert_eq!(config.yapi_merge, "merge");
    }
}
