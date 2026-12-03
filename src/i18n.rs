//! Runtime text. Manifest titles are translated by `locales/zh-CN.json`.
//! Parser diagnostics stay in English so a saved warning still matches.

use openidea_plugin::host;

pub fn zh() -> bool {
    host::locale().to_ascii_lowercase().starts_with("zh")
}

pub fn text(english: &str, chinese: &str) -> String {
    if zh() { chinese } else { english }.to_owned()
}
