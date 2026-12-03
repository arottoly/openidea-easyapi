# Contributing

EasyApi is one Rust crate. Parse once, then export. Do not add an API workbench, an agent, a background scan, or a second parser per output format.

## Setup

- Rust 1.100.1, as pinned in `rust-toolchain.toml`, with the `wasm32-wasip2` target, rustfmt, and clippy.
- WASI SDK 34.0 for the Tree-sitter C parser. Set `WASI_SDK_PATH` to the extracted SDK.
- `openidea-plugin` from the OpenIDEA **v0.1.56** release. `openidea-plugin --version` must contain `plugin API 1.19.0`.

```bash
cargo test
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
openidea-plugin build
openidea-plugin check
```

`tests/fixtures` marks the caret with `/*^*/`. Sibling `.url`, `.err`, and `.warn` files are the expected results. `tests/fixtures/parse` is the multi-file fixture. Commands are exercised through `MockHost`.

## What to keep stable

- Plugin id `arottoly.easyapi`. Menu `when` clauses use `plugin.arottoly.easyapi.target`. `host::set_context` still passes the short key `target`.
- OpenIDEA 0.1.56 / plugin API 1.19. Do not bump the SDK git tag to `main`.
- `tree-sitter = "=0.24.7"` and `tree-sitter-java = "=0.23.5"`.
- Declared secret names. Do not write tokens into YAML, logs, the clipboard, cURL, or `.http` files.
- Existing `.easy-api.yaml` keys. A missing key and an explicit empty value are different.

## Pull requests

Describe the Java shape or the platform response you are changing. Do not include tokens, signing keys, or private source. The signing key is not in this repository. Releases are described in [docs/publishing.md](docs/publishing.md).

Architecture notes for agents and maintainers live in [AGENTS.md](AGENTS.md).
