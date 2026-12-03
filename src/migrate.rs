//! Converts a declarative EasyYapi `.easy.api.config` into EasyApi YAML.
//!
//! Groovy, JavaScript, and bracket filters are reported and never executed.
//! The original file is not modified.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Migration {
    pub yaml: String,
    pub converted: usize,
    pub partial: usize,
    pub unsupported: Vec<String>,
}

pub fn migrate_properties(text: &str) -> Migration {
    let mut fields = Vec::new();
    let mut types = Vec::new();
    let mut endpoints = Vec::new();
    let mut unsupported = Vec::new();
    let mut converted = 0;
    let mut partial = 0;
    for (number, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with('!') && !line.contains('=')
        {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            unsupported.push(format!("line {}: not a key=value rule", number + 1));
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        if value.starts_with("groovy:") || key.contains("groovy:") || value.contains("groovy:") {
            unsupported.push(format!(
                "line {}: Groovy is not executed ({key}={value})",
                number + 1
            ));
            continue;
        }
        if key.contains('[') || value.starts_with('$') {
            unsupported.push(format!(
                "line {}: filters are not converted ({key}={value})",
                number + 1
            ));
            continue;
        }
        match key {
            "json.rule.field.ignore" | "field.ignore" => {
                push_unique(&mut fields, value);
                converted += 1;
            }
            "param.ignore" if !value.contains('(') && !value.contains(' ') => {
                endpoints.push(format!("# parameter type ignored: {value}"));
                partial += 1;
            }
            "json.rule.type" | "type.mapping" => {
                if let Some((java, spec)) = value.split_once(':') {
                    types.push((java.trim().to_owned(), spec.trim().to_owned()));
                    converted += 1;
                } else {
                    unsupported.push(format!(
                        "line {}: type rule needs javaType:schema ({value})",
                        number + 1
                    ));
                }
            }
            "api.name" | "field.description" | "api.tag" | "json.rule.field.require" => {
                partial += 1;
                unsupported.push(format!(
                    "line {}: `{key}` is kept as a comment because it needs a class filter to be unambiguous ({value})",
                    number + 1
                ));
            }
            _ => unsupported.push(format!("line {}: unsupported key `{key}`", number + 1)),
        }
    }
    let mut yaml =
        String::from("# Converted from .easy.api.config. The original file was not changed.\n");
    if !fields.is_empty() {
        yaml.push_str("ignoreFields:\n");
        for field in &fields {
            yaml.push_str(&format!("  - {field}\n"));
        }
    }
    if !types.is_empty() {
        yaml.push_str("typeMappings:\n");
        for (java, spec) in &types {
            yaml.push_str(&format!("  {java}: {spec}\n"));
        }
    }
    if !endpoints.is_empty() || unsupported.iter().any(|item| item.contains("comment")) {
        yaml.push_str("# Review these rules by hand:\n");
        for line in &endpoints {
            yaml.push_str(line);
            yaml.push('\n');
        }
    }
    Migration {
        yaml,
        converted,
        partial,
        unsupported,
    }
}

fn push_unique(into: &mut Vec<String>, value: &str) {
    if !value.is_empty() && !into.iter().any(|item| item == value) {
        into.push(value.to_owned());
    }
}

pub fn report(migration: &Migration) -> String {
    format!(
        "Rule migration\n\nConverted: {}\nPartial: {}\nUnsupported: {}\n\n{}",
        migration.converted,
        migration.partial,
        migration.unsupported.len(),
        migration
            .unsupported
            .iter()
            .map(|line| format!("- {line}"))
            .collect::<Vec<_>>()
            .join("\n")
    )
}
