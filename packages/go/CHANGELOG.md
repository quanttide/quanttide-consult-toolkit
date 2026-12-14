# Changelog

## [0.1.1] - 2026-12-14

- `Criteria` 改为只提取二级标题 `## 反馈` 章节内的任务列表条目，遇到同级或更高级标题结束；正文四段口径同步为困境、原因、处方、反馈。

## [0.1.0] - 2026-12-14

正式版（同 0.1.0-rc.1，无功能变更）。

## [0.1.0-rc.1] - 2026-12-14

- 新增 Application 层：`SolutionRepository` Port、`RepositoryError` / `ApplicationError`、`ConvertRepositoryError`、`Target` / `ParseTarget` 与 `Resolve` / `Create` / `Update` / `Delete` 操作，含契约测试。
- `Validate` 失败返回 `*ValidationError`；新增 `ValidateForCreate`，允许新建时 `id` 为空，其余字段沿用同一套校验。

## [0.1.0-beta.1] - 2026-12-13

- `Solution` 模型与 `Criteria`：字段、校验与验收标准提取同其余语言包。
- `Solution` 增加 `id`（UUID，必填）。

## [0.1.0-alpha.1] - 2026-12-13

- 初始化 Go 包骨架：`quanttide_consult` 包（领域名与版本常量）与测试。
