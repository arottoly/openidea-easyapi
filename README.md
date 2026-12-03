# EasyApi

OpenIDEA 的 Java Spring MVC 接口导出插件。在编辑器或项目树里选中代码，解析映射和类型，再复制、预览、导出或上传。它是导出辅助，不是接口管理平台。

## 使用

在 Java 文件中把光标放进控制器方法（方法体、签名、映射注解，或紧贴该方法的 Javadoc）。光标在类里但不在方法上时，作用范围是这个类的全部接口。项目树里可以选中 Java 文件或目录。

右键 **EasyApi**：

| 菜单 | 结果 |
| --- | --- |
| Copy API URL | 剪贴板，一行一个 `GET /api/users/{id}`。未指定动词时写成 `*`。快捷键 `Ctrl+Alt+U`（macOS `Cmd+Alt+U`） |
| Copy cURL | 每个动词和路径一条 curl。路径、query 和请求头用示例值，并带上 `.easy-api.yaml` 里的 `headers` |
| Copy Request JSON / Copy Response JSON | 请求体或响应的 JSON 示例。没有请求体时，复制 query 参数组成的 JSON |
| Copy DTO as JSON / Copy DTO as JSON Schema | 光标所在类型；没有字段时用方法的返回类型 |
| Preview API | 在只读标签页里打开 Markdown，命令结果也是这段 Markdown |
| Export OpenAPI (JSON / YAML) / Export Markdown | 写入项目的 `easy-api/`，同时复制到剪贴板并打开标签页。通知只写路径和接口数量，完整文档在剪贴板和标签页 |
| Call API | 打开 IntelliJ 风格的 `.http` 标签，并按当前服务器地址发一次请求。query 使用示例值 |
| Upload to Apifox / Upload to YApi | 上传同一份 OpenAPI |

多个接口时，导出和上传会先让你勾选，再确认。复制 URL 不确认，类范围内的接口会全部复制。导出的 OpenAPI 只保留选中接口用到的 schema。

JSON 示例里，字符串用字段名；`date`、`date-time`、`uuid`、`email` 等 format 用对应的示例值；整数和小数默认是 `1`，有 `minimum` 时用那个下界。Copy DTO as JSON Schema 里的 `$ref` 指向 `#/$defs/`。

类上没有 `@Controller` 或 `@RestController` 时仍会导出，通知里给出警告。警告不进入剪贴板。

## 解析

只解析当前选择和它点名的类型，不在启动时扫描整个工程。语法树来自 Tree-sitter Java。

- `@RestController`、`@Controller`、`@RequestMapping` 和各动词注解。类路径与方法路径按 Spring 的方式拼接。
- 本文件的 `static final String` 和接口常量。其它文件里的常量会按类型名读取；读不到就失败，不猜路径。
- 同一文件或另一个文件里、自身带有映射注解的组合注解。使用处的 `value` / `path` 覆盖元注解上的路径。不实现完整的 `@AliasFor`。
- 参数：`@PathVariable`、`@RequestParam`、`@RequestHeader`、`@RequestBody`。没有注解的简单类型当作 query，复杂类型按字段展开，嵌套字段用点号，最多 4 层。
- DTO、VO、Record、枚举、父类字段、集合、Map，以及 `ApiRes<PageRes<UserVO>>` 这种嵌套泛型。
- Jackson 的 `@JsonProperty`、`@JsonIgnore`、`@JsonIgnoreProperties`。
- `jakarta` / `javax` 的校验注解，以及 Swagger / OpenAPI 的说明注解。
- 类型对不上、下界通配符 `? super T`、以及读不到源码的依赖，都导出为 unresolved，并写入诊断。不会当成空对象后记为成功。
- 泛型会替换进父类参数。`PageResult<T> extends Envelope<List<T>>` 在 `T = OrderVO` 时，`data` 是 `OrderVO` 数组。
- 子类没有自己的类级 `@RequestMapping` 时，使用父类或接口上的类级路径，并带上那里声明的映射方法。子类声明了类级路径时，不再拼接父类路径。
- Record 组件上的校验注解会进入 schema。字段 Javadoc 在没有 Swagger 说明时作为字段描述。
- `@JsonProperty(access = READ_ONLY)` 只出现在响应，`WRITE_ONLY` 只出现在请求。两边形状不同时，schema 名带 `__request` 或 `__response`。
- `MultipartFile` 导出为 `multipart/form-data`。`Resource` 和 `produces = "application/octet-stream"` 导出为二进制下载。`byte[]` 按 Jackson 导出为 base64 字符串。`SseEmitter` 的媒体类型是 `text/event-stream`，没有静态事件 schema。
- `@Size` 在字符串上是 `minLength`，在集合上是 `minItems`。
- `@AuthenticationPrincipal`、`@RequestAttribute`、`@SessionAttribute` 以及配置里的注入类型不会被展开成 query。`@CookieValue` 导出为 cookie。
- 诊断写在结果的 warnings 里，OpenAPI 的 `info.x-easyapi-diagnostics` 也会带上。路径常量缺失或动词冲突仍会让该方法失败。

HTTP Client 索引只看 `*Controller.java`、`*Resource.java`、`*Api.java`，最多 500 个文件，跳过 `target/` 和 `build/`。

## 配置

项目根目录的 `.easy-api.yaml`：

```yaml
info:
  title: Shop
  version: "1.0"
server: http://localhost:8080
group: Users
ignoreTypes:
  - Pageable
ignoreFields: [password]
ignoreOperations:
  - UserController.hidden
typeMappings:
  com.example.Money: number
headers:
  - name: X-Tenant
    value: demo
authAnnotations: [PreAuthorize]
apifox:
  projectId: "123"
  overwrite: AUTO_MERGE
yapi:
  server: https://yapi.example.com
  merge: good
```

`overwrite` 可以是 `OVERWRITE_EXISTING`、`AUTO_MERGE`、`KEEP_EXISTING`、`CREATE_NEW`。`merge` 可以是 `normal`、`good`、`merge`。

设置页可以填写服务器地址、文档标题、Apifox 项目 ID 和 YApi 服务器。YAML 里写了非默认值时，以 YAML 为准。

配置优先级：`.easy-api.yaml` 里的非默认值优先于设置页。设置页只填补 YAML 没写、或仍是默认值的项。令牌不进这个文件，也不进日志或命令结果：

- Apifox 令牌存在安全存储 `apifox-token`。请求头是 `Authorization: Bearer {{secret:apifox-token}}`，由 OpenIDEA 替换，插件读不到令牌。
- YApi 的官方导入接口把令牌放在表单正文里，而 OpenIDEA 只替换请求头里的密钥。因此每次上传都会再问一次令牌，问到的值会写入安全存储，但下一次上传不能从安全存储读回来。
- 上传不会删除远程接口。HTTP 2xx 之外，YApi 的 `errcode != 0` 和 Apifox 的 `success: false` 或 `error` 都算失败，并在结果里带上原因。

还没做的能力写在 [ROADMAP.md](ROADMAP.md)。这里的回归样例是 `tests/fixtures/parse` 里的多文件工程，不是一份外部的大型多模块仓库。

## 构建和安装

目标宿主是 OpenIDEA **0.1.56**，插件 API **1.19**。不要对着更新的 API 编译，那个组件在 0.1.56 里加载不了。

```bash
cargo test
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
```

WASM 组件要编译 Tree-sitter 的 C 解析器，需要 [wasi-sdk](https://github.com/WebAssembly/wasi-sdk/releases)（本仓库用 34 验证过）：

```bash
export WASI_SDK_PATH=/path/to/wasi-sdk-34.0-x86_64-linux
openidea-plugin build
openidea-plugin check
```

`openidea-plugin` 与 0.1.56 一起发布，版本行应包含 `plugin API 1.19.0`。安装：在 OpenIDEA 中执行 `openidea-plugin link`，或用「从磁盘安装」选择本目录。

这里完成了测试、静态检查、WASM 构建和 `openidea-plugin check`。当前环境没有可点击的 OpenIDEA 窗口，所以没有做过编辑器里的右键点击验证。

## 许可

Apache-2.0。行为上参考 EasyYapi，不包含其 AGPL 实现。
