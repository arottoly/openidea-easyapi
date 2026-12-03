//! Compare EasyApi against a dump produced by real Spring Framework 6.2.8.
//!
//! Regenerate the dump with:
//! `mvn -f testdata/spring628/oracle-src/pom.xml -q package exec:java \
//!   -Dexec.args="$PWD/testdata/spring628/oracle.json"`

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use serde_json::Value;

use crate::config::Config;
use crate::java::analyze;
use crate::model::HttpMethod;
use crate::spring::{combine_paths, effective_methods, split_template};

fn oracle() -> Value {
    let text = include_str!("../testdata/spring628/oracle.json");
    let value: Value = serde_json::from_str(text).expect("oracle.json");
    assert_eq!(value["springVersion"], "6.2.8");
    value
}

fn parse_verb(name: &str) -> HttpMethod {
    HttpMethod::from_enum_constant(name).unwrap_or_else(|| panic!("unknown verb {name}"))
}

fn verb_name(method: HttpMethod) -> &'static str {
    method.as_str()
}

fn normalize_export_path(path: &str) -> String {
    if path.is_empty() {
        return "/".to_owned();
    }
    let (plain, _) = split_template(path);
    if plain.starts_with('/') {
        plain
    } else {
        format!("/{plain}")
    }
}

fn string_list(value: &Value) -> Vec<String> {
    value
        .as_array()
        .unwrap_or(&Vec::new())
        .iter()
        .map(|item| item.as_str().unwrap_or("").to_owned())
        .collect()
}

fn listed<'a>(method: &'a [String], class: &'a [String]) -> &'a [String] {
    if method.is_empty() { class } else { method }
}

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("testdata/spring628/fixtures")
}

fn empty_load(_: &str) -> Vec<(String, String)> {
    Vec::new()
}

#[test]
fn path_combine_matches_spring_framework_6_2_8() {
    let mut failures = Vec::new();
    for row in oracle()["pathCombines"].as_array().unwrap() {
        let class_path = row["classPath"].as_str().unwrap();
        let method_path = row["methodPath"].as_str().unwrap();
        let spring_ok = row["ok"].as_bool().unwrap();
        match (spring_ok, combine_paths(class_path, method_path)) {
            (true, Ok(actual)) => {
                let spring = row["path"].as_str().unwrap_or("");
                // PathPattern.combine("", "") is "". RequestMappingInfo turns both-empty
                // into "" and "/". EasyApi exports the root as "/".
                let expected =
                    if (class_path.is_empty() && method_path.is_empty()) || spring.is_empty() {
                        "/".to_owned()
                    } else if spring.starts_with('/') {
                        spring.to_owned()
                    } else {
                        format!("/{spring}")
                    };
                if actual != expected {
                    failures.push(format!(
                        "path {class_path:?} + {method_path:?}: spring={expected:?} easyapi={actual:?}"
                    ));
                }
            }
            (false, Err(_)) => {
                // Spring may throw IllegalArgumentException, PatternParseException, or
                // StringIndexOutOfBoundsException for illegal catch-all combines. EasyApi
                // only needs to reject the same inputs.
            }
            (true, Err(actual)) => failures.push(format!(
                "spring ok for {class_path:?} + {method_path:?} => {:?}, easyapi erred: {actual}",
                row["path"]
            )),
            (false, Ok(actual)) => failures.push(format!(
                "spring erred for {class_path:?} + {method_path:?}: {:?}, easyapi={actual:?}",
                row["error"]
            )),
        }
    }
    assert!(
        failures.is_empty(),
        "{} path mismatches:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn method_combine_matches_spring_framework_6_2_8() {
    let mut failures = Vec::new();
    for row in oracle()["methodCombines"].as_array().unwrap() {
        let class_names = string_list(&row["classMethods"]);
        let method_names = string_list(&row["methodMethods"]);
        let expected = string_list(&row["combined"]);
        let class: Vec<_> = class_names.iter().map(|name| parse_verb(name)).collect();
        let method: Vec<_> = method_names.iter().map(|name| parse_verb(name)).collect();
        let actual: Vec<_> = effective_methods(&class, &method)
            .into_iter()
            .map(verb_name)
            .map(str::to_owned)
            .collect();
        if actual != expected {
            failures.push(format!(
                "methods {class_names:?} + {method_names:?}: spring={expected:?} easyapi={actual:?}"
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} method mismatches:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn media_combine_matches_spring_framework_6_2_8() {
    let mut failures = Vec::new();
    for row in oracle()["mediaCombines"].as_array().unwrap() {
        let kind = row["kind"].as_str().unwrap();
        let class = string_list(&row["class"]);
        let method = string_list(&row["method"]);
        let expected = string_list(&row["combined"]);
        let actual = listed(&method, &class).to_vec();
        if actual != expected {
            failures.push(format!(
                "{kind} {class:?} + {method:?}: spring={expected:?} easyapi={actual:?}"
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} media mismatches:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn handler_mappings_match_spring_framework_6_2_8() {
    let data = oracle();
    let dir = fixtures_dir();
    let mut failures = Vec::new();
    let mut by_controller: BTreeMap<String, Vec<&Value>> = BTreeMap::new();
    for row in data["handlerMappings"].as_array().unwrap() {
        by_controller
            .entry(row["controller"].as_str().unwrap().to_owned())
            .or_default()
            .push(row);
    }

    for (controller, rows) in by_controller {
        let path = dir.join(format!("{controller}.java"));
        let source = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
        let class_line = source
            .lines()
            .position(|line| line.contains(&format!("class {controller}")))
            .expect("class line") as u32;
        let class_col = source
            .lines()
            .nth(class_line as usize)
            .unwrap()
            .find("class")
            .unwrap() as u32
            + 6;
        let api = analyze(
            &format!("/repo/{controller}.java"),
            &source,
            Some((class_line, class_col)),
            &Config::default(),
            &mut empty_load,
        )
        .unwrap_or_else(|error| panic!("{controller}: {error}"));

        let mut easy: BTreeMap<String, (BTreeSet<String>, Vec<String>, String, String)> =
            BTreeMap::new();
        for operation in &api.operations {
            easy.insert(
                operation.method_name.clone(),
                (
                    operation
                        .paths
                        .iter()
                        .map(|path| normalize_export_path(path))
                        .collect(),
                    operation
                        .http_methods
                        .iter()
                        .copied()
                        .map(verb_name)
                        .map(str::to_owned)
                        .collect(),
                    operation.body_content.clone(),
                    operation.response_content.clone(),
                ),
            );
        }

        for row in rows {
            let handler = row["handler"].as_str().unwrap();
            let Some((paths, methods, body_content, response_content)) = easy.get(handler) else {
                failures.push(format!(
                    "{controller}.{handler} missing from EasyApi; have {:?}",
                    easy.keys().collect::<Vec<_>>()
                ));
                continue;
            };
            let spring_paths: BTreeSet<String> = string_list(&row["paths"])
                .iter()
                .map(|path| normalize_export_path(path))
                .collect();
            if paths != &spring_paths {
                failures.push(format!(
                    "{controller}.{handler} paths: spring={spring_paths:?} easyapi={paths:?}"
                ));
            }
            let spring_methods = string_list(&row["methods"]);
            if methods != &spring_methods {
                failures.push(format!(
                    "{controller}.{handler} methods: spring={spring_methods:?} easyapi={methods:?}"
                ));
            }

            let spring_consumes = string_list(&row["consumes"]);
            if spring_consumes.len() == 1 {
                let expected = &spring_consumes[0];
                if body_content != expected && !body_content.is_empty() {
                    failures.push(format!(
                        "{controller}.{handler} consumes: spring={expected:?} easyapi={body_content:?}"
                    ));
                }
            }
            let spring_produces = string_list(&row["produces"]);
            if spring_produces.len() == 1 {
                let expected = &spring_produces[0];
                if response_content != expected {
                    failures.push(format!(
                        "{controller}.{handler} produces: spring={expected:?} easyapi={response_content:?}"
                    ));
                }
            }

            if !string_list(&row["params"]).is_empty()
                && !api
                    .warnings
                    .iter()
                    .any(|warning| warning.contains("`params`"))
            {
                failures.push(format!(
                    "{controller}.{handler} expected a params warning for {:?}",
                    string_list(&row["params"])
                ));
            }
            if !string_list(&row["headers"]).is_empty()
                && !api
                    .warnings
                    .iter()
                    .any(|warning| warning.contains("`headers`"))
            {
                failures.push(format!(
                    "{controller}.{handler} expected a headers warning for {:?}",
                    string_list(&row["headers"])
                ));
            }
        }
    }

    assert!(
        failures.is_empty(),
        "{} handler mismatches:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn spring_path_pattern_docs_cases_are_covered_by_oracle() {
    let data = oracle();
    let paths = data["pathCombines"].as_array().unwrap();
    let needed = [
        ("", ""),
        ("/hotels/*", "booking"),
        ("/*.html", "/hotel"),
        ("/*.html", "/*.txt"),
        ("/projects/*.html", "/spring-framework.html"),
        ("/projects/*.html", "/spring-framework.*"),
        ("/*", "/"),
        ("/**", "/"),
    ];
    for (class_path, method_path) in needed {
        assert!(
            paths
                .iter()
                .any(|row| { row["classPath"] == class_path && row["methodPath"] == method_path }),
            "oracle missing {class_path:?} + {method_path:?}"
        );
    }
    let handlers = data["handlerMappings"].as_array().unwrap();
    assert!(handlers.iter().any(|row| {
        row["controller"] == "ClassGetPostMethodPost"
            && row["handler"] == "create"
            && string_list(&row["methods"]) == ["GET", "POST"]
    }));
    assert!(handlers.iter().any(|row| {
        row["controller"] == "InheritedPost"
            && row["handler"] == "ping"
            && string_list(&row["methods"]) == ["POST"]
    }));
}
