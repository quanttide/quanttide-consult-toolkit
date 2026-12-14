# Rust 语言包开发指南

`packages/rust` 是咨询管理标准库的 Rust 包，crate 名 `quanttide-consult`。领域模型与规格以 `docs/specification` 为准，本包只做表达。本文件同样不是规格，它记一个设计结论——`qtconsult` 与 `qtcloud-consult` 两个命令行工具怎么通过本包的入口约束成同一套 API 风格。

## 两个命令行工具的现状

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
| 模型 | CLI 不解析，模型在 provider 侧 Go 包 | 本地 serde `Solution` 副本，与标准库重复 |

qtconsult 的 CLI 只有 `[[bin]]` 没有 lib，命令树没法被测试引用；qtcloud-consult 有 lib，但 `Solution`、错误与排版都是本地实现。

## 入口设计

风格指五件事：动词怎么拼、参数什么形状、输出长什么样、错误怎么报、退出码几号。它们是两个工具的共同资产，放本包；应用只留两样——连哪个 provider、怎么拿令牌，以及自有命令。入口分三层。

### 模型层

已有 `Solution`、`validate`、`criteria`。缺的是 `serde` feature（`parent` 用 `skip_serializing_if`），让报文形状归本包所有，qtcloud-consult 随之删掉本地副本。字段与校验的正本在 `docs/specification/solutions`，此处不复述。

### 风格层 api

不依赖 clap，纯类型与函数，两个工具都能直接调：

- `Target`：id-or-name 解析与 `NotFound`、`Ambiguous` 错误；这段逻辑现在住在 qtcloud-consult 的 `client.rs`，qtconsult 只认 name。
- `Error`：一套错误分类、中文消息与 `exit_code()`，两边的 stderr 与退出码从此一个口径。
- 输出渲染：`render_list`、`render_get`、`render_written`，清单计数行与 `id:` 块只写一份。
- 环境变量键名：前缀由应用给（`QTCONSULT_`、`QTCLOUD_CONSULT_`），后缀（`PROVIDER_URL`、`AUTH_URL`、`TOKEN`）由本包定。

### 命令层 cli

feature 为 `cli` 时才拉 clap，只要模型的消费方不背这个依赖。

- `GlobalArgs`：`--provider`、`--auth` 两个全局参数及对应环境变量。
- 每个动词一个共享参数结构：`ListArgs { parent }`、`GetArgs { target }`、`UpdateArgs { target, file }`，应用用 `#[command(flatten)]` 挂进自己的命令树。
- `Solutions` trait 与 `run()`：分发、输出渲染、错误到退出码的映射都在本包。
- `spec()`：本包认可的命令树正本，一致性测试拿它对账。

应用的 `main.rs` 随之只剩建客户端与三行收尾：

```rust
fn main() {
    let args = Cli::parse();
    let result = authed(&args).and_then(|client| cli::run(args.command, &client));
    if let Err(error) = result {
        eprintln!("{error}");
        std::process::exit(error.exit_code());
    }
}
```

三个仓库各自独立、各有 lockfile，本包发 crates.io（`release-rust.yml`，标签 `rust/vX.Y.Z`）后，CLI 写 `quanttide-consult = { version = "…", features = ["cli"] }`；聚合检出里 path 依赖也通，不能当唯一接法。

## 约束怎么生效

编译期一层：动词、参数顺序、flag 名、输出与错误都来自共享类型，想改就得 fork 本包。

测试期一层：拿应用自己的 clap 命令树跟 `spec()` 对账。应用自己拼的部分——qtconsult 的四个转换命令、qtcloud-consult 的全局参数——编译期够不着，靠这层兜住，加 flag、改名、换参数顺序都会红。

## 两处口径要先定

### 动词子集

背景：qtconsult provider 现有 `GET /solutions`、`GET /solutions/{name}`、`PUT /solutions/{name}`、`DELETE /solutions/{name}` 四支，缺 `POST`；qtcloud-consult 五支齐，动词集只差 `create` 一支。

选项：一是本包只发全量五动词的参数结构，应用缺哪支就让哪支回“本端不提供”；二是本包定每个动词长什么样，应用按 provider 能力决定挂哪些，一致性测试对挂出来的逐个校验。

影响：选项一的 `--help` 会列出跑不通的命令；选项二少一层强约束，但形状仍被钉死。

建议选项二：本包握形状，应用握子集，对账规则是出现的动词必须长得对，不是动词必须齐全。

### update 会不会新建

背景：qtconsult 已把 `put` 改名 `update`、补上 `delete`，动词面只差 `create`；但 provider 的 `PUT /solutions/{name}` 仍是整体写入，有则替、无则建（`store.SaveSolution` 建或覆盖，恒回 200），e2e 06 的第 3 项就是“真 token PUT 新方案 → 200”。qtcloud-consult 的 `update` 只替换已存在的，新建走 `POST`（同 id 回 409）。同一个 `update`，一边会建、一边不会建。

选项：一是 qtconsult provider 补 `POST /solutions`，`create` 上线，`PUT` 收窄为只更新（不存在回 404）；二是承认 `update` 就是 upsert，qtcloud-consult 删掉 `create`；三是维持同名不同义，一致性测试只对形状不对语义。

影响：选项一动了现役接口，“借 PUT 新建方案”要改走 `POST`，e2e 06 与 CLI 各改一处，改动面最大但语义最干净；选项二丢掉 409 冲突保护，同名静默覆盖；选项三风格看着齐了，语义没齐，正是要防的那类坑。

建议选项一：qtconsult 还在 alpha，`POST` 是新增不是改行为，`PUT` 收窄只动“借 PUT 新建”这一条路。形状照落地顺序先接共享入口，语义等 provider 补 `POST` 再对齐，别把同名不同义当成已对齐。

## 边界

- 四个转换命令（`requirement`、`research`、`decision`、`execution`）是 qtconsult 自有，LLM 提示词与写盘不进本包。
- 凭据怎么拿是应用配置（qtconsult 走 token 或用户名口令，qtcloud-consult 走凭据文件）；本包只管“写前先取令牌，取不到就说清楚”的报错形状。
- HTTP 客户端本期不进：两端点集与凭据来源都不同，等 provider 口径对齐再谈。
- 五语言契约向量本期不动，它钉的是领域名与版本，CLI 风格眼下只有两个 Rust 消费者。

## 落地顺序

1. `packages/rust`：`Solution` 加 serde feature，新增 `api` 与 `cli`（含 `spec()`）。
2. qtcloud-consult CLI：删本地 `Solution`、错误与排版，改调共享入口，加一致性测试。
3. qtconsult CLI：补 lib target，`list`、`get`、`update`、`delete` 四支改调共享入口，`update` 的语义差按上节收口。
4. qtconsult provider 补 `POST`、`PUT` 收窄为只更新，CLI 补 `create`，五动词与语义一起对齐。
5. 本包发 `rust/vX.Y.Z`，两个 CLI 改依赖版本号；破坏性变更（qtconsult 的 `-f` 改位置参数之类）标 `!` 并写迁移方式。
