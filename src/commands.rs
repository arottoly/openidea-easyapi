//! IDE commands. Every command parses on demand and then copies, exports, or uploads.

use crate::config::{self, Config};
use crate::export::{
    call_target, curl, http_request, json_schema, markdown, openapi_json, openapi_yaml,
    rendered_example, request_schema, sample_text_of,
};
use crate::integrations::{upload_apifox, upload_yapi};
use crate::java::analyze;
use crate::model::{ApiFile, Operation};
use openidea_plugin::{
    ContentTab, Error, HttpRequest, Invocation, Location, NotificationLevel, PickItem, Position,
    Range, endpoints::Endpoint, host,
};

pub fn run(id: &str, ctx: &Invocation, _arg: Option<&str>) -> Result<Option<String>, Error> {
    match id {
        "copy-api-url" => copy_urls(ctx),
        "copy-curl" => copy_curl(ctx),
        "copy-request-json" => copy_schema(ctx, true),
        "copy-response-json" => copy_schema(ctx, false),
        "copy-dto-json" => copy_focus(ctx, false),
        "copy-dto-schema" => copy_focus(ctx, true),
        "preview-api" => preview(ctx),
        "export-openapi-json" => export_doc(
            ctx,
            "easy-api/openapi.json",
            "openapi.json",
            "json",
            openapi_json,
        ),
        "export-openapi-yaml" => export_doc(
            ctx,
            "easy-api/openapi.yaml",
            "openapi.yaml",
            "yaml",
            openapi_yaml,
        ),
        "export-markdown" => export_doc(ctx, "easy-api/api.md", "api.md", "markdown", markdown),
        "call-api" => call_api(ctx),
        "upload-apifox" => upload(ctx, true),
        "upload-yapi" => upload(ctx, false),
        other => Err(Error::NotFound(format!("command {other}"))),
    }
}

pub fn endpoints(ctx: &Invocation) -> Result<Vec<Endpoint>, Error> {
    let Some(project) = ctx.project() else {
        return Ok(Vec::new());
    };
    let config = load_config(ctx);
    let mut paths = Vec::new();
    for glob in ["**/*Controller.java", "**/*Resource.java", "**/*Api.java"] {
        if let Ok(found) = project.find_files(glob, 500) {
            paths.extend(found);
        }
    }
    if let Some(editor) = ctx.editor()
        && editor.language() == "java"
        && !paths.iter().any(|path| path == &editor.path())
    {
        paths.push(editor.path());
    }
    paths.retain(|path| !is_generated(path));
    paths.sort();
    paths.dedup();
    paths.truncate(500);
    let mut listed = Vec::new();
    for path in paths {
        let Ok(text) = project.read_file(&path) else {
            continue;
        };
        let mut load = |name: &str| load_types(ctx, name);
        let Ok(api) = analyze(&path, &text, None, &config, &mut load) else {
            continue;
        };
        for operation in api.operations {
            let verbs: Vec<Option<String>> = if operation.http_methods.is_empty() {
                vec![None]
            } else {
                operation
                    .http_methods
                    .iter()
                    .map(|method| Some(method.as_str().to_owned()))
                    .collect()
            };
            for path in &operation.paths {
                for method in &verbs {
                    listed.push(Endpoint {
                        method: method.clone(),
                        path: path.clone(),
                        framework: "Spring MVC".into(),
                        handler: Some(operation.id.clone()),
                        location: Location {
                            path: operation.file.clone(),
                            range: Range::new(
                                Position::new(operation.start_line, operation.start_column),
                                Position::new(operation.start_line, operation.start_column),
                            ),
                        },
                    });
                }
            }
        }
    }
    Ok(listed)
}

fn copy_urls(ctx: &Invocation) -> Result<Option<String>, Error> {
    let api = parse_selection(ctx)?;
    if api.operations.is_empty() {
        let name = match &api.focus_schema {
            Some(crate::model::Schema::Ref(name)) => name.as_str(),
            _ => "",
        };
        if name.is_empty() {
            return Err("the caret is not inside a method".into());
        }
        return Err(format!("`{name}` has no Spring MVC endpoint").into());
    }
    let copied = api
        .operations
        .iter()
        .flat_map(|operation| operation.urls.iter().cloned())
        .collect::<Vec<_>>()
        .join("\n");
    deliver_copy("Copied API URL", &copied, &api.warnings)?;
    Ok(Some(copied))
}

fn copy_curl(ctx: &Invocation) -> Result<Option<String>, Error> {
    let api = parse_selection(ctx)?;
    let config = load_config(ctx);
    let copied = api
        .operations
        .iter()
        .map(|operation| curl(operation, &api, &config.headers))
        .collect::<Vec<_>>()
        .join("\n\n");
    deliver_copy("Copied cURL", &copied, &api.warnings)?;
    Ok(Some(copied))
}

fn copy_schema(ctx: &Invocation, request: bool) -> Result<Option<String>, Error> {
    let api = parse_selection(ctx)?;
    let Some(operation) = one(&api, request)? else {
        return Ok(None);
    };
    let schema = if request {
        request_schema(operation)
    } else {
        operation.response.clone()
    };
    let Some(schema) = schema else {
        return Err(if request {
            "this API has no request body or query parameters"
        } else {
            "this API has no response body"
        }
        .into());
    };
    let (copied, warnings) = with_example_warnings(&api, &schema);
    deliver_copy(
        if request {
            "Copied request JSON"
        } else {
            "Copied response JSON"
        },
        &copied,
        &warnings,
    )?;
    Ok(Some(copied))
}

fn copy_focus(ctx: &Invocation, as_schema: bool) -> Result<Option<String>, Error> {
    let api = parse_selection(ctx)?;
    let Some(schema) = api.focus_schema.clone().or(api.focus_response.clone()) else {
        return Err("point the caret at a DTO, record, enum, or a method that returns one".into());
    };
    let (copied, warnings) = if as_schema {
        (json_schema(&schema, &api), api.warnings.clone())
    } else {
        with_example_warnings(&api, &schema)
    };
    deliver_copy(
        if as_schema {
            "Copied JSON Schema"
        } else {
            "Copied DTO JSON"
        },
        &copied,
        &warnings,
    )?;
    Ok(Some(copied))
}

fn with_example_warnings(api: &ApiFile, schema: &crate::model::Schema) -> (String, Vec<String>) {
    let (text, extra) = rendered_example(schema, api);
    let mut warnings = api.warnings.clone();
    for warning in extra {
        if !warnings.contains(&warning) {
            warnings.push(warning);
        }
    }
    (text, warnings)
}

fn preview(ctx: &Invocation) -> Result<Option<String>, Error> {
    let api = parse_selection(ctx)?;
    let text = markdown(&api);
    host::open_content_tab(&ContentTab {
        key: "easyapi-preview".into(),
        title: "API preview".into(),
        file_name: Some("api.md".into()),
        language: Some("markdown".into()),
        content: text.clone(),
        read_only: true,
        actions: Vec::new(),
    })?;
    Ok(Some(text))
}

fn export_doc(
    ctx: &Invocation,
    relative: &str,
    file_name: &str,
    language: &str,
    render: fn(&ApiFile) -> String,
) -> Result<Option<String>, Error> {
    let mut api = parse_selection(ctx)?;
    api.operations = choose(&api.operations, true)?;
    if api.operations.is_empty() {
        return Ok(None);
    }
    let text = render(&api);
    let mut note = String::new();
    if let Some(project) = ctx.project()
        && let Ok(root) = project.root()
    {
        let path = format!("{root}/{relative}");
        if let Err(error) = project.write_file(&path, &text) {
            note = format!("Could not write {path}: {error}");
        } else {
            note = format!("Wrote {path}");
        }
    }
    host::copy_to_clipboard(&text)?;
    host::open_content_tab(&ContentTab {
        key: format!("easyapi-{language}"),
        title: file_name.into(),
        file_name: Some(file_name.into()),
        language: Some(language.into()),
        content: text.clone(),
        read_only: true,
        actions: Vec::new(),
    })?;
    let count = api.operations.len();
    let mut lines = Vec::new();
    if !note.is_empty() {
        lines.push(note);
    }
    lines.push(format!(
        "{count} operation{} copied to the clipboard.",
        if count == 1 { "" } else { "s" }
    ));
    if !api.warnings.is_empty() {
        lines.push(
            api.warnings
                .iter()
                .take(6)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n"),
        );
    }
    let level = if api.warnings.is_empty() {
        NotificationLevel::Info
    } else {
        NotificationLevel::Warning
    };
    host::notify(level, "Exported API", &lines.join("\n\n"));
    Ok(Some(text))
}

fn call_api(ctx: &Invocation) -> Result<Option<String>, Error> {
    let api = parse_selection(ctx)?;
    let config = load_config(ctx);
    let Some(operation) = one(&api, false)? else {
        return Ok(None);
    };
    let http = http_request(operation, &api, &config.headers);
    host::open_content_tab(&ContentTab {
        key: format!("easyapi-http-{}", operation.id),
        title: operation.summary.clone(),
        file_name: Some(format!("{}.http", operation.method_name)),
        language: Some("http".into()),
        content: http.clone(),
        read_only: false,
        actions: Vec::new(),
    })?;
    let (verb, url) = call_target(operation, &api);
    let mut request = HttpRequest {
        method: verb.clone(),
        url: url.clone(),
        headers: config.headers.clone(),
        body: None,
        timeout_ms: Some(10_000),
    };
    for parameter in operation
        .parameters
        .iter()
        .filter(|parameter| parameter.location == crate::model::ParamIn::Header)
    {
        if request
            .headers
            .iter()
            .any(|(name, _)| name.eq_ignore_ascii_case(&parameter.name))
        {
            continue;
        }
        let sample = sample_text_of(&parameter.schema, &api, &parameter.name);
        if sample.is_empty() {
            continue;
        }
        request.headers.push((parameter.name.clone(), sample));
    }
    if let Some(body) = &operation.body {
        if !request
            .headers
            .iter()
            .any(|(name, _)| name.eq_ignore_ascii_case("content-type"))
        {
            request
                .headers
                .push(("Content-Type".into(), "application/json".into()));
        }
        request.body = Some(rendered_example(body, &api).0.into_bytes());
    }
    match host::fetch(&request) {
        Ok(response) => host::notify(
            NotificationLevel::Info,
            "Call API",
            &format!(
                "{verb} {url}\n{} {}",
                response.status,
                response.text().chars().take(240).collect::<String>()
            ),
        ),
        Err(error) => host::notify(
            NotificationLevel::Warning,
            "Call API",
            &format!("{verb} {url}\n{error}\n\nThe HTTP request is open in an editor tab."),
        ),
    }
    Ok(Some(http))
}

fn upload(ctx: &Invocation, apifox: bool) -> Result<Option<String>, Error> {
    let mut api = parse_selection(ctx)?;
    let config = load_config(ctx);
    api.operations = choose(&api.operations, true)?;
    if api.operations.is_empty() {
        return Ok(None);
    }
    api.server = config.server.clone();
    let message = if apifox {
        upload_apifox(&api, &config.apifox_project_id, &config.apifox_overwrite)?
    } else {
        upload_yapi(&api, &config.yapi_server, &config.yapi_merge)?
    };
    if message.is_empty() {
        return Ok(None);
    }
    host::notify(NotificationLevel::Info, "EasyApi", &message);
    Ok(Some(message))
}

fn parse_selection(ctx: &Invocation) -> Result<ApiFile, Error> {
    let config = load_config(ctx);
    let sources = sources(ctx)?;
    if sources.is_empty() {
        return Err("open a Java file or select Java files in the project".into());
    }
    let mut combined: Option<ApiFile> = None;
    let mut errors = Vec::new();
    for source in &sources {
        let mut load = |name: &str| load_types(ctx, name);
        match analyze(&source.path, &source.text, source.caret, &config, &mut load) {
            Ok(api) => combined = Some(merge(combined, api)),
            Err(error) => errors.push(error),
        }
    }
    match combined {
        Some(mut api) if !api.operations.is_empty() || api.focus_schema.is_some() => {
            for error in errors {
                if !api.warnings.contains(&error) {
                    api.warnings.push(error);
                }
            }
            Ok(api)
        }
        _ => Err(if errors.len() == 1 {
            errors.remove(0)
        } else {
            errors.join("\n")
        }
        .into()),
    }
}

struct Source {
    path: String,
    text: String,
    caret: Option<(u32, u32)>,
}

fn sources(ctx: &Invocation) -> Result<Vec<Source>, Error> {
    let selected = ctx.selected_paths();
    if !selected.is_empty() {
        return project_sources(ctx, &selected);
    }
    let editor = ctx.editor().ok_or("no file is open")?;
    if editor.language() != "java" {
        return Err("EasyApi runs from a Java editor".into());
    }
    let document = editor.document()?;
    let caret = editor
        .selections()?
        .first()
        .map(|range| (range.start.line, range.start.character))
        .unwrap_or((0, 0));
    Ok(vec![Source {
        path: editor.path(),
        text: document.text,
        caret: Some(caret),
    }])
}

fn project_sources(ctx: &Invocation, selected: &[String]) -> Result<Vec<Source>, Error> {
    let Some(project) = ctx.project() else {
        return Err("select files inside a project".into());
    };
    let mut sources = Vec::new();
    for path in selected {
        if path.ends_with(".java") {
            if is_generated(path) {
                continue;
            }
            if let Ok(text) = project.read_file(path) {
                sources.push(Source {
                    path: path.clone(),
                    text,
                    caret: None,
                });
            }
            continue;
        }
        let glob = format!("{path}/**/*.java");
        let Ok(found) = project.find_files(&glob, 500) else {
            continue;
        };
        for file in found {
            if sources.len() >= 500 || is_generated(&file) {
                continue;
            }
            if let Ok(text) = project.read_file(&file) {
                sources.push(Source {
                    path: file,
                    text,
                    caret: None,
                });
            }
        }
    }
    Ok(sources)
}

fn merge(combined: Option<ApiFile>, extra: ApiFile) -> ApiFile {
    let Some(mut combined) = combined else {
        return extra;
    };
    combined.operations.extend(extra.operations);
    for (name, schema) in extra.schemas {
        combined.schemas.entry(name).or_insert(schema);
    }
    for warning in extra.warnings {
        if !combined.warnings.contains(&warning) {
            combined.warnings.push(warning);
        }
    }
    if combined.focus_schema.is_none() {
        combined.focus_schema = extra.focus_schema;
    }
    if combined.focus_request.is_none() {
        combined.focus_request = extra.focus_request;
    }
    if combined.focus_response.is_none() {
        combined.focus_response = extra.focus_response;
    }
    combined
}

fn choose(operations: &[Operation], confirm_first: bool) -> Result<Vec<Operation>, Error> {
    let chosen = if operations.len() > 1 {
        let items: Vec<PickItem> = operations
            .iter()
            .map(|operation| {
                PickItem::new(&operation.id, &operation.urls.join(", "))
                    .description(&operation.file)
            })
            .collect();
        let Some(keys) = host::pick_many("Select APIs", &items)? else {
            return Ok(Vec::new());
        };
        operations
            .iter()
            .filter(|operation| keys.iter().any(|key| key == &operation.id))
            .cloned()
            .collect()
    } else {
        operations.to_vec()
    };
    if chosen.is_empty() {
        return Ok(chosen);
    }
    if confirm_first {
        let body = chosen
            .iter()
            .flat_map(|operation| operation.urls.iter().cloned())
            .collect::<Vec<_>>()
            .join("\n");
        if !host::confirm("EasyApi", &body)? {
            return Ok(Vec::new());
        }
    }
    Ok(chosen)
}

fn one(api: &ApiFile, _request: bool) -> Result<Option<&Operation>, Error> {
    if api.operations.len() <= 1 {
        return Ok(api.operations.first());
    }
    let items: Vec<PickItem> = api
        .operations
        .iter()
        .map(|operation| PickItem::new(&operation.id, &operation.urls.join(", ")))
        .collect();
    let Some(key) = host::pick("Select an API", &items)? else {
        return Ok(None);
    };
    Ok(api.operations.iter().find(|operation| operation.id == key))
}

fn deliver_copy(title: &str, copied: &str, warnings: &[String]) -> Result<(), Error> {
    host::copy_to_clipboard(copied)?;
    let (level, body) = if warnings.is_empty() {
        (NotificationLevel::Info, copied.to_owned())
    } else {
        (
            NotificationLevel::Warning,
            format!("{copied}\n\n{}", warnings.join("\n")),
        )
    };
    host::notify(level, title, &body);
    Ok(())
}

fn load_config(ctx: &Invocation) -> Config {
    let mut config = Config::default();
    if let Some(project) = ctx.project()
        && let Ok(root) = project.root()
        && let Ok(text) = project.read_file(&format!("{root}/.easy-api.yaml"))
        && let Ok(parsed) = config::parse_yaml(&text)
    {
        config = parsed;
    }
    if config.server == "http://localhost:8080"
        && let Some(value) = host::setting_string("serverBaseUrl")
        && !value.is_empty()
    {
        config.server = value;
    }
    if config.title == "API"
        && let Some(value) = host::setting_string("docTitle")
        && !value.is_empty()
    {
        config.title = value;
    }
    if config.apifox_project_id.is_empty()
        && let Some(value) = host::setting_string("apifoxProjectId")
        && !value.is_empty()
    {
        config.apifox_project_id = value;
    }
    if config.yapi_server.is_empty()
        && let Some(value) = host::setting_string("yapiServer")
        && !value.is_empty()
    {
        config.yapi_server = value;
    }
    config
}

fn load_types(ctx: &Invocation, simple: &str) -> Vec<(String, String)> {
    let Some(project) = ctx.project() else {
        return Vec::new();
    };
    let Ok(paths) = project.find_files(&format!("**/{simple}.java"), 20) else {
        return Vec::new();
    };
    paths
        .into_iter()
        .filter(|path| !is_generated(path))
        .filter_map(|path| project.read_file(&path).ok().map(|text| (path, text)))
        .collect()
}

fn is_generated(path: &str) -> bool {
    path.contains("/target/") || path.contains("/build/")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::java::position;
    use openidea_plugin::mock::MockHost;
    use openidea_plugin::{Error, HttpResponse, NotificationLevel};
    use std::fs;
    use std::path::PathBuf;

    #[test]
    fn fixtures_match_their_expected_url_or_error() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        let mut seen = 0;
        for entry in fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("java") {
                continue;
            }
            seen += 1;
            let raw = fs::read_to_string(&path).unwrap();
            let (source, line, column) = strip_caret(&raw, &path);
            let stem = path.file_stem().unwrap().to_string_lossy();
            let result = copy_source(&source, line, column);
            if let Ok(expected) = fs::read_to_string(dir.join(format!("{stem}.url"))) {
                let copied = result.unwrap_or_else(|err| panic!("{}: {err}", path.display()));
                assert_eq!(
                    copied.as_deref(),
                    Some(expected.trim_end_matches('\n')),
                    "{}",
                    path.display()
                );
                let note = last_notification();
                if let Ok(warning) = fs::read_to_string(dir.join(format!("{stem}.warn"))) {
                    assert_eq!(note.0, NotificationLevel::Warning, "{}", path.display());
                    assert!(
                        note.1.contains(warning.trim()),
                        "{}\n{}",
                        path.display(),
                        note.1
                    );
                } else {
                    assert_eq!(
                        note.0,
                        NotificationLevel::Info,
                        "{}: {}",
                        path.display(),
                        note.1
                    );
                }
            } else if let Ok(expected) = fs::read_to_string(dir.join(format!("{stem}.err"))) {
                let err = result.expect_err(&path.display().to_string());
                assert_eq!(
                    err.to_string(),
                    expected.trim_end_matches('\n'),
                    "{}",
                    path.display()
                );
            } else {
                panic!(
                    "{} has neither a .url nor a .err expectation",
                    path.display()
                );
            }
        }
        assert!(seen >= 8, "expected the Java fixtures, found {seen}");
    }

    #[test]
    fn a_non_java_editor_is_rejected() {
        let host = MockHost::install();
        host.open_editor("/project/A.kt", "kotlin", "class A", &[(0, 0, 0, 0)]);
        let err = run("copy-api-url", &host.invocation(), None).unwrap_err();
        assert_eq!(err.to_string(), "EasyApi runs from a Java editor");
    }

    #[test]
    fn missing_clipboard_permission_fails_the_command() {
        let host = MockHost::install().with_capabilities(&["editor.read"]);
        let source = "\
@org.springframework.web.bind.annotation.RestController
class Health {
    @org.springframework.web.bind.annotation.GetMapping(\"/health\")
    void health() {}
}
";
        host.open_editor("/project/Health.java", "java", source, &[(2, 4, 2, 4)]);
        let err = run("copy-api-url", &host.invocation(), None).unwrap_err();
        assert_eq!(err, Error::Denied("clipboard".into()));
        assert!(host.clipboard().is_none());
    }

    #[test]
    fn preview_returns_markdown_for_the_method() {
        let host = MockHost::install();
        host.open_editor("/project/A.java", "java", preview_source(), &[(3, 4, 3, 4)]);
        let text = run("preview-api", &host.invocation(), None)
            .unwrap()
            .unwrap();
        assert!(text.contains("## GET /books"), "{text}");
        assert!(text.contains("Page of books"), "{text}");
    }

    #[test]
    fn export_and_upload_use_the_same_document() {
        let host = MockHost::install().with_capabilities(&[
            "editor.read",
            "clipboard",
            "project.read",
            "project.write",
            "secrets",
            "net:api.apifox.com",
            "net:localhost",
        ]);
        host.declare_secret("apifox-token");
        host.declare_secret("yapi-token");
        host.set_secret("apifox-token", "test-token");
        host.add_file("/project/.easy-api.yaml", "apifox:\n  projectId: \"42\"\n  overwrite: OVERWRITE_EXISTING\nyapi:\n  server: http://localhost:3000\n  merge: good\n");
        host.add_file(
            "/project/src/UserVO.java",
            "package shop;\nclass UserVO { private String name; }\n",
        );
        host.open_editor(
            "/project/src/UserController.java",
            "java",
            upload_source(),
            &[(4, 8, 4, 8)],
        );
        host.answer_next_prompt(Some(&["ok"]));
        let json = run("export-openapi-json", &host.invocation(), None)
            .unwrap()
            .unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(
            parsed["paths"]["/users"]["get"]["operationId"],
            "UserController_list_GET"
        );
        assert!(parsed["components"]["schemas"]["UserVO"].is_object());
        assert_eq!(host.clipboard().as_deref(), Some(json.as_str()));

        host.answer_next_prompt(Some(&["ok"]));
        host.on_fetch(|request| {
            assert!(
                request
                    .headers
                    .iter()
                    .any(|(name, value)| name == "Authorization" && value == "Bearer test-token"),
                "{:?}",
                request.headers
            );
            assert!(
                request
                    .headers
                    .iter()
                    .any(|(name, value)| name == "X-Apifox-Api-Version" && value == "2024-03-28")
            );
            assert!(
                request
                    .body
                    .as_ref()
                    .unwrap()
                    .windows(6)
                    .any(|window| window == b"UserVO")
            );
            Ok(HttpResponse {
                status: 200,
                headers: Vec::new(),
                body: b"{}".to_vec(),
            })
        });
        let message = run("upload-apifox", &host.invocation(), None)
            .unwrap()
            .unwrap();
        assert!(message.contains("Apifox"), "{message}");

        host.answer_next_prompt(Some(&["ok"]));
        host.answer_next_prompt(Some(&["project-token"]));
        host.on_fetch(|_request| {
            Ok(HttpResponse {
                status: 200,
                headers: Vec::new(),
                body: b"{}".to_vec(),
            })
        });
        let message = run("upload-yapi", &host.invocation(), None)
            .unwrap()
            .unwrap();
        assert!(message.contains("YApi"), "{message}");
        assert!(!message.contains("project-token"));
        let sent = host.requests();
        let yapi = sent.last().unwrap();
        let body = String::from_utf8(yapi.body.clone().unwrap()).unwrap();
        assert!(body.contains("token=project-token"), "{body}");
        assert!(body.contains("type=swagger"), "{body}");
        assert!(
            yapi.url.contains("localhost:3000/api/open/import_data"),
            "{}",
            yapi.url
        );
    }

    fn preview_source() -> &'static str {
        "\
package shop;
@org.springframework.web.bind.annotation.RestController
class BookController {
    /** Page of books. */
    @org.springframework.web.bind.annotation.GetMapping(\"/books\")
    void books() {}
}
"
    }

    fn upload_source() -> &'static str {
        "\
package shop;
@org.springframework.web.bind.annotation.RestController
class UserController {
    @org.springframework.web.bind.annotation.GetMapping(\"/users\")
    UserVO list() { return null; }
}
"
    }

    fn copy_source(source: &str, line: u32, column: u32) -> Result<Option<String>, Error> {
        let host = MockHost::install();
        host.open_editor(
            "/project/src/main/java/Demo.java",
            "java",
            source,
            &[(line, column, line, column)],
        );
        let result = run("copy-api-url", &host.invocation(), None);
        if let Ok(copied) = &result {
            assert_eq!(host.clipboard().as_deref(), copied.as_deref());
        }
        LAST_NOTE.with(|note| {
            *note.borrow_mut() = host
                .notifications()
                .last()
                .map(|note| (note.level, note.body.clone()));
        });
        result
    }

    fn last_notification() -> (NotificationLevel, String) {
        LAST_NOTE.with(|note| note.borrow().clone().expect("notification"))
    }

    thread_local! {
        static LAST_NOTE: std::cell::RefCell<Option<(NotificationLevel, String)>> = const { std::cell::RefCell::new(None) };
    }

    #[test]
    fn yaml_server_wins_and_the_setting_fills_a_gap() {
        let host = MockHost::install();
        host.open_editor("/project/A.java", "java", "class A {}", &[(0, 0, 0, 0)]);
        host.add_file("/project/.easy-api.yaml", "server: http://from-yaml\n");
        host.set_setting("serverBaseUrl", "\"http://from-setting\"");
        assert_eq!(load_config(&host.invocation()).server, "http://from-yaml");

        let host = MockHost::install();
        host.open_editor("/project/A.java", "java", "class A {}", &[(0, 0, 0, 0)]);
        host.set_setting("serverBaseUrl", "\"http://from-setting\"");
        assert_eq!(
            load_config(&host.invocation()).server,
            "http://from-setting"
        );
    }

    fn strip_caret(raw: &str, path: &std::path::Path) -> (String, u32, u32) {
        const MARKER: &str = "/*^*/";
        let byte = raw
            .find(MARKER)
            .unwrap_or_else(|| panic!("{} is missing {MARKER}", path.display()));
        let source = raw.replacen(MARKER, "", 1);
        let pos = position(&source, byte);
        (source, pos.line, pos.character)
    }
}
