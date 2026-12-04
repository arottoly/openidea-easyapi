# EasyApi 开发约定

OpenIDEA 插件：选中 Spring MVC 方法，解析一次，再复制、预览、导出或上传。不要做成接口平台、Agent 或后台服务。

## 版本

- 宿主：OpenIDEA **v0.1.57**。`plugin.toml` 的 `engines.openidea` 是 `^1.20`。
- 插件 ID 是 `arottoly.easyapi`。`host::set_context("target", ...)` 在菜单里写成 `plugin.arottoly.easyapi.target`。发布流程见 `docs/publishing.md`。签名私钥不进仓库。
- WIT：`openidea:plugin@1.20.0`。SDK 依赖是 `openidea-plugin`，git tag `v0.1.57`。
- 不要改到仓库 `main`。用更新的 minor 编出来的组件在 0.1.57 中拒绝加载。1.20 的包也不能装进 0.1.56。
- Rust edition 2024。工具链文件固定 stable，并带上 `wasm32-wasip2`、rustfmt、clippy。

只使用该 tag 的 SDK 里真实存在的类型和方法。命令、编辑器、`host::fetch`、`host::secret_set`、`host::pick_many`、`host::open_content_tab`、`Project::{read_file, write_file, find_files}` 和 `EndpointsProvider` 都在 0.1.57 的 `sdk/rust/openidea-plugin` 中。

## 模块

一个 crate，普通模块。

| 模块 | 职责 |
| --- | --- |
| `commands` | 菜单命令、批量选择、配置组上传、文件读写、HTTP Client 索引 |
| `java` | Tree-sitter 语法、光标上下文、类型和 schema |
| `spring` | 类路径和方法路径的拼接、动词并集，以及 JAX-RS 动词 |
| `model` | 各渠道共用的 `ApiFile` 和示例生成 |
| `export` | OpenAPI、JSON、Markdown、cURL、`.http`、TypeScript、Postman、YAML、XML |
| `integrations` | Apifox 与 YApi。令牌只走已声明的密钥名 |
| `config` | `.easy-api.yaml`，含 profiles 和 rules。缺键和显式空值不是一回事 |
| `present` | 路径、完整地址、签名、包装器解包、目录名、诊断等级 |
| `migrate` | EasyYapi 的声明式属性。不执行 Groovy |

所有渠道消费同一次 `java::analyze` 结果。按需读取点名的类型，不要启动时扫整个工程。

## 解析

用 Tree-sitter Java 建树，禁止用正则模拟 Java 语法。

- `tree-sitter = "=0.24.7"`，`tree-sitter-java = "=0.23.5"`。0.25 以上的 tree-sitter 与这条语法的 ABI 不兼容。
- 光标坐标与编辑器一致：0 基行号，UTF-16 列。算法在 `java/cursor.rs`。
- 紧贴方法、中间只有空白和注释的 Javadoc 算该方法；中间隔着空行则选中整个类型。
- 路径常量是 `static final String` 和接口常量。其它文件按简单名加载；加载不到就报 `constant \`ApiPaths.BOOKS\` is not defined in this file`，不要猜路径。
- 内层类型的 `@RequestMapping` 不继承外层类的前缀。
- 组合注解：注解声明自身带有 Spring 映射注解时生效。使用处的 `value` / `path`，以及 `@AliasFor` 到 `@RequestMapping` 属性（如 `path`、`method`）的重映射会合并进导出。
- 找不到的类型导出为 unresolved，并写入警告。路径表达式无法解析或动词交集为空时，该方法失败。
- 循环类型在 schema 里是 `$ref`，JSON 示例里是 `null` 并带警告。
- 泛型参数要先替换，再解释父类。`class Page<T> extends Envelope<List<T>>` 不能把 `T` 留在父类参数里。
- 找不到的类型、解析失败的文件、下界通配符，都是 `SchemaBody::Unresolved` 加诊断。不要生成空对象并当作成功。
- 源码里的字段（含 private）代表 Jackson 属性，用来覆盖 Lombok 不在源码里的 getter。`@JsonProperty(access)` 区分请求和响应。
- 子控制器没有类级映射时，继承父类或接口的类级路径和映射方法。方法来源用 `inherited` 标记，因为它们的字节偏移不在当前文件里。
- 诊断进入 `ApiFile.warnings`，并写入 OpenAPI `info.x-easyapi-diagnostics`。
- 上传结果要看 YApi `errcode` 和 Apifox 的 `success` / `error`。不要因为 HTTP 200 就当作成功。不要默认删除远程接口。
- 字符串示例用字段名。`format` 为 `date`、`date-time`、`time`、`uuid`、`uri`、`email` 时用固定示例。整数和小数默认 `1`，有 `minimum` 时用下界（`exclusiveMinimum` 再加 1）。
- OpenAPI 的 `$ref` 是 `#/components/schemas/`。Copy DTO as JSON Schema 的 `$ref` 是 `#/$defs/`，并且只写出从该类型能到达的 schema。导出的 OpenAPI 只保留选中接口能到达的 schema。
- cURL 和 `.http` 对每个动词 × 路径各写一条。路径和 query 用上面的示例值，并带上配置里的 `headers`。Call API 不发送假的 Bearer 令牌；`.http` 里仍写 `@token`。

`Project::language_server_request` 拒绝 LSP 方法。`Project::symbols` 不是类型检查器。JDT 和 JavaParser 不能放进 WASM 组件。跨文件类型用 `project.read` 和 `find_files("**/{Name}.java")`，继续用 Tree-sitter。

HTTP Client 的 `endpoints` 每次要返回完整列表，因此只扫 `*Controller.java`、`*Resource.java`、`*Api.java`，最多 500 个，跳过 `target/` 和 `build/`。这个调用在后台，不能弹窗。

## 网络和密钥

`{{secret:名称}}` 只在请求头里被替换。Apifox 使用 `Authorization: Bearer {{secret:apifox-token}}`。YApi 的 `token` 在表单正文里，所以每次上传用 `host::input` 询问，再 `secret_set`，正文只用刚输入的值。不要把令牌写进 YAML、日志、通知或命令返回值。密钥名只能用小写字母、数字、`.`、`-`、`_`。

明文 HTTP 只对 localhost、127.0.0.1，以及 `serverBaseUrl` / `yapiServer` 这两个设置放行。其它 https 主机走 `net:ask`。

## 验证

```bash
cargo test
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
export WASI_SDK_PATH=/path/to/wasi-sdk-34.0-x86_64-linux
openidea-plugin build
openidea-plugin check
```

`tests/fixtures` 里的 `/*^*/` 标出光标，`.url`、`.err`、`.warn` 是期望结果。测试通过 `MockHost` 走真实命令。`openidea-plugin check` 等于安装前校验。本环境没有 OpenIDEA 图形界面，不能代替在编辑器里右键点击。

WASM 编译 Tree-sitter 的 C 代码需要 wasi-sdk，设置 `WASI_SDK_PATH` 后再构建。不要把 `/tmp` 路径写进仓库。
