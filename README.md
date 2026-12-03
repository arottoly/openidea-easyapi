# EasyApi

OpenIDEA 的 Java Spring MVC 接口导出插件。在编辑器或项目树里选中代码，解析映射和类型，再复制、预览、导出或上传。它是导出辅助，不是接口管理平台。

## 使用

在 Java 文件中把光标放进控制器方法（方法体、签名、映射注解，或紧贴该方法的 Javadoc）。光标在类里但不在方法上时，作用范围是这个类的全部接口。项目树里可以选中 Java 文件或目录。

右键 **EasyApi**。OpenIDEA 的上下文菜单只有一层子菜单，没有分隔线，所以「导出为」「复制为」「字段转换」都写在命令标题里，而不是再套一层菜单。光标移动后插件会设置 `plugin.easyapi.target`：映射方法显示调用和复制，控制器或文件显示批量导出，普通数据类只显示 Fields to。项目树里没有 Call API，也没有只适用于单个接口的复制。

| 菜单 | 结果 |
| --- | --- |
| Upload to Default Target | 按 Export Profile 匹配目标。快捷键 `Alt+Shift+U`，可在快捷键设置里改，不会抢走 IDE 已有的键 |
| Upload to Apifox / Upload to YApi | 只匹配对应平台的配置组；没有配置组时走原来的项目设置 |
| Export OpenAPI / Markdown / Postman | 写入 `easy-api/`，复制到剪贴板并打开标签页。Postman 是 Collection v2.1，令牌是 `{{token}}` |
| Preview API / Inspect API | 预览 Markdown。Inspect 给每条诊断标上 ERROR、WARNING 或 INFO。ERROR 会阻止上传 |
| Call API / Generate HTTP File | Call 打开发起请求的 `.http` 并发送一次。Generate 只生成文件，不发送。认证写成空的 `@token`，不写入真实令牌 |
| Copy API Path / Copy Full URL / Copy API URL | 路径不含动词和服务器。完整地址拼 `server`、`contextPath` 和方法路径，保留 `{id}`。Copy API URL 仍是 `GET /path`，快捷键 `Ctrl+Alt+U` |
| Copy API Signature / Copy API as Markdown | 给同事或编码助手的短签名，或一份可粘贴的 Markdown |
| Copy Response Data | 只复制 `response.wrappers` 里声明的包装类型的数据字段。响应里碰巧有 `data` 不会被解开 |
| Fields to … / Preview Schema | 在 DTO、VO、Record 上把同一份 schema 转成 JSON、JSON Schema、TypeScript、YAML、Markdown 表或通用 XML |
| Open in Apifox / Open in YApi | 只打开平台返回过的 http(s) 地址。没有记录时提示先上传，不猜测 URL |
| Repeat Last Export | 重复上一次 EasyApi 命令。快捷键 `Alt+Shift+E` |
| Migrate EasyYapi Rules | 读项目根的 `.easy.api.config`，预览能转换的声明式规则。不执行 Groovy，不覆盖原文件 |

多个接口时，导出和上传会先让你勾选，再确认。配置组不同的一批接口会先展示分组计划。复制 URL 不确认。导出的 OpenAPI 只保留选中接口用到的 schema。

JSON 示例由同一套生成器产生，模式在 `examples.mode`：`default` 用 `"string"`、`1`、`true`；`example` 按字段名和 format；`random` 在约束内取值，相同 `seed` 结果相同；`minimal` 只保留已知必填字段。`password`、`token`、`secret` 只生成占位符。Copy DTO as JSON Schema 里的 `$ref` 指向 `#/$defs/`。

类上没有 `@Controller` 或 `@RestController` 时仍会导出，通知里给出警告。警告不进入剪贴板。

## 解析

只解析当前选择和它点名的类型，不在启动时扫描整个工程。语法树来自 Tree-sitter Java。

- `@RestController`、`@Controller`、`@RequestMapping` 和各动词注解。类路径与方法路径按 Spring 的方式拼接。
- `@FeignClient` 标为出站客户端，默认不和控制器一起上传。Jakarta REST 的 `@Path` 与 `@GET`、`@POST`、`@PUT`、`@DELETE`、`@PATCH`，以及 `@PathParam`、`@QueryParam`、`@HeaderParam`、`@BeanParam`、`@Consumes`、`@Produces`，走同一套 schema。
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
- Javadoc 的第一句是摘要，其余是描述。`@param`、`@return`、`@throws`、`@deprecated`、`@since` 会进入文档。`@throws` 不会被猜成 HTTP 状态码。`@api.name`、`@api.group`、`@api.ignore`、`@api.example`、`@api.mock`、`@api.required`、`@api.status`、`@api.order`、`@api.description` 只影响文档。项目规则优先于这些标签，标签优先于 Swagger，再其次是标准 Javadoc 和符号名。

HTTP Client 索引只看 `*Controller.java`、`*Resource.java`、`*Api.java`、`*Client.java`，最多 500 个文件，跳过 `target/` 和 `build/`。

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

一个工程里有多套文档项目时，用 `profiles`。同一类条件里的多个模式是或，不同条件是与。优先级用显式的 `priority`，不会按 YAML 里的先后静默挑选。没有命中时才用 `defaults.profile`。示例见 [examples/easy-api.yaml](examples/easy-api.yaml)。

```yaml
defaults:
  profile: student
profiles:
  student:
    name: 学生端接口
    platform: yapi
    server: https://yapi.example.com
    token-ref: yapi-student
    match:
      paths:
        - /student/**
    category:
      strategy: package
      strip-prefix: com.example.student
      aliases:
        student: 学生端
    import-strategy: smart-merge
```

`import-strategy` 的 `smart-merge` 对应 Apifox `AUTO_MERGE` 和 YApi `good`，`overwrite` 对应 `OVERWRITE_EXISTING` 和 `merge`，`create-only` 对应 Apifox `KEEP_EXISTING` 和 YApi `normal`。`KEEP_EXISTING` 是平台「保留已有定义」的行为，不是逐条跳过的保证。导入响应里没有逐条计数时，结果只写批次是否成功，不编造新增或更新数量。目录名写进 OpenAPI tag；平台是否把它显示成多级目录，以导入器为准。429、502、503、504 对可覆盖的导入会再请求一次。`create-only` 不自动重试。

`rules` 可以忽略参数类型、注解、字段和路径，补充类型映射、示例和认证注解。`response.wrappers` 用全限定名声明统一包装，只影响 Copy Response Data。`examples` 和 `typescript` 控制示例与 TypeScript。旧的扁平键仍然有效。

设置页可以填写服务器地址、文档标题、Apifox 项目 ID 和 YApi 服务器。优先级是：本次操作、项目 YAML、IDE 项目设置、IDE 全局设置、内置默认值。YAML 里写了的键算已配置，即使值等于默认值或为空；没写的键才由设置页补上。

令牌不进这个文件，也不进日志、剪贴板或生成的 HTTP / cURL：

- 可用的密钥名只有清单里声明的 `apifox-token`、`yapi-token`、`apifox-admin`、`yapi-student`、`yapi-teacher`。`token-ref` 必须是其中之一。OpenIDEA 不允许运行时再注册一个密钥名，所以不能为了多配置组把令牌写进 YAML。
- Apifox 请求头是 `Authorization: Bearer {{secret:名称}}`，由 OpenIDEA 替换，插件读不到令牌。
- YApi 的官方导入接口把令牌放在表单正文里，而 OpenIDEA 只替换请求头里的密钥。因此每次上传都会再问一次令牌，问到的值会写入对应的密钥名，但下一次上传不能从安全存储读回来。
- 上传不会删除远程接口。HTTP 2xx 之外，YApi 的 `errcode != 0` 和 Apifox 的 `success: false` 或 `error` 都算失败，并在结果里带上原因。

菜单标题跟随 IDE 语言，`locales/zh-CN.json` 提供简体中文。运行时通知在 `host::locale()` 以 `zh` 开头时使用中文。还没做的能力写在 [ROADMAP.md](ROADMAP.md)。这里的回归样例是 `tests/fixtures/parse` 里的多文件工程，不是一份外部的大型多模块仓库。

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
