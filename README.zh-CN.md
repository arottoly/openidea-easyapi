# EasyApi

![EasyApi](icon.svg)

EasyApi 是一款面向 Java 开发者的轻量级 OpenIDEA 接口导出插件，能够直接从 Java 源码解析接口结构，并快速生成、导出或上传 API 文档。

它是导出辅助，不是接口管理平台，也不是 Agent 或后台扫描服务。

English: [README.md](README.md)

插件 ID：`arottoly.easyapi`。版本 0.3.3。目标宿主是 OpenIDEA 0.1.57（插件 API 1.20）。

## 功能

- 按光标区分映射方法、控制器、Java 文件和数据类。OpenIDEA 的上下文菜单只有一层子菜单，没有分隔线，所以每个动作都是独立命令。光标处理会设置 `plugin.arottoly.easyapi.target`。
- 上传到 Apifox 或 YApi，也可以按 Export Profile 选择默认目标。
- 导出 OpenAPI JSON、OpenAPI YAML、Markdown 和 Postman Collection v2.1。
- 预览、检查、调用，以及生成 `.http` 文件。Call 会发送一次。Generate 只写文件。
- 复制路径、完整地址、`METHOD /path`、短签名、cURL、请求 JSON、响应 JSON、解开包装后的响应数据，或 Markdown。
- 把 DTO、VO 或 Record 转成 JSON、JSON Schema、TypeScript、YAML、Markdown 表或通用 XML 示例。
- 所有 JSON 示例共用一个生成器：`default`、`example`、`random`（可固定 seed）和 `minimal`。
- 项目 YAML 配置配置组、忽略规则、类型映射、响应包装和示例。旧的扁平键仍然有效。
- 简体中文跟随 IDE 语言（`locales/zh-CN.json` 和 `host::locale()`）。

还没做的能力写在 [ROADMAP.md](ROADMAP.md)。这里只写已经实现、并且由测试和 `openidea-plugin check` 覆盖的行为。

## 安装

需要 OpenIDEA 0.1.57，或任何实现插件 API 1.20 的构建。

社区市场上架 PR 被维护者合并之后，EasyApi 会出现在设置 › 插件 › 可用。在那之前，从 GitHub Release 安装签名包：

1. 从 [Releases](https://github.com/arottoly/openidea-easyapi/releases) 下载 `arottoly.easyapi-<version>.oiplugin`。文件名里的版本与 `plugin.toml` 一致。
2. 在 OpenIDEA 里选择「从磁盘安装」。

也可以在本仓库检出后执行：

```bash
openidea-plugin link
```

`openidea-plugin` 必须是 0.1.57 的二进制，版本行包含 `plugin API 1.20.0`。用更新的 API 编出来的组件在 0.1.57 里加载不了，这个 1.20 的包也不能装进 0.1.56。

## 使用

在 Java 文件中把光标放进控制器方法（方法体、签名、映射注解，或紧贴该方法的 Javadoc）。光标在类里但不在方法上时，作用范围是这个类的全部接口。项目树里可以选中 Java 文件或目录。

右键 **EasyApi**。映射方法显示调用和复制，控制器或文件显示批量导出，普通数据类只显示 Fields to。项目树里没有 Call API，也没有只适用于单个接口的复制。

| 菜单 | 结果 |
| --- | --- |
| Upload to Default Target | 按 Export Profile 匹配目标。快捷键 `Alt+Shift+U`，可在快捷键设置里改 |
| Upload to Apifox / Upload to YApi | 只匹配对应平台的配置组；没有配置组时走原来的项目设置 |
| Export OpenAPI / Markdown / Postman | 写入 `easy-api/`，复制到剪贴板并打开标签页。Postman 是 Collection v2.1，令牌是 `{{token}}` |
| Preview API / Inspect API | 预览 Markdown。Inspect 给每条诊断标上 ERROR、WARNING 或 INFO。ERROR 会阻止上传 |
| Call API / Generate HTTP File | Call 打开发起请求的 `.http` 并发送一次。Generate 只生成文件。认证写成空的 `@token`，不写入真实令牌 |
| Copy API Path / Copy Full URL / Copy API URL | 路径不含动词和服务器。完整地址拼 `server`、`contextPath` 和方法路径，保留 `{id}`。Copy API URL 仍是 `GET /path`，快捷键 `Ctrl+Alt+U` |
| Copy API Signature / Copy API as Markdown | 给同事或编码助手的短签名，或一份可粘贴的 Markdown |
| Copy Response Data | 只复制 `response.wrappers` 里声明的包装类型的数据字段。响应里碰巧有 `data` 不会被解开 |
| Fields to … / Preview Schema | 在 DTO、VO、Record 上把同一份 schema 转成 JSON、JSON Schema、TypeScript、YAML、Markdown 表或通用 XML |
| Open in Apifox / Open in YApi | 只打开平台返回过的 http(s) 地址。没有记录时提示先上传，不猜测 URL |
| Repeat Last Export | 重复上一次 EasyApi 命令。快捷键 `Alt+Shift+E` |
| Migrate EasyYapi Rules | 读项目根的 `.easy.api.config`，预览能转换的声明式规则。不执行 Groovy，不覆盖原文件 |

多个接口时，导出和上传会先让你勾选，再确认。配置组不同的一批接口会先展示分组计划。复制 URL 不确认。导出的 OpenAPI 只保留选中接口用到的 schema。

JSON 示例由同一套生成器产生，模式在 `examples.mode`：`default` 用 `"string"`、`1`、`true`；`example` 按字段名和 format；`random` 在约束内取值，相同 `seed` 结果相同；`minimal` 只保留已知必填字段。`password`、`token`、`secret` 只生成占位符。

类上没有 `@Controller` 或 `@RestController` 时仍会导出，通知里给出警告。警告不进入剪贴板。

## Apifox

项目 ID 写在 `.easy-api.yaml` 或 EasyApi 设置里。令牌不写在那里。

在 OpenIDEA 里保存密钥 `apifox-token` 或 `apifox-admin`。配置组的 `token-ref` 必须是清单里声明的名称。上传请求头是 `Authorization: Bearer {{secret:名称}}`，由 OpenIDEA 替换，插件读不到令牌。

`import-strategy: smart-merge` 对应 Apifox `AUTO_MERGE`，`overwrite` 对应 `OVERWRITE_EXISTING`，`create-only` 对应 `KEEP_EXISTING`。`KEEP_EXISTING` 是平台「保留已有定义」的行为，不是逐条跳过的保证。

## YApi

把 `yapi.server` 或配置组的 `server` 设成你的 YApi 地址，例如 `https://yapi.example.com`。令牌放在 `yapi-token`、`yapi-student` 或 `yapi-teacher`。

YApi 的官方导入接口把令牌放在表单正文里，而 OpenIDEA 只替换请求头里的密钥。因此每次上传都会再问一次令牌，问到的值会写入对应的密钥名，但不会打印，下一次上传也不能从安全存储读回来。

`smart-merge` 对应 YApi `good`，`overwrite` 对应 `merge`，`create-only` 对应 `normal`。

429、502、503、504 对可覆盖的导入会再请求一次。`create-only` 不自动重试。上传不会删除远程接口。HTTP 2xx 之外，YApi 的 `errcode != 0` 和 Apifox 的 `success: false` 都算失败。导入响应里没有逐条计数时，结果只写批次是否成功。

## OpenAPI

Export OpenAPI (JSON) 和 Export OpenAPI (YAML) 写出选中的接口。诊断进入 `info.x-easyapi-diagnostics`。路径常量缺失或动词冲突会让该方法失败。读不到的类型保持 unresolved，不会当成空对象。

## 规则

项目根目录的 `.easy-api.yaml`。完整示例是 [examples/easy-api.yaml](examples/easy-api.yaml)。字段说明见 [docs/configuration.zh-CN.md](docs/configuration.zh-CN.md)。

```yaml
defaults:
  profile: student
profiles:
  student:
    name: 学生端接口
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

同一类条件里的多个模式是或，不同条件是与。优先级相同不会按文件顺序静默挑选，会提示选择。没有命中时才用 `defaults.profile`。

配置优先级：本次操作、项目 YAML、IDE 项目设置、IDE 全局设置、内置默认值。YAML 里写了的键算已配置，即使值等于默认值或为空。没写的键才由设置页补上。

## 解析范围

只解析当前选择和它点名的类型。语法树来自 Tree-sitter Java。

- `@RestController`、`@Controller`、`@RequestMapping` 和各动词注解。类路径与方法路径按 Spring 的方式拼接。
- `@FeignClient` 标为出站客户端，默认不和控制器一起上传。
- Jakarta REST 的 `@Path` 与动词注解，以及 `@PathParam`、`@QueryParam`、`@HeaderParam`、`@BeanParam`、`@Consumes`、`@Produces`，走同一套 schema。
- 本文件的 `static final String` 和接口常量。其它文件里的常量按简单名读取；读不到就失败。
- 自身带有映射注解的组合注解。使用处的 `value` / `path`，以及指向 `@RequestMapping` 属性的 `@AliasFor` 重映射。
- DTO、VO、Record、枚举、父类字段、集合、Map，以及嵌套泛型。
- Jackson 读写差异、校验注解、Swagger 说明。
- Javadoc 摘要、正文和标准标签。`@throws` 不会被猜成 HTTP 状态。`@api.*` 只影响文档。
- 文档优先级：项目规则、EasyApi 自定义标签、Swagger、标准 Javadoc、符号名。

HTTP Client 索引只看 `*Controller.java`、`*Resource.java`、`*Api.java`、`*Client.java`，最多 500 个文件，跳过 `target/` 和 `build/`。

## 权限

| 能力 | 用途 |
| --- | --- |
| `editor.read` | 读取当前 Java 文件和光标 |
| `clipboard` | 复制路径、cURL、JSON 示例或导出的文档 |
| `project.read` | 读取 `.easy-api.yaml` 和方法点名的 Java 文件 |
| `project.write` | 把 OpenAPI、Markdown 或 Postman 写到 `easy-api/` |
| `secrets` | 把 Apifox 和 YApi 令牌放进系统密钥环。只能使用已声明的名称 |
| `storage` | 记住上一次命令，以及平台返回的远程文档地址 |
| `events` | 光标在方法、控制器和数据类之间移动时更新菜单 |
| `net:localhost`、`net:127.0.0.1` | 调用本机接口，或上传到本机 YApi |
| `net:api.apifox.com` | 把 OpenAPI 上传到 Apifox |
| `net:ask` | 在你批准之后，访问 `.easy-api.yaml` 里写出的 https 主机 |
| `net:setting:serverBaseUrl` 与对应的 `net.http` | 调用设置里的接口服务器，包括你显式配置的明文 HTTP |
| `net:setting:yapiServer` 与对应的 `net.http` | 上传到设置里的 YApi 服务器，包括你显式配置的明文 HTTP |

没有 `process:` 权限。令牌不会进入 YAML、日志、剪贴板、cURL 或 `.http` 文件。

## 已知限制

- 只有一层子菜单。
- 不能在运行时新增密钥名。
- YApi 的表单令牌不能直接使用只替换请求头的密钥。
- 目录名写入 OpenAPI tag。平台是否显示成多级目录，以导入器为准。
- 平台只返回批次结果时，不编造逐条新增或更新数量。
- 目前按简单名解析类型，不同包里的同名类可能冲突。
- 未实现源码里看不见的 Lombok 访问器、`@ControllerAdvice` / `@ExceptionHandler`，以及 WebFlux `RouterFunction` 路由。
- 没有 Properties 导出。
- EasyYapi 的 Groovy、JavaScript 和 v3 过滤器只报告、不执行。
- 这里跑过单元测试、Clippy 和 `openidea-plugin check`。没有在 OpenIDEA 窗口里点过右键。

## 构建

Rust 1.100.1，edition 2024，目标 `wasm32-wasip2`。Tree-sitter 的 C 解析器需要 WASI SDK 34。

```bash
export WASI_SDK_PATH=/path/to/wasi-sdk-34.0-x86_64-linux
cargo test
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
openidea-plugin build
openidea-plugin check
```

发布步骤见 [docs/publishing.md](docs/publishing.md)。

## 反馈

到 <https://github.com/arottoly/openidea-easyapi/issues> 提问题。不要粘贴令牌、签名私钥或私有源码。

## 许可

[Apache-2.0](LICENSE)。Copyright 2026 arotto。

行为上参考 EasyYapi，不包含其 AGPL 实现。
