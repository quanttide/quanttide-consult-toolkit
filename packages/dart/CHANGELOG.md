# Changelog

## [Unreleased]

## [0.1.0-alpha.1] - 2026-12-14

- 新增 Application 层：`SolutionRepository` Port、`RepositoryError` / `ApplicationError`、`Target` / `parseTarget`、`resolve` / `create` / `update` / `delete` 与 `toApplicationError`。
- Domain 对齐契约：新增 `ValidationError`、`validateForCreate`、`Solution.fromJson` 严格类型解析与 `toJson`；验收标准改从正文 `## 反馈` 章节的任务列表提取。
- 初始化 Dart 包骨架：`quanttide_consult` 库入口（领域名与版本常量）与测试。
- 新增 `Solution` 模型与 `criteriaOf`：字段与校验同其余语言包。
- `Solution` 增加 `id`（UUID，必填）。
