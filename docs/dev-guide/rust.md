# Rust 语言包开发指南

`packages/rust` 是咨询管理标准库的 Rust 包，crate 名 `quanttide-consult`。领域模型与规格以 `docs/specification` 为准，本包只做表达；本文件是设计结论，不是规格，逐条契约见 [`docs/api-references/rust.md`](../api-references/rust.md)。

`crates.io` 已发布，接入依赖写：

```toml
[dependencies]
quanttide-consult = { version = "0.1.2", features = ["serde", "cli", "http"] }
```

接入后，qtcloud-consult 与 qtconsult 共用同一套方案模型、存取契约、定位行为与错误语义。

定位在本版设计里推进了一步：Rust 包按 Solution Management SDK 走，公共 API 分 Domain、Application、CLI integration 三块；其余四个语言包仍是纯模型包。两个命令行工具怎么通过本包约束成同一套 API 风格，依据见下。

## 分工与依赖

三个部分各管一段：标准库定 Domain、Application、Port 与 HTTP 仓储（`http` feature）；qtcloud-consult 是云命令行（对着自己的数据面）；qtconsult 是咨询 CLI（对着自己的 provider），两者只留各自的默认地址、凭据与自有能力。

```text
qtcloud-consult ──依赖──▶ quanttide-consult
qtconsult       ──依赖──▶      ▲
     （两 CLI 互不依赖，HTTP 仓储由标准库 http feature 提供）
```

两个 CLI 对标准库显式声明直接使用的依赖，不靠传递关系当隐式契约；彼此之间无直接依赖。

## 迁移前的两个命令行工具

两者分属聚合仓 `apps/` 下的两个独立仓库，各有自己的 Cargo 包与 lockfile，都读写 provider 的 `/solutions`，风格已经分岔：

| **项** | **qtconsult** | **qtcloud-consult** |
|:--|:--|:--|
| 动词 | `list` `get` `update` `delete`，缺 `create` | `list` `get` `create` `update` `delete` |
| 目标 | `get <name>`，只认 name | `get <target>`，UUID 形状按 id、否则按 name，撞名报错 |
| 文件入参 | `update <name> -f <file>` | `create <file>`、`update <target> <file>`，位置参数 |
| 错误 | `Result<(), String>`，信息随手写 | `thiserror` 枚举，打印后退出码 1 |
| 输出 | 服务端 JSON 原样打印 | 自己排版：清单计数行、单条 `id:` 块 |
| 配置 | `QTCONSULT_API_BASE_URL` 等环境变量 | `--provider` `--auth` 与 `QTCLOUD_CONSULT_*`，凭据文件取令牌 |
| 报文 | `{"solutions": […]}`、`{"solution": {…}}` | 裸数组、裸对象 |
| 模型 | CLI 不解析；provider 挂 `quanttide-tech-toolkit` 的四字段 `ConsultSolution` | 本地 serde `Solution` 副本，与标准库重复 |

qtconsult 的 CLI 只有 `[[bin]]` 没有 lib，命令树没法被测试引用；qtcloud-consult 有 lib，但 `Solution`、错误与排版都是本地实现。

迁移后两个工具共用标准库的模型、仓储契约、定位、错误语义与 HTTP 仓储；两个 CLI 互不依赖，各自定义自己 provider 的默认地址。接入与迁移步骤见下文。

## 设计方法：从调用侧反推

不再按实现任务拆层。先写两个工具用这个库的完整代码，再从调用代码反推公共 API，下面两段是设计的锚点。

```rust
// apps/qtcloud-consult/src/cli/src/main.rs（五动词齐）
#[derive(Parser)]
#[command(name = "qtcloud-consult", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// solution 子树由 SDK 定义，应用只挂载
    Solution(quanttide_consult::cli::SolutionCommand),
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.command {
        Command::Solution(cmd) => {
            let solutions = ProviderSolutions::from_env(); // 基址与凭据文件，应用自己的事
            quanttide_consult::cli::execute(&cmd, &solutions, &base)
        }
    }
}
```

```rust
// apps/qtconsult/src/cli/src/main.rs（四个转换命令照旧）
#[derive(Subcommand)]
enum Command {
    Requirement { input: PathBuf, output: PathBuf },
    // Research / Decision / Execution 同构，略
    Solution(quanttide_consult::cli::SolutionCommand),
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.command {
        Command::Requirement { input, output } => convert(input, output, "requirement"),
        Command::Solution(cmd) => {
            let solutions = QtConsultSolutions::from_env(); // QTCONSULT_TOKEN 或口令
            quanttide_consult::cli::execute(&cmd, &solutions, &base)
        }
        // 其余转换命令同构，略
    }
}
```

应用侧各写一个仓储实现，把现有的 HTTP 客户端换个错误类型：

```rust
impl SolutionRepository for ProviderSolutions {
    fn list(&self, parent: Option<&str>) -> Result<Vec<Solution>, RepositoryError> { /* GET /solutions?parent= */ }
    fn get(&self, id: &str) -> Result<Option<Solution>, RepositoryError> { /* 404 回 Ok(None) */ }
    fn create(&self, s: &Solution) -> Result<Solution, RepositoryError> { /* POST，同 id 回 409 */ }
    fn update(&self, id: &str, s: &Solution) -> Result<Solution, RepositoryError> { /* PUT，替换语义 */ }
    fn delete(&self, id: &str) -> Result<(), RepositoryError> { /* DELETE */ }
}
```

## 公共 API

依赖方向：CLI integration → Application → Domain；前两层不碰 clap，`serde` 是独立 feature，只落在 Domain。

```text
src/
├── domain/           # solution、validate、criteria
├── application/      # repository、error、target、resolve
├── cli/              # command、execute、input、render、exit_code（feature cli）
└── http.rs           # HttpSolutionRepository（feature http）
```

### Domain

数据模型、校验与领域规则，随包默认可用。已有 `Solution`、`validate`、`criteria`、`DOMAIN`、`VERSION` 与 `serde` feature（报文形状归本包，`parent` 缺省省略）。字段与校验的正本在 `docs/specification/solutions`。

### Application

操作定义与应用和领域之间的交互，纯逻辑不碰 HTTP，全同步——两个调用方都是阻塞式 CLI，一次一进程，不引 async。`SolutionRepository` 按 DDD 仓储模式设计：库定义、应用实现、库调用，模仿一个方案集合，只做存取、不掺业务规则。

方法契约：

| **方法** | **输入** | **输出** | **契约** |
|:--|:--|:--|:--|
| `list` | 查询条件（现只有 parent） | 方案列表 | 只读 |
| `get` | id | 方案；不存在回 `Ok(None)` | 只读 |
| `create` | 方案，id 可空、缺省服务端生成 | 新建的方案 | 同 id 冲突回 `Rejected` |
| `update` | id + 方案 | 替换后的方案 | 替换语义，id 以入参为准 |
| `delete` | id | `()` | 不存在回 `NotFound` |

`update` 的契约是替换语义：不执行字段合并，不执行局部更新，不隐式保留请求中缺失的字段，替换后的对象必须满足完整领域规范。

错误分两层，转换单向，CLI 只感知 Application 层：

- `RepositoryError`：`NotFound { id }`、`Rejected { status: Option<u16>, message }`、`Unavailable { message }`。
- `ApplicationError`：`NotFound { target }`、`Ambiguous { name, count }`、`Repository(RepositoryError)`、`Validation(ValidationError)`。
- 转换规则：`From<RepositoryError>` 全量转换——`NotFound { id }` 直转成 `NotFound { target }`，其余包进 `Repository`；定位对 `get` 的 `Ok(None)` 显式构造 `NotFound`。
- 语义不重叠：`Validation` 是进仓储前领域校验失败，`Repository(Rejected)` 是仓储端拒绝已过校验的操作；本地校验省一次往返，不是替代仓储端裁判。`status` 是可选的底层诊断信息，SDK 不解读状态码、不依赖 HTTP。

`Target` 与 `resolve`：定位是应用层能力，不是领域属性。`Target` 是纯数据，分 `Id` 与 `Name`，id 沿用字符串形状校验、不为此引 uuid 依赖；解析行为在 `resolve`，签名 `resolve(&dyn SolutionRepository, &Target)`，依赖仓储取数、不自己访问存储：UUID 形状按 id 查；非 UUID 按 name 列清单过滤，零条 `NotFound`、一条成功、多条 `Ambiguous`。写入路径先过 Domain 校验再碰仓储，校验不过回 `Validation`，不发注定失败的请求。

### CLI integration

feature 为 `cli` 时可用，才引入 clap：

- `SolutionCommand`：clap `Subcommand`，五动词，命令形状的唯一事实源。
- `execute(&SolutionCommand, &dyn SolutionRepository, source: &str)`：入口只做编排，内部分四段——Input 读文件、Application 调仓储与 `resolve`、Renderer 出文本、ExitCode 收尾；`source` 是清单计数行里的数据面标识；文件读取是输入适配，不进 Application。
- Update 的 id 规则：文件 id 与目标 id 一致才更新，不一致回 `Validation` 不静默覆盖，缺 id 由 SDK 补目标 id。
- 渲染是纯函数：`render_list`、`render_solution`、`render_receipt` 吃结构化数据、返回 `String`，不直接打印，方便快照测试。
- 退出码映射住 `cli`：Application 表达错误语义，CLI 把它映射成进程退出码；运行失败一律 1，用法错误由 clap 自管。

## 现在能接什么

- Domain、Application 与 CLI integration 已发布：`Solution`（`serde` feature 含报文互转）、`validate`、`criteria`、`SolutionRepository`、`RepositoryError`、`ApplicationError`、`Target`、`resolve`，以及 `cli` feature 下的 `SolutionCommand`、`execute`、`render_list` / `render_solution` / `render_receipt`。
- 两个应用不再各自写报文 DTO、命令子树、定位、渲染与退出码：应用只造仓储、取凭据、挂全局参数，调 `execute`。
- `serde`、`cli` 与 `http` 三个 feature 已发布：`http`（`rust/v0.1.2` 起）把 `HttpSolutionRepository` 下沉进标准库，两个 CLI 不再互依；应用只定义自己的默认 provider 地址、取凭据并装配仓储。

## 通用接入步骤

两个应用都只需挂标准库的 `cli` 与 `http` feature，各自定义自己 provider 的默认地址与凭据，不再共享仓储库。

### 换模型

删本地 `Solution` 副本，改用 crate 的；报文互转直接用 `serde` feature，不再写私有 DTO。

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

迁移工具在 qtconsult 仓 `scripts/migrate_solutions.py`：读旧端点（或 `--old-dir` 本地导出目录，跳过 `claims/`）→ 逐条 `POST` 新数据面 → 写 `legacy_name → id` 映射文件 → 回读逐字段对账；支持 `--dry-run`，重跑对已存在且字段一致的同名方案幂等复用；同名但字段不一致默认中止，确认后用 `--overwrite-existing` 按旧数据整体覆盖并保留原 id。

## 验收

分两层，别把应用适配器的问题算到标准库头上：

- 第一层 Application Contract Tests，由 `quanttide-consult` 维护：`Target` 定位、五动词语义、仓储错误转换、`ApplicationError` 语义，正本在 `packages/rust/tests/application.rs`。
- 第二层 Adapter Contract Tests，各应用自己跑：HTTP 状态码映射、数据读写一致性、仓储行为符合标准、错误不丢必要信息。qtcloud-consult 在 `tests/`（跨组件验收，聚合检出另跑与 qtconsult 的同数据输出对拍），qtconsult 在 `src/cli/tests/adapter.rs`（本地桩服务跑真实二进制）。

两层都过，再加各自仓里的测试与本地栈。

## 取舍

- 命令树归应用，形状归 SDK：应用 `#[command(flatten)]` 挂 `SolutionCommand`，保留 clap derive；想改形状只能改本包。
- 不做动词子集机制：五动词是终态，qtconsult 复用 qtcloud-consult 数据面后两个工具全齐，旧 provider 不用补 `POST`。
- 仓储只做存取：`SolutionRepository` 不掺业务规则，校验住 Domain、定位住 Application、退出码住 CLI。
- 环境变量键名是约定不是 API：共享数据面地址用 `QTCLOUD_CONSULT_PROVIDER_URL` / `QTCLOUD_CONSULT_AUTH_URL`，应用自有凭据（如 qtconsult 的 `QTCONSULT_TOKEN`）由应用自定，写进文档。

## 约束怎么生效

编译期一层：`Solution`、`SolutionRepository`、`SolutionCommand` 都是共享类型，Port 契约钉住方法签名与语义——替换语义、错误转换、定位规则都写进契约，想改就得改本包。

行为一层：命令树只有 `SolutionCommand` 一处事实源，两个工具的子树天然同构；本包用内存假仓储测 `resolve`、分发、渲染与退出码，应用只测自己的仓储实现与自有命令。

## 验收标准

两个独立 CLI 应用，只需要实现 `SolutionRepository`、定义自己的全局参数与命令树、调用 `execute`，就能获得一致的方案管理能力；定位、错误转换、输出渲染与退出码映射都由本包交付，不要求各应用自己实现一遍。

## 两处口径随迁移消解

### update 会不会新建

背景：qtconsult 旧 provider 的 `PUT /solutions/{name}` 是整体写入、有则替无则建，与 qtcloud-consult 的 `POST` 新建 / `PUT` 只替换不同。仓储契约签替换语义，旧 provider 的 upsert 对不上。

选项：一是旧 provider 补 `POST`、`PUT` 收窄为只更新；二是承认 `update` 是 upsert、删掉 `create`；三是维持同名不同义、不接共享入口。

决定：不修旧 provider。方案管理整体迁到 qtcloud-consult 数据面，qtconsult 复用其 `POST` / `PUT` 与仓储实现，upsert 语义随旧路由退役一起消失。

### 模型字段口径

背景：qtconsult 旧 provider 挂四字段 `ConsultSolution`（无 `id`、无 `parent`），qtcloud-consult 挂六字段 `Solution`（`id` 是服务端生成的 UUID）。领域模型活了两处，违反单一事实源；仓储与定位都以 `id` 为键。

选项：一是 qtconsult 换挂六字段 `Solution`；二是仓储对“没有 id”降级按 name 做唯一键；三是两个工具包并存。

决定：模型随数据面一起迁。存量方案按迁移策略补 UUID（`legacy_name → id` 映射留档），qtconsult 的 `Solution` 与校验只从标准库来。

## 边界

- 四个转换命令（`requirement`、`research`、`decision`、`execution`）是 qtconsult 自有，LLM 提示词与写盘不进本包。
- 凭据怎么拿是应用配置（qtconsult 走 token 或口令，qtcloud-consult 走凭据文件），各自实现 `from_env`；本包只管“写前先取令牌，取不到就说清楚”的报错形状。
- HTTP 客户端不进本包：仓储由应用用自己的 HTTP 栈实现，SDK 只定义契约并用假仓储测行为。
- 五语言契约只钉领域名，SDK 的 Application 与 CLI 两层是 Rust 侧独有的增量，不进契约。
- 定位语要跟着改：README 与 AGENTS 写明 Rust 包按 SDK 走，其余四语言仍是纯模型包。

## 落地顺序

库侧三层已随 `rust/v0.1.0` 发布：Domain（含 `serde`）、Application、CLI integration（`cli` feature：`SolutionCommand` / `execute` / 渲染 / 退出码）。

应用侧按以下顺序走：

1. qtcloud-consult 暴露 Library API。
1. qtconsult 导出并迁移方案数据。
1. qtcloud-consult 数据面接管方案读写。
1. qtconsult CLI 换用共享仓储。
1. 删除旧 `/solutions` 四支路由——必须排在上一步验证之后。
1. 契约测试与本地栈验收。

两个应用的报文 DTO、命令子树与渲染已随 `cli` / `serde` feature 收薄。
