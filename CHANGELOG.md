# Changelog

## [Unreleased]

- Rust 包发布 `0.1.3`（crates.io，标签 `rust/v0.1.3`）：新增咨询单 Domain（`Consultation` / `ConsultationStatus` / `ConsultationFeedback` / `FeedbackResult` 与状态流转纯函数）、`ConsultationRepository` Port 与 `ConsultationFilter`、`HttpConsultationRepository`（ETag / If-Match），`cli` feature 新增 `ConsultationCommand` 与 `execute_consultation`，供 `qtcloud-consult` CLI 查看团队成员的咨询并回答。
- Rust 包发布 `0.1.2`（crates.io，标签 `rust/v0.1.2`）：新增 `http` feature，`HttpSolutionRepository` 从 qtcloud-consult 的 CLI 库下沉进标准库，两个 CLI 改由该 feature 取 HTTP 仓储，qtconsult 不再直接依赖 qtcloud-consult-cli。

## [v0.1.0] - 2026-12-14

主仓首个正式版：五个语言包与文档站形成同一套 Solution Management SDK；Rust、Go、TypeScript、Dart 已有稳定发布，Python 停在 Domain 层。

- 文档站发 `docs/v0.1.1`（标签 `docs/v0.1.1`）：Dart API 参考版本示例同步 `0.1.0`。
- 新增 `STATUS.md`：记录各语言包、docs 与 contract 脚本的版本与现状。
- Dart 包发布 `0.1.0`（标签 `dart/v0.1.0`）：首个稳定版，从 `0.1.0-alpha.2` 晋级，功能不变；Dart 成为第四个发布稳定版的语言包。
- 契约向量并入 `scripts/contract.sh`，删除 `tests/contract/package.json`；领域名唯一正本收进脚本的 `contract_domain`，五语言契约测试改读脚本。
- 新增文档站配置 `docs/myst.yml`、`docs/README.md` 与 `.github/workflows/deploy-docs.yml`（main 推送发布到 GitHub Pages），`toc` 按介绍、用户指南、开发指南、API 参考排序。
- 新增用户接入指南 `docs/user-guide/index.md`：从 Rust 扩展到五语言，按接入者视角写三层复用、应用角色与依赖边界、安装、五步接入、错误模型、数据迁移与验收，并以 `qtcloud-consult` 与 `qtconsult` 为上游案例；收敛创建输入空值语义、按操作语义映射 HTTP 404、区分 Application `update` 契约与 Rust CLI 文件输入策略，补迁移重复执行安全约束。
- 新增五合一 API 参考 `docs/api-references/index.md`：统一五语言操作契约、Domain 模型与校验、Application 仓储与错误语义、跨语言命名对照，并保留 Rust CLI 集成与退出码。
- 接入指南合并进 `docs/dev-guide/rust.md`，删除 `docs/user-guide/rust.md`。
- TypeScript 包发布 `0.1.0-beta.1`（标签 `typescript/v0.1.0-beta.1`）：按 API 参考补齐 Domain 与 Application 层——`SolutionInput`、`validate` / `validateForCreate` / `ValidationError`、`criteriaOf` 按 `## 反馈` 章节提取；`SolutionRepository` Port、封口错误类与 `toApplicationError`、`Target` / `parseTarget`、`resolve` / `create` / `update` / `deleteSolution`，补契约测试。
- Go 包发布 `0.1.1`（标签 `go/v0.1.1`，模块别名标签 `packages/go/v0.1.1`）：`Criteria` 改为只提取 `## 反馈` 章节内的任务列表条目；正文四段口径同步为困境、原因、处方、反馈。
- Rust 包发布 `0.1.1`（标签 `rust/v0.1.1`）：`criteria` 改为只提取 `## 反馈` 章节内的任务列表条目；正文四段口径同步为困境、原因、处方、反馈。
- 新增 TypeScript 包 API 参考 `docs/api-references/typescript.md`：Domain（`Solution` / `validate` / `validateForCreate` / `criteriaOf`）与 Application（`SolutionRepository`、错误类型、`Target`、`resolve` / `create` / `update` / `deleteSolution`）的 TypeScript 表达。
- Go 包发布 `0.1.0`（标签 `go/v0.1.0`，模块别名标签 `packages/go/v0.1.0`）：首个稳定版，从 `0.1.0-rc.1` 晋级，功能不变。
- Rust 包发布 `0.1.0`（crates.io，标签 `rust/v0.1.0`）：首个稳定版，从 `0.1.0-beta.1` 晋级，功能不变。
- Go 包发布 `0.1.0-rc.1`（模块别名标签 `packages/go/v0.1.0-rc.1`，标签 `go/v0.1.0-rc.1`）：新增 Application 层（`SolutionRepository`、`RepositoryError` / `ApplicationError`、`Target` / `ParseTarget`、`Resolve` / `Create` / `Update` / `Delete` 与转换函数）与 `ValidateForCreate`，补契约测试与 API 参考。
- Rust 包发布 `0.1.0-beta.1`（标签 `rust/v0.1.0-beta.1`）：新增 `Solution::validate_for_create`（新建允许空 id，其余同 `validate`），CLI 新建校验去掉占位 UUID；同步 API 参考、接入与开发指南。
- Rust 包发布 `0.1.0-alpha.2`（标签 `rust/v0.1.0-alpha.2`）：补齐 `serde` 与 `cli` 两个 feature——`Solution` 报文序列化、`SolutionCommand` 五动词、`execute` 与三个渲染纯函数，两个 CLI 应用可直接消费共享入口。
- 新增接入指南（后并入 `docs/dev-guide/rust.md`）：qtcloud-consult 与 qtconsult 如何接入标准库、HTTP 仓储如何公开、方案数据迁移与旧 `/solutions` 路由退役的六步顺序；开发指南与 API 参考同步迁移决策（`qtconsult` 方案管理迁到 qtcloud-consult 数据面，两处口径随迁移消解）。
- Rust 包发布 `0.1.0-alpha.1`（crates.io，标签 `rust/v0.1.0-alpha.1`）：首次发布，含 `Solution` 模型与 Application 层 SDK——仓储 Port、应用错误与 `Target` 定位。
- 契约只钉领域名：`contract.sh`、五语言契约测试与向量去掉版本对表，版本各语言独立计版。
- Rust 包按 SDK 分层：新增 `application` 层（`SolutionRepository` Port、`RepositoryError` / `ApplicationError`、`Target` 定位与 `resolve`），`Solution` 移入 `domain` 模块（根路径再导出保留），`validate` 改回 `ValidationError`；契约与内存仓储测试见 `packages/rust/tests/application.rs`，契约表述见 `docs/api-references/rust.md`，设计结论见 `docs/dev-guide/rust.md`。
- Go 包发布 `0.1.0-beta.1`（模块别名标签 `packages/go/v0.1.0-beta.1`）：`Solution` 与验收标准提取首次以 Go 模块形式对外可取。
- 五语言清单与契约向量同步对齐 `0.1.0-beta.1`；本次只发布 Go。
- TypeScript 包发布 `0.1.0-alpha.4`（npm）：`Solution` 增加 `id`（UUID）。五语言模型与校验同步。
- 五语言清单与契约向量同步对齐 `0.1.0-alpha.4`；本次只发布 TypeScript。
- TypeScript 包发布 `0.1.0-alpha.3`（npm）：`Solution` 增加校验与验收标准提取；五语言模型实现已齐。
- 五语言清单与契约向量同步对齐 `0.1.0-alpha.3`；本次只发布 TypeScript。
- 五语言补齐 `Solution` 模型：字段、校验与验收标准提取（TypeScript 之前已有，Python / Rust / Dart / Go 新增）。
- 子方案命名约定：`name` 用 `{parent}-{child}`，如 `software-engineering-collect`；类型不变，不另发版。

- TypeScript 包发布 `0.1.0-alpha.2`（npm）：`Solution` 增加可选 `parent`，`name` 收窄为方案唯一标识。
- 五语言清单与契约向量同步对齐 `0.1.0-alpha.2`；本次只发布 TypeScript。
- TypeScript 包发布 `0.1.0-alpha.1`（npm）：新增 `Solution` 模型。
- 五语言清单与契约向量同步对齐 `0.1.0-alpha.1`；本次只发布 TypeScript。

- 重新初始化：前一版只落 Go 与 TypeScript 两侧的方案模型，未按标准库骨架补齐；本版按五语言仓库重建，旧的 `consult.go` / `solutions.json` 向量与两侧测试一并撤掉
- 初始化标准库仓库：Python、Rust、TypeScript、Dart、Go 五个语言包骨架（领域名与版本常量 + 冒烟测试）。
- 加入契约：`tests/contract/package.json` 向量 + 五语言契约测试 + `scripts/contract.sh`（清单与向量一致性）。
- 加入五个发布工作流 `release-{python,rust,typescript,dart,go}.yml`：质量门禁（标签／清单／CHANGELOG 一致 → 语言检查 → 契约 → 打包预检）→ 注册表发布 → 补 GitHub Release。
