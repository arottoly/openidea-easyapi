# EasyApi 开发约定

面向后续阶段的约束。第一阶段已经能安装：Java 编辑器菜单、定位当前方法、Copy API URL。

## 版本

- 宿主：OpenIDEA **v0.1.56**。`plugin.toml` 的 `engines.openidea` 是 `^1.19`。
- WIT：`openidea:plugin@1.19.0`。SDK 依赖是 `openidea-plugin`，git tag `v0.1.56`。
- 不要改到仓库 `main`。v0.1.57 起插件 API 是 1.20，用更新的 minor 编出来的组件在 0.1.56 中拒绝加载。
- Rust edition 2024。工具链文件固定 stable，并带上 `wasm32-wasip2`、rustfmt、clippy。

只使用该 tag 的 SDK 里真实存在的类型和方法。`Plugin::run_command`、`Invocation::editor`、`TextEditor::{path, language, document, selections}`、`host::copy_to_clipboard`、`host::notify`、`MockHost` 都在 0.1.56 的 `sdk/rust/openidea-plugin` 中。

## 模块

一个 crate，普通模块，不要拆 workspace，不要加依赖注入。

| 模块 | 职责 | 现状 |
| --- | --- | --- |
| `commands` | 命令编排 | Copy API URL 已实现；其余命令返回失败并写明阶段 |
| `java` | 当前文件的语法和光标 | Tree-sitter，只看焦点缓冲区 |
| `spring` | 路径与 HTTP 方法组合 | 类路径和方法路径的拼接、动词交集 |
| `model` | 各导出渠道共用的结果 | 只有类名、方法名、URL、警告 |
| `export` | OpenAPI、JSON、Markdown | 空。第二阶段再写 |
| `integrations` | Apifox、YApi、HTTP Client | 空。第三、四阶段再写 |
| `config` | `.easy-api.yaml` 与密钥 | 空。密钥将来走安全存储，不进配置文件和日志 |

所有导出渠道必须消费同一次解析结果，不要每个渠道各解析一遍。默认按需解析当前文件和它引用的类型，不要启动时扫整个工程。

菜单注册了全部 13 项，因为 OpenIDEA 会把只有一个可见项的子菜单收成普通菜单项。未实现的命令必须返回 `Error::Failed`，写清名称和阶段，不能返回成功或写死的示例。

## 解析

用 Tree-sitter Java 建树，禁止用正则模拟 Java 语法。

- `tree-sitter = "=0.24.7"`，`tree-sitter-java = "=0.23.5"`。0.25 以上的 tree-sitter 与这条语法的 ABI 不兼容，不要单独升级其中一个。
- 光标坐标与编辑器一致：0 基行号，UTF-16 列。算法在 `java/cursor.rs`，不要改成字节列。
- 注释在语法树上位于方法节点之外。紧贴方法、中间只有空白和注释的 Javadoc 算该方法；中间隔着空行则不算。
- 路径常量只解析本文件的 `static final String` 和接口常量，含拼接和文本块。另一个编译单元里的常量要报错，例如 “constant `ApiPaths.BOOKS` is not defined in this file”。不要猜路径。
- 内层类型的 `@RequestMapping` 不继承外层类的前缀。
- 类上没有 `@Controller` / `@RestController` 时仍复制 URL，并在通知里警告。
- `@GetMapping()` 在这条语法里是带空参数列表的注解，按「没有额外路径」处理。

## 语义能力的取舍

第一阶段证实了这些限制，后续不要绕过它们装成已经做完：

- Tree-sitter 在 `wasm32-wasip2` 上可以工作。`tree-sitter` 和 `tree-sitter-java` 都要编译 C，系统 clang 没有 WASI sysroot。设置 `WASI_SDK_PATH`（已用 wasi-sdk 34 验证）后再 `openidea-plugin build`。产物是 `dist/plugin.wasm`，组件报告插件 API 1.19。
- `Project::language_server_request` 拒绝 LSP 自己的方法，包括 `textDocument/…`、`workspace/…`、`initialize` 和 `$/…`。不能向 Java 语言服务器要 hover、definition 或类型信息。
- `Project::symbols` 只是当前内存索引的模糊名称搜索，不读文件，也不等待 LSP。OpenIDEA 文档写明类型解析和成员查询留到 API 2.0。它不能当作类型检查器。
- JDT 和 JavaParser 是 JVM 程序，不能放进 WASM 组件。`run_process` 可以启动外部程序，但需要用户机器上的 JDK 和单独授予的 `process:` 能力，第一阶段不使用。

因此第一阶段的解析是当前缓冲区的结构解析，不是类型检查。第二阶段做泛型和跨文件 DTO 时，优先用 `project.read` 按需读取相关 Java 文件，继续用 Tree-sitter 做结构绑定。只有结构绑定无法确定类型参数时，再评估外部 Java 解析器，并在这里记下它增加的安装条件和能力。不要用正则补上类型系统。

## 验证

```bash
cargo test
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
export WASI_SDK_PATH=/path/to/wasi-sdk-34.0-x86_64-linux
openidea-plugin build
openidea-plugin check
```

解析测试使用 `tests/fixtures` 里的真实 Java 源码。`/*^*/` 标出光标，旁边的 `.url`、`.err`、`.warn` 是期望结果。测试通过 `MockHost` 走真实的 `copy-api-url` 命令，不要把解析结果写死在测试里代替命令。

`openidea-plugin check` 是磁盘安装前的同一套校验。本环境没有 OpenIDEA 图形界面，不能代替在编辑器里右键点击。有界面时要打开 Java 文件，确认 **EasyApi** 子菜单，并对一个带 `@GetMapping` 的方法执行 Copy API URL。

## 阶段

1. 菜单、读取编辑器、定位方法、Copy API URL。已完成。
2. Spring MVC 参数与类型、泛型、OpenAPI JSON/YAML、请求和响应 JSON 示例。
3. Apifox、YApi、`.easy-api.yaml`、批量选择。凭证只用安全存储。
4. Preview API、HTTP Client、cURL、Markdown。

不要把这个插件做成 API Explorer、契约平台、Agent 或后台服务。界面优先用 OpenIDEA 自己的菜单、设置、快捷键、编辑器和 HTTP Client。
