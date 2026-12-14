# quanttide-consult-toolkit

量潮咨询管理标准库 — 咨询管理领域的共享库与标准库（独立仓库，挂载于 quanttide-consult/packages）。

## 概述

承载咨询管理领域的纯逻辑与共享能力，按语言拆分为独立包：

| 包 | 语言 | 包名 | 说明 |
|---|---|---|---|
| [`packages/python`](packages/python) | Python | `quanttide-consult` | 咨询管理 Python 包 |
| [`packages/rust`](packages/rust) | Rust | `quanttide-consult` | 咨询管理 Rust 库 |
| [`packages/typescript`](packages/typescript) | TypeScript | `quanttide-consult` | 咨询管理 TypeScript 包 |
| [`packages/dart`](packages/dart) | Dart | `quanttide_consult` | 咨询管理 Dart 包 |
| [`packages/go`](packages/go) | Go | `quanttide_consult` | 咨询管理 Go 包 |

新增语言包时在 `packages/{语言}/` 下独立发布，互不依赖。

**实现状态**：五个包都已实现 `Solution` 模型（字段、校验与验收标准提取）；Rust、Go 与 TypeScript 已补 Application 层（仓储 Port、定位、应用操作与错误转换），其余语言待补。

## 模型

`Solution`：一份方案。一个文件夹是一份方案，文件夹里的条目是它的子方案。

| 字段 | 说明 |
|:--|:--|
| `id` | 全局唯一标识，UUID |
| `name` | 方案唯一标识；顶层用目录名，子方案用 `{parent}-{child}` |
| `parent` | 父方案；顶层方案为空 |
| `title` | 方案标题 |
| `description` | 一句话摘要 |
| `content` | Markdown 正文，按困境、原因、处方、反馈四段组织 |

各语言包提供同一套校验：`id` 为 UUID，`name`、`title`、`content` 必填，子方案名带 `{parent}-` 前缀；验收标准从正文 `## 反馈` 章节的任务列表提取。

## 项目结构

```
quanttide-consult-toolkit/
├── .github/workflows/    # 各语言发布工作流（release-{语言}.yml）
├── packages/
│   ├── python/           # Python 包（quanttide-consult）
│   ├── rust/             # Rust 库（quanttide-consult）
│   ├── typescript/       # TypeScript 包（quanttide-consult）
│   ├── dart/             # Dart 包（quanttide_consult）
│   └── go/               # Go 包（quanttide_consult）
├── scripts/contract.sh   # 五语言契约一致性（清单／常量 ↔ 向量）
├── tests/contract/       # 契约向量：各语言共用一份正本
├── AGENTS.md
├── CHANGELOG.md
└── README.md
```

## 契约

[`tests/contract/package.json`](tests/contract/package.json) 是五语言共用的唯一正本，钉住领域名；各语言的契约测试读同一份向量，`scripts/contract.sh` 再把五个清单与常量同向量对一遍。版本各语言独立计版，不进契约。

```bash
sh scripts/contract.sh            # 只查五语言与向量是否一致
sh scripts/contract.sh rust       # 再跑该语言的契约测试（python|rust|typescript|dart|go）
```

版本各语言独立计版：`pyproject.toml`、`Cargo.toml`、`package.json`、`pubspec.yaml` 与 Go 的 `pkg/package.go` 各自是本语言版本的事实源，`contract.sh` 不对表版本。

## 发布自动化

一个语言包一个发布工作流，推 `{语言}/vX.Y.Z` 标签触发：先校验标签、清单版本与 CHANGELOG 三者一致，再跑语言检查、契约测试与打包预检，然后发布到对应仓库，最后在仓库里补一条 GitHub Release（自动生成变更说明，`-alpha.` / `-beta.` / `-rc.` 标预发布）。

| 工作流 | 标签 | 发布目标 |
|---|---|---|
| [`release-python.yml`](.github/workflows/release-python.yml) | `python/vX.Y.Z` | PyPI |
| [`release-rust.yml`](.github/workflows/release-rust.yml) | `rust/vX.Y.Z` | crates.io |
| [`release-typescript.yml`](.github/workflows/release-typescript.yml) | `typescript/vX.Y.Z` | npm |
| [`release-dart.yml`](.github/workflows/release-dart.yml) | `dart/vX.Y.Z` | pub.dev |
| [`release-go.yml`](.github/workflows/release-go.yml) | `go/vX.Y.Z` | 生成模块别名标签 `packages/go/vX.Y.Z` |

发版前把包内 CHANGELOG 的 `[Unreleased]` 落成 `## [X.Y.Z]`，并同步清单版本。也可在 Actions 页面手动派发，指定标签重跑。

工作流只管“发布前验证 + 发布”，不在 push/PR 上单独跑 CI；需要 PR 门禁时，给对应工作流加 `pull_request` 路径触发即可。
