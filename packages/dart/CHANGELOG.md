# Changelog

## [Unreleased]

## [0.1.0] - 2026-12-14

正式版（同 0.1.0-alpha.2，无功能变更）。

## [0.1.0-alpha.2] - 2026-12-14

- 新增应用层列表操作 `list`；`resolve` 与 `list` 改为面向只读 `SolutionQueryRepository` Port，`SolutionRepository` 继承查询 Port 再补写动词，只读客户端不必实现写操作。
- `Solution` 新增 `isChild` getter；许可统一为 CC BY 4.0。

## [0.1.0-alpha.1] - 2026-12-14

- 新增 Application 层：`SolutionRepository` Port、`RepositoryError` / `ApplicationError`、`Target` / `parseTarget`、`resolve` / `create` / `update` / `delete` 与 `toApplicationError`。
- Domain 对齐契约：新增 `ValidationError`、`validateForCreate`、`Solution.fromJson` 严格类型解析与 `toJson`；验收标准改从正文 `## 反馈` 章节的任务列表提取。
- 初始化 Dart 包骨架：`quanttide_consult` 库入口（领域名与版本常量）与测试。
- 新增 `Solution` 模型与 `criteriaOf`：字段与校验同其余语言包。
- `Solution` 增加 `id`（UUID，必填）。
