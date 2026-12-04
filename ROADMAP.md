# EasyApi 后续路线

0.3.0 已经加上配置组、上传策略、Javadoc 标签、四种示例、Fields to、快捷复制、Inspect、Postman、Feign 和 JAX-RS。下面这些仍然没做。保持单 crate，不加重后台、工作台或 Agent。

## 高

- 按 import 解析全限定名。现在只用简单名，`org.springframework.data.domain.Page` 会和项目里的 `Page` 撞名。
- 用一份真实的多模块 Spring Boot 工程做回归。当前样例是 `tests/fixtures/parse`，没有在这里跑过外部大型仓库。
- 在真实的 OpenIDEA 窗口里点过右键菜单。这里只跑了 `openidea-plugin check`。

## 中

- 配置组匹配注解和控制器全限定名。现在匹配模块、包、路径和方法。
- 上传前向平台查询「新增 / 更新 / 跳过」。当前只展示本地计划和平台实际返回的计数。
- 只重试失败的那一次导入。现在对 429、502、503、504 会再请求一次，`create-only` 不自动重试；没有按接口拆开的失败清单，因为导入 API 通常只返回整批结果。
- TypeScript 的 `type-mappings` 只作用于仍以名字出现的类型。JSON 里的整数保持 `number`，并提示超过 2^53 会丢失精度，不会默认改成 `string`。
- EasyYapi 的 v3 过滤器语法（`$class:`、`@`、`#regex:`）和接口名称、字段描述这类需要类范围的规则。现在只转换不带脚本的字段忽略和 `javaType:schema` 类型映射。
- Spring `${…}` 属性占位符（需配置/Environment 源）。
- `@RequestMapping` / shortcut 的 `version`（Spring 6.1+ API 版本条件）。

## 低

- 指向非 `@RequestMapping` 目标的 `@AliasFor` 链，以及组合注解上 `consumes` / `produces` / `params` / `headers` 的完整属性透传。
- 矩阵变量（OpenAPI `style: matrix`）。
- `@CrossOrigin` → OpenAPI CORS 扩展。
- `@ControllerAdvice` / `@ExceptionHandler` 错误响应。
- WebFlux `RouterFunction` 函数式路由。
- Lombok 生成的访问器。在源码里看不到时，继续用字段。
- Properties 格式的字段转换。没有单独的使用需求，所以没做。
