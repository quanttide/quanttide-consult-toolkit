# Changelog

## [0.1.2] - 2026-12-15

- 新增 `http` feature：`HttpSolutionRepository` 从 qtcloud-consult 的 CLI 库下沉进标准库，实现 `SolutionRepository` 五动词的 HTTP 仓储（基址 + 写令牌；读公开、写带 Bearer；4xx/5xx 映射 `Rejected`，传输与解析失败映射 `Unavailable`，`get` 的 404 映射 `Ok(None)`）。provider 默认地址与基址属于应用，不进标准库。
- 依赖补 `ureq`（`http` feature 可选）。

## [0.1.1] - 2026-12-14

- `criteria` 改为只提取二级标题 `## 反馈` 章节内的任务列表条目，遇到同级或更高级标题结束；正文四段口径同步为困境、原因、处方、反馈。

## [0.1.0] - 2026-12-14

正式版（同 0.1.0-beta.1，无功能变更）。

## [0.1.0-beta.1]

- 新增 `Solution::validate_for_create`：新建时 `id` 可为空，其余字段沿用 `validate` 同一套规则；CLI 的 create 校验改走它，不再补占位 UUID。

## [0.1.0-alpha.2]

- 新增 `serde` feature：`Solution` 支持报文序列化与反序列化，`parent` 缺省省略、空串归为 `None`，缺省字段按空值处理。
- 新增 `cli` feature：`SolutionCommand`（clap 五动词命令树）、`execute`（编排输入、应用、渲染与退出码）、三个纯函数渲染（`render_list` / `render_solution` / `render_receipt`）；`create` 支持空 id 校验，`update` 统一 id 一致性规则。
- 依赖补 `clap`、`serde`、`serde_json`（均按 feature 可选）。

## [0.1.0-alpha.1]

- 新增 `application` 层：`SolutionRepository` Port、`RepositoryError` / `ApplicationError`、`Target` 定位与 `resolve`，内存仓储契约测试打底。
- `Solution` 归入 `domain` 模块（根路径用法不变），`validate` 的错误改为 `ValidationError`。
- 新增 `Solution` 模型与 `criteria`：字段与校验同其余语言包。
- `Solution` 增加 `id`（UUID，必填）。
- 初始化 Rust 库骨架：领域常量与版本导出。
