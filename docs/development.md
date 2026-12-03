# Development

EasyApi is a single crate, `easy-api`, compiled to `wasm32-wasip2` and packed as an OpenIDEA plugin. The module map and the invariants are in [AGENTS.md](../AGENTS.md). This page is the short path for a human contributor.

## Pins

| Piece | Version |
| --- | --- |
| Rust | 1.100.1 (`rust-toolchain.toml`) |
| OpenIDEA / `openidea-plugin` | 0.1.57, plugin API 1.20.0 |
| SDK crate | `openidea-plugin` git tag `v0.1.57` |
| WASI SDK | 34.0 |
| tree-sitter | 0.24.7 |
| tree-sitter-java | 0.23.5 |

Do not build with a newer `openidea-plugin`. The resulting component is rejected by OpenIDEA 0.1.57. A package built for plugin API 1.20 does not load in 0.1.56.

## Checks

```bash
export WASI_SDK_PATH=/path/to/wasi-sdk-34.0-x86_64-linux
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
openidea-plugin build
openidea-plugin check
```

`cargo test` covers the parser fixtures, export profiles, upload result mapping, example modes, TypeScript names, response unwrapping, and the rule that tokens do not appear in cURL or `.http` output. It does not open the OpenIDEA window.

`openidea-plugin build` copies `target/wasm32-wasip2/release/easy_api.wasm` to `dist/plugin.wasm` and runs the same check the IDE uses for Install from Disk. `dist/` is gitignored.

## Context key

`host::set_context("target", ...)` stores `method`, `type`, `dto`, or `file`. The manifest reads it as `plugin.arottoly.easyapi.target` because the host prefixes the plugin id. Changing the id requires changing every `when` clause. Command ids stay unqualified. The host publishes them as `plugin.arottoly.easyapi.<command>`.
