# EasyApi

OpenIDEA 的 Java Spring MVC 接口导出插件。在编辑器里定位当前方法，解析映射，再复制、导出或上传。它是导出辅助，不是接口管理平台。

第一阶段只做一件能安装运行的事：在 Java 编辑器中定位光标所在的 Spring MVC 方法，并把 URL 复制到剪贴板。

## 使用

在 Java 文件中把光标放进控制器方法（方法体、签名、映射注解，或紧贴该方法的 Javadoc），然后：

- 右键 **EasyApi → Copy API URL**
- 或按 `Ctrl+Alt+U`（macOS 为 `Cmd+Alt+U`）。快捷键若已被占用，OpenIDEA 会丢弃这一条。

复制结果是 HTTP 方法和路径，一种组合一行：

```text
GET /api/users/{id}
```

`@RequestMapping` 没有指定动词时，方法写成 `*`。类上的路径和方法上的路径按 Spring 的方式拼接，`@GetMapping("/")` 会保留末尾的 `/`。同一个方法有多条路径或多个动词时，每条各占一行。

类上没有 `@Controller` 或 `@RestController`，但方法上有映射注解时，URL 仍会复制，通知里给出警告。警告不进入剪贴板。

其余菜单项已经注册，避免子菜单被收成单独一项，但它们会明确失败并写明计划阶段，不会假装已经导出或上传。

## 第一阶段的范围

只读当前编辑器里的这一个 Java 文件。

- 识别 `@RestController`、`@Controller`、`@RequestMapping`，以及 `@GetMapping`、`@PostMapping`、`@PutMapping`、`@DeleteMapping`、`@PatchMapping`。全限定名可以。
- 合并类路径和方法路径，并处理类级 `method` 与方法级动词的交集。
- 解析本文件里的 `static final String` 和接口常量，包括字符串拼接和文本块。
- 光标使用和编辑器相同的坐标：从 0 开始的行，UTF-16 列。

还不做这些事：

- 跨文件常量、自定义组合注解、查询参数、请求体、泛型、DTO、Record 的字段结构。
- OpenAPI、Markdown、cURL、JSON 示例。
- Apifox、YApi、HTTP Client。
- 按目录批量导出，以及 `.easy-api.yaml`。

找不到常量、方法不是接口、光标不在方法里，命令会失败并说明原因，不会猜一个 URL。

## 构建和安装

目标宿主是 OpenIDEA **0.1.56**，插件 API **1.19**。不要对着 `main` 上的 1.20 编译，那个组件在 0.1.56 里加载不了。

```bash
cargo test
```

WASM 组件要编译 Tree-sitter 的 C 解析器，需要 [wasi-sdk](https://github.com/WebAssembly/wasi-sdk/releases)（本仓库用 34 验证过）：

```bash
export WASI_SDK_PATH=/path/to/wasi-sdk-34.0-x86_64-linux
openidea-plugin build    # 写出 dist/plugin.wasm，并做一次检查
openidea-plugin check
```

`openidea-plugin` 与 0.1.56 一起发布，版本行应包含 `plugin API 1.19.0`。`check` 和「从磁盘安装插件」使用同一套校验：清单、能力说明、图标、引擎版本，以及组件只导入插件 API 和 WASI。

安装：在 OpenIDEA 中执行 `openidea-plugin link` 做开发链接，或用「从磁盘安装」选择本目录。安装后打开一个 Java 文件，右键应出现 **EasyApi**。

这里完成了 `cargo test`、`cargo clippy`、`openidea-plugin build` 和 `openidea-plugin check`。组件报告插件 API 1.19，13 个命令、13 个菜单项、1 个快捷键。当前环境没有可点击的 OpenIDEA 窗口，所以没有做过编辑器里的右键点击验证。

## 许可

Apache-2.0。行为上参考 EasyYapi，不包含其 AGPL 实现。
