//! Apifox and YApi uploads.
//!
//! The Apifox token is sent as `Authorization: Bearer {{secret:apifox-token}}`.
//! OpenIDEA fills that placeholder from the keychain, so this code never reads
//! the token. YApi's import API reads the token from the form body, and
//! OpenIDEA only substitutes secrets in headers. The upload therefore asks for
//! the token each time, stores what was typed, and puts that same value in the
//! form. It is not written to config, logs, or the command result.

use openidea_plugin::{Error, HttpRequest, host};

use crate::model::ApiFile;

const APIFOX_VERSION: &str = "2024-03-28";

pub fn upload_apifox(api: &ApiFile, project_id: &str, overwrite: &str) -> Result<String, Error> {
    if project_id.is_empty() {
        return Err(
            "Set apifox.projectId in .easy-api.yaml or the apifoxProjectId setting.".into(),
        );
    }
    if !host::secret_is_set("apifox-token") {
        let Some(token) = host::input("Apifox access token", None)? else {
            return Ok(String::new());
        };
        if token.is_empty() {
            return Err("Apifox access token is empty.".into());
        }
        host::secret_set("apifox-token", &token)?;
    }
    let body = serde_json::json!({
        "input": crate::export::openapi_json(api),
        "options": {
            "endpointOverwriteBehavior": overwrite,
            "schemaOverwriteBehavior": overwrite,
        }
    });
    let response = host::fetch(
        &HttpRequest::post(
            &format!("https://api.apifox.com/v1/projects/{project_id}/import-openapi"),
            body.to_string(),
        )
        .header("Content-Type", "application/json")
        .header("X-Apifox-Api-Version", APIFOX_VERSION)
        .header("Authorization", "Bearer {{secret:apifox-token}}"),
    )?;
    finish("Apifox", response.status, &response.text())
}

pub fn upload_yapi(api: &ApiFile, server: &str, merge: &str) -> Result<String, Error> {
    if server.is_empty() {
        return Err("Set yapi.server in .easy-api.yaml or the yapiServer setting.".into());
    }
    let Some(token) = host::input("YApi project token", None)? else {
        return Ok(String::new());
    };
    if token.is_empty() {
        return Err("YApi project token is empty.".into());
    }
    host::secret_set("yapi-token", &token)?;
    let form = form_encode(&[
        ("type", "swagger"),
        ("merge", merge),
        ("token", &token),
        ("json", &crate::export::openapi_json(api)),
    ]);
    let url = format!("{}/api/open/import_data", server.trim_end_matches('/'));
    let response = host::fetch(
        &HttpRequest::post(&url, form).header("Content-Type", "application/x-www-form-urlencoded"),
    )?;
    finish("YApi", response.status, &response.text())
}

fn finish(name: &str, status: u16, body: &str) -> Result<String, Error> {
    if (200..300).contains(&status) {
        Ok(format!("Uploaded to {name} ({status})."))
    } else {
        let detail: String = body.chars().take(240).collect();
        Err(format!("{name} returned {status}: {detail}").into())
    }
}

fn form_encode(pairs: &[(&str, &str)]) -> String {
    pairs
        .iter()
        .map(|(key, value)| format!("{}={}", encode(key), encode(value)))
        .collect::<Vec<_>>()
        .join("&")
}

fn encode(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}
