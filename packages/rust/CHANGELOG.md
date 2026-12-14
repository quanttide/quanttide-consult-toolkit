# Changelog

## [0.1.0-alpha.1]

- 新增 `application` 层：`SolutionRepository` Port、`RepositoryError` / `ApplicationError`、`Target` 定位与 `resolve`，内存仓储契约测试打底。
- `Solution` 归入 `domain` 模块（根路径用法不变），`validate` 的错误改为 `ValidationError`。
- 新增 `Solution` 模型与 `criteria`：字段与校验同其余语言包。
- `Solution` 增加 `id`（UUID，必填）。
- 初始化 Rust 库骨架：领域常量与版本导出。
