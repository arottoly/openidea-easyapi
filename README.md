# EasyApi

![EasyApi](icon.svg)

EasyApi is a lightweight, source-driven API export plugin for [OpenIDEA](https://github.com/l0ng-ai/openidea), designed for Java developers.

It reads the Spring MVC, Feign, or Jakarta REST method at the caret and copies, previews, exports, or uploads that API. It is an export helper. It is not an API management product, an agent, or a background scanner.

中文说明：[README.zh-CN.md](README.zh-CN.md)

Plugin id: `arottoly.easyapi`. Version 0.3.3. Built for OpenIDEA 0.1.57 (plugin API 1.20).

## Features

- Context menu for a mapping method, a controller, a Java file, or a DTO. OpenIDEA has one submenu level and no separators, so each action is its own command. The caret handler sets `plugin.arottoly.easyapi.target`.
- Upload to Apifox or YApi, including a default target chosen by export profiles.
- Export OpenAPI JSON, OpenAPI YAML, Markdown, and a Postman Collection v2.1.
- Preview, inspect, call, and generate an `.http` file. Call sends one request. Generate only writes the file.
- Copy the path, full URL, `METHOD /path`, a short signature, cURL, request JSON, response JSON, unwrapped response data, or Markdown.
- Turn a DTO, VO, or record into JSON, JSON Schema, TypeScript, YAML, a Markdown table, or a generic XML sample.
- One example generator for every JSON sample: `default`, `example`, `random` (seeded), and `minimal`.
- Project YAML for profiles, ignore rules, type mappings, wrappers, and examples. Older flat keys still work.
- Simplified Chinese follows the IDE locale (`locales/zh-CN.json` and `host::locale()`).

Planned work is listed in [ROADMAP.md](ROADMAP.md). This README only describes what the tests and `openidea-plugin check` cover.

## Install

OpenIDEA 0.1.57 or another build that implements plugin API 1.20.

After a maintainer merges the community marketplace listing, EasyApi shows up under Settings › Plugins › Available. Until that listing is merged, install the signed package from the GitHub release:

1. Download `arottoly.easyapi-<version>.oiplugin` from the [releases](https://github.com/arottoly/openidea-easyapi/releases). The file name uses the version in `plugin.toml`.
2. In OpenIDEA, choose Install from Disk and select that file.

From a checkout of this repository:

```bash
openidea-plugin link
```

`openidea-plugin` must be the 0.1.57 binary (`plugin API 1.20.0`). A component built against a newer API does not load in 0.1.57, and this 1.20 package does not load in 0.1.56.

## Quick start

Put the caret in a controller method: the body, the signature, the mapping annotation, or the Javadoc that sits against that method with only whitespace between them. A caret on the type, but not on a method, selects every mapping in that type. The Project view accepts a Java file or a directory.

Right-click **EasyApi**.

| Action | Result |
| --- | --- |
| Upload to Default Target | Route through export profiles. Shortcut `Alt+Shift+U`, which you can rebind. |
| Upload to Apifox / YApi | Only profiles for that platform. Without profiles, the existing project settings are used. |
| Export OpenAPI / Markdown / Postman | Write `easy-api/`, copy it, and open a tab. Postman tokens are `{{token}}`. |
| Preview API / Inspect API | Markdown preview. Inspect marks each diagnostic ERROR, WARNING, or INFO. ERROR blocks upload. |
| Call API / Generate HTTP File | Call opens an `.http` file and sends it once. Generate does not send. Auth is an empty `@token`. |
| Copy API Path / Full URL / API URL | Path only, a server URL that keeps `{id}`, or `GET /path`. Copy API URL is `Ctrl+Alt+U`. |
| Copy API Signature / Markdown | A short signature, or Markdown you can paste into a chat. |
| Copy Response Data | The data field of a wrapper named in `response.wrappers`. A response that merely has `data` is left alone. |
| Fields to… / Preview Schema | On a data type, the same schema as JSON, JSON Schema, TypeScript, YAML, a Markdown table, or generic XML. |
| Open in Apifox / YApi | Opens an http(s) URL the platform returned. Without one, it tells you to upload first. |
| Repeat Last Export | Repeats the last EasyApi command. Shortcut `Alt+Shift+E`. |
| Migrate EasyYapi Rules | Previews declarative rules from `.easy.api.config`. It does not run Groovy and does not overwrite the original file. |

A batch export or upload asks you to pick operations and then confirm. Operations that match different profiles are grouped first. Copying a URL does not ask. The exported OpenAPI document keeps only schemas the selected operations reach.

## Apifox

Put the project id in `.easy-api.yaml` or in the EasyApi settings. The token is not written there.

Declare the secret in OpenIDEA as one of `apifox-token` or `apifox-admin`. A profile's `token-ref` must be one of the names in the manifest. The upload sends `Authorization: Bearer {{secret:name}}`. OpenIDEA substitutes the header. The plugin cannot read the token back.

`import-strategy: smart-merge` is Apifox `AUTO_MERGE`. `overwrite` is `OVERWRITE_EXISTING`. `create-only` is `KEEP_EXISTING`, which is the platform's "keep the existing definition" behavior, not a per-operation skip guarantee.

## YApi

Set `yapi.server` or a profile `server` to your YApi base URL, for example `https://yapi.example.com`. The token stays in the secret `yapi-token`, `yapi-student`, or `yapi-teacher`.

YApi's import API reads the token from the form body. OpenIDEA only substitutes secrets in headers, so each upload asks for the token again, stores it under the declared name, and does not print it. The next upload cannot read it back from the keychain.

`smart-merge` maps to YApi `good`, `overwrite` to `merge`, and `create-only` to `normal`.

HTTP 429, 502, 503, and 504 retry once for an import that is safe to repeat. `create-only` is not retried. Uploads do not delete remote APIs that the source no longer has. A body with YApi `errcode != 0` or Apifox `success: false` is a failure even when HTTP is 200. Counts are shown only when the platform returns them.

## OpenAPI export

Export OpenAPI (JSON) or Export OpenAPI (YAML) writes the selected operations. Diagnostics are copied into `info.x-easyapi-diagnostics`. A missing path constant or an empty verb intersection fails that method. An unresolved type stays unresolved. It is not turned into an empty object.

## Rules

Project file: `.easy-api.yaml`. A full sample is [examples/easy-api.yaml](examples/easy-api.yaml). Field reference: [docs/configuration.md](docs/configuration.md).

```yaml
defaults:
  profile: student
profiles:
  student:
    name: Student API
    platform: yapi
    server: https://yapi.example.com
    token-ref: yapi-student
    priority: 1
    match:
      paths:
        - /student/**
    category:
      strategy: package
      strip-prefix: com.example.student
    import-strategy: smart-merge
```

Patterns inside one condition are OR. Different conditions are AND. Equal priorities do not fall through to file order. The user is asked. No match uses `defaults.profile`.

Precedence for a value is: this action, project YAML, IDE project settings, IDE global settings, then the built-in default. A key that is present counts as configured, even when the value is empty or equal to the default. A missing key is what the settings page fills in.

## Java and frameworks

The parser reads the current selection and the types it names. It does not scan the project at startup. The tree is Tree-sitter Java.

- `@RestController`, `@Controller`, `@RequestMapping`, and the verb annotations. Class and method paths are joined the way Spring joins them.
- `@FeignClient` is an outbound client and is not uploaded with controllers by default.
- Jakarta REST `@Path`, `@GET`, `@POST`, `@PUT`, `@DELETE`, `@PATCH`, `@PathParam`, `@QueryParam`, `@HeaderParam`, `@BeanParam`, `@Consumes`, and `@Produces` use the same schema pipeline.
- `static final String` constants in the file, and interface constants. A constant in another file is loaded by simple name. If it cannot be read, the method fails.
- Composed annotations whose declaration itself has a Spring mapping. Use-site `value` / `path`, and `@AliasFor` remaps onto `@RequestMapping` attributes such as `path` and `method`.
- Parameters: `@PathVariable`, `@RequestParam`, `@RequestHeader`, `@RequestBody`. A bare simple type is a query parameter. A complex type expands its fields, with dotted names, up to four levels.
- DTO, VO, record, enum, superclass fields, collections, maps, and nested generics such as `ApiRes<PageRes<UserVO>>`.
- Jackson `@JsonProperty`, `@JsonIgnore`, and `@JsonIgnoreProperties`. `READ_ONLY` is response-only. `WRITE_ONLY` is request-only.
- `jakarta` and `javax` validation, and Swagger / OpenAPI description annotations.
- Javadoc summary, body, `@param`, `@return`, `@throws`, `@deprecated`, and `@since`. `@throws` is not guessed as an HTTP status. Optional `@api.name`, `@api.group`, `@api.ignore`, `@api.example`, `@api.mock`, `@api.required`, `@api.status`, `@api.order`, and `@api.description` affect the document only.
- Document priority: project rules, EasyApi Javadoc tags, Swagger annotations, standard Javadoc, then the Java name.

The HTTP Client index looks at `*Controller.java`, `*Resource.java`, `*Api.java`, and `*Client.java`, at most 500 files, and skips `target/` and `build/`.

## Permissions

| Capability | Why |
| --- | --- |
| `editor.read` | Read the focused Java file and the caret. |
| `clipboard` | Copy a path, cURL, JSON sample, or exported document. |
| `project.read` | Read `.easy-api.yaml` and the Java files the method names. |
| `project.write` | Write the exported OpenAPI, Markdown, or Postman file under `easy-api/`. |
| `secrets` | Store Apifox and YApi tokens in the system keychain. Only the declared names can be used. |
| `storage` | Remember the last command and a remote document URL when the platform returns one. |
| `events` | Refresh the menu as the caret moves between a method, a controller, and a data type. |
| `net:localhost`, `net:127.0.0.1` | Call an API, or a YApi server, on the local machine. |
| `net:api.apifox.com` | Upload an OpenAPI document to Apifox. |
| `net:ask` | Call or upload to an https host named in `.easy-api.yaml` after you approve that host. |
| `net:setting:serverBaseUrl`, `net.http:setting:serverBaseUrl` | Call the API server stored in the setting, including plain http when you set that. |
| `net:setting:yapiServer`, `net.http:setting:yapiServer` | Upload to the YApi server stored in the setting, including plain http when you set that. |

There is no `process:` capability. Tokens are not written into YAML, logs, the clipboard, cURL, or `.http` files.

## Known limits

- One submenu level. Nested groups such as "Copy as" are separate commands.
- Secret names cannot be created at runtime. A profile cannot refer to a name that is not declared.
- YApi cannot use a stored header secret for its form token.
- Category names are written as OpenAPI tags. Whether the platform shows them as nested folders depends on its importer.
- Remote "created / updated / skipped" counts are not invented when the import response is only a batch result.
- Simple type names can collide. `org.springframework.data.domain.Page` and a project type named `Page` are not distinguished by imports yet.
- Matrix variables, Spring `${…}` property placeholders, API `version` attributes, and Lombok accessors that are not in the source are not implemented.
- Properties export is not implemented.
- EasyYapi Groovy, JavaScript, and v3 filter syntax are reported and not executed.
- This environment ran the unit tests, Clippy, and `openidea-plugin check`. It did not click through the OpenIDEA window.

## Build

Rust 1.100.1, edition 2024, target `wasm32-wasip2`. WASI SDK 34 compiles the Tree-sitter C parser.

```bash
export WASI_SDK_PATH=/path/to/wasi-sdk-34.0-x86_64-linux
cargo test
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
openidea-plugin build
openidea-plugin check
```

Contributor notes: [CONTRIBUTING.md](CONTRIBUTING.md) and [docs/development.md](docs/development.md). Release steps: [docs/publishing.md](docs/publishing.md).

## Feedback

Open an issue at <https://github.com/arottoly/openidea-easyapi/issues>. Do not paste tokens, signing keys, or private source.

## License

[Apache-2.0](LICENSE). Copyright 2026 arotto.

The behavior is informed by EasyYapi. This repository does not contain EasyYapi's AGPL implementation.
