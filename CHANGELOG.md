# 变更记录

## 0.3.3

- 用真实的 Spring Framework 6.2.8（`PathPattern.combine`、`RequestMethodsRequestCondition.combine`、`RequestMappingHandlerMapping`）生成对照数据，并逐项比对路径、动词、consumes/produces。
- `/**` 与 `{*var}` 的合并、以及 `**` / `{*...}` 不在末尾的非法模式，与 Spring 6.2.8 的失败方式对齐。
- 配置里的请求头只导出名字，不再把值写进 OpenAPI 描述。
- cURL 使用解析到的 `Content-Type`；multipart 的 `.http` 带上 boundary。
- Fields 的 YAML 会给看起来像布尔值的字符串和特殊键加引号。
- TypeScript `enum` 成员名会清洗成合法标识符。
- 未声明的 `token-ref`、未知的 `import-strategy`、以及带 `#` 的 Call URL 会被拒绝。
- YAML 列表里单独一行的 `-`（trim 后）仍能读到后面的映射项。
- 没有写 HTTP 方法时会警告：Spring 接受全部方法，导出/调用仍用 GET 作为占位。
- OpenAPI YAML 的数组项缩进正确，空 `schemas` 写成 `{}` 而不是带引号的字符串。
- Postman 对 multipart 使用 `formdata`，不再误写成 `urlencoded` + JSON `raw`。
- JAX-RS 的 `@CookieParam` / `@FormParam` 分别进 Cookie 与表单 body，不再落到 query。
- 配置里的 base URL 拒绝查询串；flow-style 映射会报错而不是静默忽略。
- 上传后保存的远程链接只接受 Apifox 或配置过的 YApi 主机。
- cURL 的 multipart 使用真实字段名；Cookie 参数进入 cURL / `.http` / Postman。
- 打开远程链接时再次校验主机白名单，避免打开已保存的可疑地址。
- JAX-RS `@Context` 注入参数不再被当成 query。
- Call API 使用解析到的 `Content-Type` 与认证头；multipart 只打开 `.http` 不发请求。
- 非 profile 上传不再丢掉 `contextPath`。
- `MediaType.*_VALUE` 会解析成真实媒体类型；multipart `.http` 会覆盖配置里的 Content-Type。
- YAML 会给数字、日期和 `TRUE` 这类标量加引号；TypeScript enum 避开保留字。
- Spring 6.2.8 对照集扩展到更多路径合并、媒体类型与 HandlerMapping（含 MediaType 常量、多 produces、表单 consumes、嵌套路径变量）。
- 与路径变量同名的未注解简单参数不再重复导出为 query；多 produces / 空表单 consumes 会警告并保留可导出契约。

## 0.3.2

- 构建目标改为 OpenIDEA 0.1.57（插件 API 1.20）。这个包不能装进 0.1.56。
- 类和方法都写了 HTTP 方法时，按 Spring 的规则取去重并集，不再取交集，也不再把类上的 GET 和方法上的 POST 当成错误。只有一侧写了动词时，仍然继承那一侧。
- 类路径上的 `/*`、`/**` 和 `/*.html` 按 Spring 的 PathPattern 规则拼接，不再把通配符原样留在地址里。
- 类上的 `produces` / `consumes` 会传给没有另写媒体类型的方法；方法上写了则覆盖类上的。`@Produces` 和 `@Consumes` 的位置参数会读到真正的媒体类型。
- 同一个元素上叠了多个 Spring 映射注解时，只保留第一个，并给出警告。`params`、`headers` 和未解析的 `${...}` 也会警告，不会静默当成完整契约。
- 路径变量 `{id:[0-9]+}` 和 `{*path}` 导出为 `{id}`、`{path}`。正则写在参数的 pattern 上，不再把 `:` 或 `*` 当成参数名。
- `Optional` 查询参数不再被展开成名为 Optional 的参数，并且不是必填。`@RequestBody(required = false)` 在 OpenAPI 里也不是必填。`HttpEntity` / `RequestEntity` 作为请求体，而不是查询对象。
- 实现类只覆盖同名方法中的一个重载时，接口上其余重载的映射仍会保留。`HttpHeaders`、`HttpMethod`、`MultipartHttpServletRequest` 这类注入参数不再变成查询参数。
- Postman 会为每个动词和每条路径各写一条请求，不再只保留第一个。同一路径上重复的动词会写进 OpenAPI 的诊断，避免后一条静默覆盖前一条。
- 同名重载不再共用一个 `operationId`。导出时的选择按条目而不是按 `类.方法`，不会一次选中所有同名方法。
- 复制签名会列出全部动词和路径。调用接口时如果还有别的动词，结果里会写明没有发送哪些。
- `.easy-api.yaml` 里引号中的 `#` 不再被当成注释。带 BOM 的文件可以解析。项目 ID、YApi 地址和请求头里的换行、斜杠或用户信息会被拒绝。配置解析失败时会警告，并且阻止上传，不再静默退回默认值。
- `com.target` 这种包名不再被当成 Maven 的 `target/classes` 输出。Feign 的 `*Client.java` 会进入端点列表，并标成 Feign。
- 发布脚本用安装后的 `openidea-plugin` 绝对路径打包，发行说明不再带上 YAML 缩进。

## 0.3.1

- 类上的 HTTP 方法会传给没有写动词的方法。导出、上传和调用使用同一份有效动词，不再把继承来的 POST 写成 GET。

## 0.3.0

- 插件 ID 为 `arottoly.easyapi`。菜单可见性使用 `plugin.arottoly.easyapi.target`。
- 上下文菜单按光标区分映射方法、控制器和数据类。SDK 只有一层子菜单，命令标题代替嵌套分组。
- Export Profile 按模块、包名、路径和方法匹配，相同优先级不会按文件顺序静默选择。旧的 `.easy-api.yaml` 仍然有效。显式写出的默认值不再被设置页覆盖。
- 上传策略映射到 Apifox 和 YApi 真实的导入参数。没有逐条计数时不编造新增、更新或跳过。远程链接只保存平台返回的 URL。
- Javadoc 与 `@api.*` 标签进入文档。`@throws` 不映射为 HTTP 状态。
- JSON 示例统一为 default、example、random、minimal。Fields to 支持 TypeScript、YAML、Markdown 表和通用 XML。
- 可复制路径、完整地址、签名、包装器内的响应数据和 Markdown，并可生成 `.http` 文件。
- Inspect API 给诊断分级。ERROR 阻止上传。
- 声明式 EasyYapi 属性可预览迁移。Groovy 和过滤器不执行。
- Postman Collection v2.1、`@FeignClient` 出站标记，以及 JAX-RS 的路径和参数注解。

## 0.2.1

- 泛型继承、控制器和接口映射、Record 校验、请求与响应的 Jackson 读写差异。
- multipart、下载、SSE 和 `byte[]`。读不到的类型保持 unresolved。
- YApi `errcode` 和 Apifox 错误体使上传失败。

## 0.2.0

- 解析 Spring MVC 类型，并复制、预览、导出或上传接口。
