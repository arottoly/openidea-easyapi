//! IDE commands. Phase 1 runs Copy API URL. The other menu entries are real
//! commands that report the phase which will implement them.

use crate::java::locate;
use openidea_plugin::{Error, Invocation, NotificationLevel, Position, host};

pub fn run(id: &str, ctx: &Invocation, _arg: Option<&str>) -> Result<Option<String>, Error> {
    match id {
        "copy-api-url" => copy_api_url(ctx),
        "call-api" => later("Call API", "phase 4"),
        "preview-api" => later("Preview API", "phase 4"),
        "upload-apifox" => later("Upload to Apifox", "phase 3"),
        "upload-yapi" => later("Upload to YApi", "phase 3"),
        "export-openapi-json" => later("Export OpenAPI (JSON)", "phase 2"),
        "export-openapi-yaml" => later("Export OpenAPI (YAML)", "phase 2"),
        "export-markdown" => later("Export Markdown", "phase 4"),
        "copy-curl" => later("Copy cURL", "phase 4"),
        "copy-request-json" => later("Copy Request JSON", "phase 2"),
        "copy-response-json" => later("Copy Response JSON", "phase 2"),
        "copy-dto-json" => later("Copy DTO as JSON", "phase 2"),
        "copy-dto-schema" => later("Copy DTO as JSON Schema", "phase 2"),
        other => Err(Error::NotFound(format!("command {other}"))),
    }
}

fn later(name: &str, phase: &str) -> Result<Option<String>, Error> {
    Err(format!("{name} is not implemented in phase 1. It is planned for {phase}.").into())
}

fn copy_api_url(ctx: &Invocation) -> Result<Option<String>, Error> {
    let editor = ctx.editor().ok_or("no file is open")?;
    if editor.language() != "java" {
        return Err("Copy API URL runs from a Java editor".into());
    }
    let document = editor.document()?;
    let selections = editor.selections()?;
    let caret = selections
        .first()
        .map(|range| range.start)
        .unwrap_or_else(|| Position::new(0, 0));
    let located = locate(&document.text, caret.line, caret.character)?;
    let copied = located.urls.join("\n");
    host::copy_to_clipboard(&copied)?;
    let (level, body) = if located.warnings.is_empty() {
        (NotificationLevel::Info, copied.clone())
    } else {
        (
            NotificationLevel::Warning,
            format!("{copied}\n\n{}", located.warnings.join("\n")),
        )
    };
    host::notify(level, "Copied API URL", &body);
    Ok(Some(copied))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::java::position;
    use openidea_plugin::mock::MockHost;
    use openidea_plugin::{Error, NotificationLevel};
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
    fn preview_is_not_a_fake_result() {
        let host = MockHost::install();
        host.open_editor("/project/A.java", "java", "class A {}", &[(0, 0, 0, 0)]);
        let err = run("preview-api", &host.invocation(), None).unwrap_err();
        assert_eq!(
            err.to_string(),
            "Preview API is not implemented in phase 1. It is planned for phase 4."
        );
        assert!(host.clipboard().is_none());
    }

    #[test]
    fn a_non_java_editor_is_rejected() {
        let host = MockHost::install();
        host.open_editor("/project/A.kt", "kotlin", "class A", &[(0, 0, 0, 0)]);
        let err = run("copy-api-url", &host.invocation(), None).unwrap_err();
        assert_eq!(err.to_string(), "Copy API URL runs from a Java editor");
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
