# quanttide-consult 接入指南

`quanttide-consult` 已发 crates.io，依赖写：

```toml
[dependencies]
quanttide-consult = "0.1.0-alpha.1"
```

接入后，qtcloud-consult 与 qtconsult 共用同一套方案模型、存取契约、定位行为与错误语义。逐条契约见 [API 参考](../api-references/rust.md)，设计取舍见[开发指南](../dev-guide/rust.md)。

## 分工与依赖

三个项目各管一段：标准库定 Domain、Application 与 Port；qtcloud-consult 实现 HTTP 仓储，同时是 CLI 与库；qtconsult 是咨询 CLI，组合标准库与云服务客户端，只留咨询自有能力。

```text
qtconsult ──依赖──▶ qtcloud-consult ──依赖──▶ quanttide-consult
（咨询 CLI）        （HTTP 仓储 + CLI）        （标准库）
```

qtconsult 对标准库显式声明直接使用的依赖，不靠传递关系当隐式契约。

## 现在能接什么

- Domain 与 Application 已发布：`Solution`、`validate`、`criteria`、`SolutionRepository`、`RepositoryError`、`ApplicationError`、`Target`、`resolve`，根路径直接 `use quanttide_consult::{Solution, Target, resolve}`。
- CLI integration 未发布：solution 子树、排版与退出码暂由应用按 API 参考的契约形状写，发布后换 `SolutionCommand` 加 `execute`。
- `serde` 未发布：报文与 `Solution` 的互转暂由应用侧的报文 DTO 承担，落地后整段删。

## 通用接入步骤

qtcloud-consult 是仓储实现方，走完全部五步；qtconsult 复用它的仓储实现，跳过“包仓储”，其余照走。

### 换模型

删本地 `Solution` 副本，改用 crate 的。报文互转暂留一个私有 DTO，加 `From` 映射，`serde` 落地后删：

```rust
#[derive(Deserialize)]
struct WireSolution {
    id: String,
    name: String,
    parent: Option<String>,
    title: String,
    description: String,
    content: String,
}

impl From<WireSolution> for Solution {
    fn from(wire: WireSolution) -> Self {
        let solution = Solution::new(wire.id, wire.name, wire.title, wire.description, wire.content);
        match wire.parent {
            Some(parent) => solution.with_parent(parent),
            None => solution,
        }
    }
}
```

### 包仓储

现有 HTTP 客户端实现 `SolutionRepository`，HTTP 情况按下面的规则映射到 `RepositoryError`：

- `GET` 404 → `Ok(None)`，这不算错误。
- `PUT`、`DELETE` 404 → `NotFound { id }`，id 是被操作的方案 id。
- 其余非 2xx → `Rejected { status: Some(码), message: 服务端正文 }`，409 同 id、400 校验都走这里。
- 连不上或响应读不了 → `Unavailable { message }`，原因写进 message。

### 定位

删本地的 UUID 判断与列清单过滤，改 `Target::parse` 加 `resolve`：查不到回 `NotFound`，撞名回 `Ambiguous` 并带条数，两个工具从此一个行为。

### 写路径

先 `validate` 再发请求，校验不过不发。`update` 按 id 三规则——文件 id 与目标一致才更新，不一致拒绝，缺 id 补目标 id。

### 错误出口

CLI 只处理 `ApplicationError`，输入错误（读文件、JSON 不合法）自理，两路按 API 参考的“错误与退出码”映射：运行失败一律 1，用法错误由 clap 自管。

## qtcloud-consult

五动词与 id 体系齐全，按通用步骤全量接入。`client.rs` 的五个方法换成 Port 实现，`resolve` 与 `looks_like_uuid` 删掉；本地 `Error` 枚举里 `NotFound`、`Ambiguous`、`Response`、`Decode`、`Provider` 归位到 `RepositoryError` 与 `ApplicationError`，`File` 与凭据错误留在 CLI 自理。`--provider`、`--auth`、凭据文件与三段排版暂留应用，`SolutionCommand` 发布后收编 solution 子树，应用侧只剩全局参数与自有命令。

仓储实现提为公开库 API，边界这样划：

```rust
pub struct HttpSolutionRepository {
    // 基址、令牌、HTTP 客户端
}

impl HttpSolutionRepository {
    pub fn new(base: impl Into<String>, token: Option<String>) -> Self;
}

impl SolutionRepository for HttpSolutionRepository {}
```

- 库层留：HTTP 客户端配置、服务端基址、令牌持有、仓储实现。
- CLI 层留：`--provider`、`--auth`、凭据文件、clap 解析、终端排版。

写令牌由 CLI 取好再交给库，取不到在 CLI 报错，不进 Port。这样库能被其他应用独立使用，不背 CLI 的运行环境。lib 名 `qtcloud_consult_cli` 改成 `qtcloud_consult`，别把 CLI 这个实现细节暴露给依赖方。

## qtconsult

先摆事实：qtconsult 的 provider 是独立部署的 Go HTTP 服务——生产走 OSS（桶默认 `qtconsult-provider`，`local` 驱动只用于开发测试），CLI 早就在走 HTTP，但打的是自己的端点，与 qtcloud-consult 互不调用。它除 `/solutions` 外还承载看板卡片、认领与实施反馈，这些 qtcloud-consult 没有，provider 不能整体删。

方案管理这一支定为迁：qtconsult 不再自建方案存取，改依赖 qtcloud-consult 的数据面与仓储库——模型、id 体系、HTTP 契约、update 语义、仓储实现五个维度从两套并成一套，标准库的契约才只有一份。迁移怎么做见下节；看板、认领、反馈留在原 provider。

CLI 收尾照通用步骤、跳过“包仓储”：显式依赖 `quanttide-consult` 与 `qtcloud-consult` 的库，删自己的 HTTP 实现与错误类型；补 lib target（现在只有 `[[bin]]`，测试引用不了）；`update <name> -f <file>` 的 `-f` 改位置参数，破坏性变更标 `!` 并写迁移方式；数据面地址改用 `--provider` / `--auth` 或 `QTCLOUD_CONSULT_PROVIDER_URL` / `QTCLOUD_CONSULT_AUTH_URL`，凭据仍是 `QTCONSULT_TOKEN` 或用户名口令；四个转换命令不动。

## 方案数据迁移与旧 API 退役

迁移对象是旧 provider 的 `/solutions` 四支路由与它桶里的契约对象，看板、认领、反馈不迁。策略六条：

- 导出：从旧端点 `GET /solutions` 拉全量，或直读旧桶 `<prefix>/solution/` 直下对象；`claims/` 子目录是认领记录，绕开。
- 发号：存量对象没有 id，逐条 `POST` 给新数据面，UUID 由数据面生成 v4，客户端不自造。
- 映射：落一份 `legacy_name → 新 id` 的映射文件留档；name 原样保留作唯一别名，`parent` 置空——旧模型没有这个字段，前缀规则只在有 parent 时校验，不冲突。迁移后新写入一律带 UUID。
- 双写：不做。方案数据量小，双写要处理冲突与回放；选短冻结窗口——停写、导出、导入、对账、切读写。
- 退役：旧 `/solutions` 四支在新客户端验收通过后再删，先留着回退。
- 对账：对象数一致，逐条 `name`、`title`、`description`、`content` 对拍，新端点抽样回读渲染。

迁移工具在 qtconsult 仓 `scripts/migrate_solutions.py`：读旧端点（或 `--old-dir` 本地导出目录，跳过 `claims/`）→ 逐条 `POST` 新数据面 → 写 `legacy_name → id` 映射文件 → 回读逐字段对账；支持 `--dry-run`，重跑对已存在且字段一致的同名方案幂等复用。

执行顺序：

1. qtcloud-consult 暴露 Library API。
1. qtconsult 导出并迁移方案数据。
1. qtcloud-consult 数据面接管方案读写。
1. qtconsult CLI 换用共享仓储。
1. 删除旧 `/solutions` 四支路由——必须排在上一步验证之后。
1. 契约测试与本地栈验收。

## 验收

分两层，别把应用适配器的问题算到标准库头上：

- 第一层 Application Contract Tests，由 `quanttide-consult` 维护：`Target` 定位、五动词语义、仓储错误转换、`ApplicationError` 语义，正本在 `packages/rust/tests/application.rs`。
- 第二层 Adapter Contract Tests，各应用自己跑：HTTP 状态码映射、数据读写一致性、仓储行为符合标准、错误不丢必要信息。qtcloud-consult 在 `tests/`（跨组件验收，聚合检出另跑与 qtconsult 的同数据输出对拍），qtconsult 在 `src/cli/tests/adapter.rs`（本地桩服务跑真实二进制）。

两层都过，再加各自仓里的测试与本地栈。

## 库侧待办

`serde` 与 `cli` 两个 feature 落地后回头收编：报文 DTO 整段删，solution 子树换 `SolutionCommand` 加 `execute`，qtcloud-consult 的仓储库成为两个应用唯一的 HTTP 实现。接入不会重做，只会变薄。
