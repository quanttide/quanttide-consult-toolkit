# Changelog

## [Unreleased]

## [0.1.0] - 2026-12-14

正式版（同 0.1.0-beta.1，无功能变更）。

## [0.1.0-beta.1] - 2026-12-14

- 补齐 Application 层：`SolutionRepository` Port、封口 `RepositoryError` / `ApplicationError` 错误类与 `toApplicationError`、`Target` / `parseTarget`，以及 `resolve` / `create` / `update` / `deleteSolution` 操作。
- 补齐 Domain 校验：`SolutionInput`、`validate` / `validateForCreate`、`ValidationError`；`isSolution` 与 `validate` 同一套规则。
- `criteriaOf` 改为只提取 `## 反馈` 章节内的任务列表条目；正文四段口径同步为困境、原因、处方、反馈。

## [0.1.0-alpha.4] - 2026-12-13

- `Solution` 增加 `id`（UUID，必填）；校验同时检查 `id` 格式与子方案命名前缀。

## [0.1.0-alpha.3] - 2026-12-13

- `Solution` 增加 `isSolution` 校验与 `criteriaOf` 验收标准提取；子方案名必须带 `{parent}-` 前缀。

## [0.1.0-alpha.2] - 2026-12-13

- `Solution` 增加可选 `parent`：一个文件夹是一份方案，文件夹里的条目是子方案；`name` 收窄为本方案唯一标识。

## [0.1.0-alpha.1] - 2026-12-13

- 初始化 TypeScript 包骨架：`quanttide-consult` 入口（领域名与版本常量）与测试。
- 新增 `Solution` 模型：`name` / `title` / `description` / `content`（正文 Markdown）。
