# EasyApi 后续路线

这一版补上了泛型继承、控制器继承、Record 校验、请求/响应差异、文件与 SSE，以及上传的业务错误。下面这些还没做。做的时候保持单 crate，不加重后台、工作台或 Agent。

## 高

- 按 import 解析全限定名。现在只用简单名，`org.springframework.data.domain.Page` 会和项目里的 `Page` 撞名。
- `produces` / `consumes` 引用 `MediaType` 常量时，目前无法求值，只能认出字符串字面量。
- 用一份真实的多模块 Spring Boot 工程做回归。当前样例是 `tests/fixtures/parse`，没有在这里跑过外部大型仓库。

## 中

- 菜单按光标上下文收窄：在映射方法上显示调用和导出，在 DTO 上显示复制 JSON。
- 界面中英文。诊断和菜单文案现在是英文。
- 默认导出目标和对应快捷键。
- 字段导出为 TypeScript、YAML、Markdown。接口 Markdown 已经有了。
- JSON 示例再分四档：默认占位、按字段语义、随机、最小请求（只填 required）。
- 多个 Export Profile，按模块、包名、路径选择目标。
- 上传结果按接口计数，展示失败原因，并允许只重试失败的接口。合并策略继续沿用平台自己的枚举，不默认删除远程接口。
- 从源码跳到已上传的远程接口。这取决于 Apifox 和 YApi 是否在导入响应里返回可打开的地址。

## 低

- 完整的 `@AliasFor`。现在只处理注解声明上的 Spring 映射，以及使用处的 `value` / `path`。
- 矩阵变量。
- Lombok 生成的访问器。在源码里看不到时，继续用字段。
