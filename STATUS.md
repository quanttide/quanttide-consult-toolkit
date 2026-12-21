# STATUS

量潮咨询管理标准库（`quanttide-consult-toolkit`）各 scope 的当前状态快照。快照有时效，以最新提交为准。

> 快照日期：2026-12-14
> 最新主仓 commit：见 `git log -1`

## packages/ — 语言包

五个语言包共用同一套 Solution Management SDK 契约，各按 `<语言>/vX.Y.Z` 独立发布。

| scope | 语言 | 版本 | 发布 | 现状 |
|:--|:--|:--|:--|:--|
| `packages/rust` | Rust | `0.1.3` | crates.io（`rust/v0.1.3`） | Domain（Solution + Consultation）+ Application + `serde` / `cli` / `http` feature，稳定 |
| `packages/go` | Go | `0.1.1` | Go 模块（`go/v0.1.1`，别名 `packages/go/v0.1.1`） | Domain + Application，稳定 |
| `packages/typescript` | TypeScript | `0.1.0` | npm（`typescript/v0.1.0`） | Domain + Application，稳定 |
| `packages/dart` | Dart | `0.1.0` | pub.dev（`dart/v0.1.0`） | Domain + Application + 只读查询 Port，稳定 |
| `packages/python` | Python | `0.1.0-alpha.1` | 未发布 | 只有 Domain 初稿（`Solution` 与 `criteria_of`）；验收提取仍按全文任务列表，Application 层待补 |

## docs/

MyST 文档站：介绍、用户指南、开发指南、API 参考四路，发布到 GitHub Pages（<https://quanttide.github.io/quanttide-consult-toolkit/>）。

- 版本：`0.1.1`（标签 `docs/v0.1.1`）
- 发布：`main` 推送 `docs/**` 触发 `deploy-docs.yml`

## scripts/

- `scripts/contract.sh`：五语言领域名契约正本（`contract_domain`）与各语言契约测试入口；五个包与领域名一致。
