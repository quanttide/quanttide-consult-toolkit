# 接入标准

`quanttide-consult` 不是一份共享代码仓库，而是 Rust、Go、TypeScript、Python 与 Dart 共同遵守的能力契约：五种语言各自实现，共享领域模型、领域规则、应用操作、仓储 Port、错误语义与行为契约。标准库负责定义能力，应用负责组合能力，数据面负责持有权威数据。

接入获得三层复用：

| **复用层次** | **复用内容** | **解决的问题** |
|:--|:--|:--|
| 模型复用 | `Solution`、校验、`Criteria` | 避免各应用重复定义领域模型 |
| 能力复用 | `SolutionRepository`、Application | 避免各应用重复实现方案管理逻辑 |
| 基础设施复用 | `HttpSolutionRepository` | 避免各应用重复实现 HTTP 数据访问 |

```text
             quanttide-consult
                     |
          +----------+----------+
          |                     |
        Domain             Application
          |                     |
          |              SolutionRepository
          |                     |
          +----------+----------+
                     |
              Provider Adapter
                     |
              HTTP / Database
                     |
                数据面
```

五种语言各自独立实现，未来出现 Python 数据面时，TypeScript CLI、Dart Desktop、Rust CLI 与 Go Service 都可以通过各自语言 SDK 管理同一套方案数据。逐条契约见 [五合一 API 参考](../api-references/index.md)，Rust 侧设计结论见 [开发指南](../dev-guide/rust.md)。

## 选择接入方式

先确定应用在生态中的角色，再决定依赖哪些包：

| **应用角色** | **职责** | **依赖结构** | **上游案例** |
|:--|:--|:--|:--|
| 纯方案内容处理工具 | 读写本地方案内容、校验与提取验收标准 | 只依赖 `quanttide-consult` 的模型层 | 无 |
| 方案管理客户端 | 对统一数据面做五动词管理，不自己实现 HTTP 存取 | `quanttide-consult`（`http` feature 的 `HttpSolutionRepository`） | qtconsult |
| 数据面拥有者 | 持有数据面，把存取实现公开给其他应用复用 | `quanttide-consult` + 自己的 Repository 实现 | qtcloud-consult |

需要命令行五动词时，Rust 用 `cli` feature 获得完整集成；其他语言在 Domain 与 Application 两层之上自建 CLI，不为表面上的语言对称性强行实现五套 CLI 框架。两个上游案例都是 Rust 实现，其他语言接入时走同一套五步，差别只在语法、异步调用与错误表达。

## 安装与依赖

### 安装

| **语言** | **安装** | **包入口** |
|:--|:--|:--|
| Rust | `quanttide-consult = { version = "0.1.2", features = ["serde", "cli"] }` | `quanttide_consult` |
| Go | `go get github.com/quanttide/quanttide-consult-toolkit/packages/go@v0.1.1` | `github.com/quanttide/quanttide-consult-toolkit/packages/go/pkg` |
| TypeScript | `npm install quanttide-consult` | `quanttide-consult` |
| Python | `uv add quanttide-consult` | `quanttide_consult` |
| Dart | `dart pub add quanttide_consult` | `package:quanttide_consult/quanttide_consult.dart` |

版本以各包清单与 CHANGELOG 为准。Rust 只要模型与校验时去掉 `features`；需要 JSON 报文加 `serde`；需要命令行子命令、执行入口与退出码映射加 `cli`；需要 HTTP 仓储（`HttpSolutionRepository`）加 `http`。其他语言默认导出 Domain 与 Application 两层。

### 依赖边界

标准库定义 `SolutionRepository` Port，数据面拥有者实现 Port，方案管理客户端消费 Port。三种应用角色不应该有相同的依赖结构：

- 方案管理客户端用标准库 `http` feature 的 `HttpSolutionRepository`，不自己实现 HTTP 存取；provider 基址与默认地址留在应用。
- 数据面拥有者把基址、令牌持有与仓储实现带进自己的应用（或标准库 `http` feature 的通用实现），凭据读取与命令行参数留在调用层。
- 凭据读取、`--provider`、`--auth`、凭据文件、命令行解析与终端排版留在调用层，不进 Port；令牌由调用层取好再交给库，取不到就在调用层报错。

## 五步接入

### 换用共享模型

删掉应用里的 `Solution` 副本与私有 DTO，直接从语言包用 `Solution`。六个字段与报文形状在所有语言中一致：`id` 为 UUID，`name` 为方案唯一标识，`parent` 可缺省，`title` 非空，`description` 可为空串，`content` 为非空 Markdown 正文。`parent` 缺省时序列化省略该字段，缺失文本字段按空串处理。

| **语言** | **构造与报文** | **校验** | **验收标准提取** |
|:--|:--|:--|:--|
| Rust | `Solution::new(...)` 与 `.with_parent(...)`；`serde` feature 报文互转 | `validate`、`validate_for_create` | `criteria` / `Solution::criteria` |
| Go | 结构体字面量 + json 标签 | `Solution.Validate`、`ValidateForCreate` | `Criteria` / `Solution.Criteria` |
| TypeScript | `Solution` 与 `SolutionInput` 接口；原生 `JSON.stringify` / `JSON.parse` | `validate`、`validateForCreate`、`isSolution` | `criteriaOf` |
| Python | `frozen dataclass`；`Solution.from_dict` / `to_dict` | `Solution.validate`、`validate_for_create`、`is_valid` | `criteria_of` / `Solution.criteria` |
| Dart | `const` 构造函数；`Solution.fromJson` / `toJson` | `Solution.validate`、`validateForCreate`、`isValid` | `criteriaOf` / `Solution.criteria` |

`validate` 检查 `id` 必填且为 UUID、`name` / `title` / `content` 非空、`parent` 非空时 `name` 必须以 `{parent}-` 开头；`validate_for_create` 只放宽 `id`，其余规则相同。

创建输入的 `id` 允许为空：空串或缺省都表示请求数据面生成 ID；非空时必须符合 UUID 格式。各语言按自身类型系统表达空值——Rust、Go、Python、Dart 用空串，TypeScript 用 `SolutionInput` 的可选 `id`——不要求构造形式一致。`Solution` 是持久化模型，完整持久化对象必须有非空 UUID；创建输入允许空 id 是应用层约定，不代表持久化模型允许空 id。

`criteria` 只认正文 `## 反馈` 章节里的任务列表条目，`###` 等更深标题仍属于反馈段。

同一份报文在五种语言中通用：

```json
{
  "id": "6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f",
  "name": "software-engineering-collect",
  "parent": "software-engineering",
  "title": "需求收集",
  "description": "把散落的诉求收成一份能开工的需求。",
  "content": "## 反馈\n\n- [ ] 换人能只照原文复述诉求。\n"
}
```

### 接上仓储

`SolutionRepository` 是标准库定义的存取 Port，五个方法对应 `list`、`get`、`create`、`update`、`delete`。应用负责实现或复用实现，库本身不连 HTTP。

| **语言** | **Port 形态** | **调用风格** | **不存在表达** |
|:--|:--|:--|:--|
| Rust | `trait SolutionRepository` | 同步，`Result` | `Ok(None)` |
| Go | 封口 `interface`，方法带 `context.Context` | 同步 | `(nil, nil)` |
| TypeScript | `interface SolutionRepository` | `Promise` | `null` |
| Python | `typing.Protocol` | 同步 | `None` |
| Dart | `abstract interface class` | `Future` | `null` |

复用现成实现时，直接用标准库的 `http` feature：

```rust
use quanttide_consult::http::HttpSolutionRepository;

let repository = HttpSolutionRepository::new(&base, token);
```

自己实现时，把 HTTP 结果按仓储操作的资源语义映射成 `RepositoryError`，不能只看状态码：

| **仓储操作** | **资源语义** | **404 时映射** |
|:--|:--|:--|
| `get` 单条 | 目标方案是否存在 | 空值，不算错误 |
| `update`、`delete` 单条 | 被操作方案是否存在 | `NotFound`，带 id |
| `create` 写集合、`list` 查集合 | 接口或资源集合是否存在 | `Rejected` |

`POST /solutions` 的 404 表示集合端点或其他目标不存在，不是某个方案不存在，因此归 `Rejected` 而不是 `NotFound`。其余非 2xx 一律映射为 `Rejected`，带上状态码与服务端正文；409 同 id 冲突、400 校验失败都走这里。连不上或响应 JSON 读不了映射为 `Unavailable`，原因写进 `message`。

实现里不要重做业务校验，也不要把可识别的 HTTP、网络或 JSON 解析错误原样返回；`create` 与 `update` 必须返回数据面写入后的完整方案，包含服务端生成的 id。

### 统一目标定位

不要再自己判断 UUID 形状、自己列清单过滤。先用各语言的解析入口把目标分类成 id 或 name，再调 `resolve` 查仓储：

| **语言** | **解析入口** | **定位操作** |
|:--|:--|:--|
| Rust | `Target::parse` | `resolve` |
| Go | `ParseTarget` | `Resolve(ctx, repo, target)` |
| TypeScript | `parseTarget` | `resolve(repo, target)` |
| Python | `parse_target` | `resolve(repo, target)` |
| Dart | `parseTarget` | `resolve(repo, target)` |

UUID 形状按 id 查，其余按 name 过滤，空串归 name；查不到回 `NotFound`，名称撞多条回 `Ambiguous` 并带条数。Resolve 回答“用户指的是哪个方案”，与 Validate 回答“准备写入的方案是否合法”是两件事，不应混成一个操作。

### 写之前先校验

写入前先过领域校验，校验不过不发请求；更新是整条替换，不合并字段、不做局部更新、不隐式保留缺失字段。新建场景允许空 id，由数据面生成；完整持久化对象不允许空 id。

五语言 Application 的 `update` 契约一致：目标 id 是操作目标，输入对象的 id 不参与定位。SDK 先以目标 id 覆盖输入的 id（不因入参 id 与目标不同而报错，也不修改调用方传入的对象），再按 `validate` 做完整领域校验。Rust CLI 在文件输入适配层额外保护：文件 id 与目标 id 不一致直接拒绝，不静默覆盖；文件缺 id 时补目标 id。这是 CLI 的文件策略，不是 SDK Application 的特殊规则。

### 收口命令行与错误出口

Rust 包带 `cli` feature：应用只负责造仓储、取凭据、挂全局参数，把 `SolutionCommand` 挂进自己的命令树，调用 `execute`。

```rust
use clap::{Parser, Subcommand};
use quanttide_consult::cli::{execute, SolutionCommand};

#[derive(Parser)]
#[command(name = "my-consult", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Solution {
        #[command(subcommand)]
        command: SolutionCommand,
    },
}

fn main() -> std::process::ExitCode {
    let cli = Cli::parse();
    let Command::Solution { command } = cli.command;
    let repository = build_repository(); // 应用自己的事：地址与令牌
    let base = "https://api.quanttide.com/qtcloud-consult";
    execute(&command, &repository, base)
}
```

接入后直接得到五个动词、统一的终端排版与退出码：运行失败一律 1，用法错误由 clap 自管；输入文件读取与 JSON 解析失败由应用自理。凭据获取留在应用层，不进 `SolutionRepository` Port。

Go、TypeScript、Python、Dart 包当前只交付 Domain 与 Application 两层，不含 CLI integration。命令行适配由应用在 `create`、`update`、删除等应用操作之上自行编写，但错误仍统一从 `ApplicationError` 收口，文案与退出码语义与 Rust 保持一致。`delete` 在 TypeScript 中因保留字导出为 `deleteSolution`，其余语言直接导出 `delete`。

## 错误模型

仓储实现只回三种 `RepositoryError`，SDK 单向转成 `ApplicationError`：不存在直转成 `NotFoundError`，拒绝与不可用包进 `RepositoryFailure`，转换不反向。`NotFound` 的 `target` 取原 id；`Ambiguous` 与 `Validation` 不由转换函数产生。

| **语言** | **仓储错误** | **应用错误** | **转换入口** |
|:--|:--|:--|:--|
| Rust | `RepositoryError::{NotFound, Rejected, Unavailable}` | `ApplicationError::{NotFound, Ambiguous, Repository, Validation}` | `From<RepositoryError>` |
| Go | 封口 `RepositoryError` + 三种具体错误类型 | 封口 `ApplicationError` + 四种具体错误类型 | `ConvertRepositoryError` |
| TypeScript | `RepositoryError` 子类 | `ApplicationError` 子类 | `toApplicationError` |
| Python | `RepositoryError` 子类 | `ApplicationError` 子类 | `to_application_error` |
| Dart | `sealed class RepositoryError` | `sealed class ApplicationError` | `toApplicationError` |

Go 的 `RepositoryError` 是 SDK 提供的封闭错误集合：接口带包内私有方法，接入方不能任意新增变体，仓储实现只能构造 SDK 提供的三种标准错误类型报告失败；错误用 `errors.As` 判别具体类型，`RepositoryFailure` 与 `ValidationFailure` 实现 `Unwrap()`。Go Port 带 `context.Context` 也是合理的语言差异，只传递取消与超时，不改业务语义，不要求其他语言对齐。

TypeScript、Python、Dart 中可识别的 HTTP、网络与解析错误必须先转换为三种标准仓储错误；非 `RepositoryError` 的未知异常原样透传，不猜、不改写成业务错误。统一文案与字段细节见 [五合一 API 参考](../api-references/index.md)。

## 案例 qtcloud-consult

`qtcloud-consult` 是能力提供者，也是 Rust 数据面拥有者，接入重点是把仓储实现接入自己的库并自用 CLI。

`http` feature（`quanttide-consult` 0.1.2 起）提供通用 `HttpSolutionRepository`；应用的库层保留自己的数据面基址（`DEFAULT_PROVIDER_URL`）与凭据装配，CLI 层保留 `--provider`、`--auth`、凭据文件、clap 解析与终端排版。写操作才取令牌，读操作公开访问；令牌由 CLI 取好再交给仓储，取不到就在 CLI 报错。

```rust
use quanttide_consult::http::HttpSolutionRepository;
use quanttide_consult::cli::{execute, SolutionCommand};

let repository = HttpSolutionRepository::new(&base, token);
execute(command, &repository, &base)
```

CLI 参数与环境变量：`--provider` / `QTCLOUD_CONSULT_PROVIDER_URL` 指定数据面，`--auth` / `QTCLOUD_CONSULT_AUTH_URL` 指定身份云；共享凭据文件默认在 `~/.config/quanttide/credentials.json`，可用 `QTCLOUD_CREDENTIALS` 覆盖。写操作取不到令牌时直接报错退出，不发注定 401 的请求。

其他语言自己做数据面时，照同样边界拆：仓储与 HTTP 客户端放进库，凭据读取、命令行参数与终端输出放在调用层。

## 案例 qtconsult

`qtconsult` 是能力消费者，也是 Rust 咨询 CLI，接入重点是挂标准库的 `cli` 与 `http` feature，不依赖另一个 CLI。

它显式依赖 `quanttide-consult`（features `serde`、`cli`、`http`），默认 provider 指向自己的 provider（`https://api.quanttide.com/qtconsult`）；`solution` 子命令挂标准库的 `SolutionCommand`，仓储用 `HttpSolutionRepository`，四个转换命令 `requirement`、`research`、`decision`、`execution` 保持自有。

配置用自己的环境变量：`--provider` / `--auth` 或 `QTCONSULT_PROVIDER_URL` / `QTCONSULT_AUTH_URL`；凭据优先读 `QTCONSULT_TOKEN`，其次共享登录凭据文件，再退回 `QTCONSULT_USERNAME` 与 `QTCONSULT_PASSWORD` 口令模式。

命令行行为与 `qtcloud-consult` 同构：

```bash
qtconsult solution list
qtconsult solution get devops-engineering
qtconsult solution create solution.json
qtconsult solution update devops-engineering solution.json
qtconsult solution delete devops-engineering
```

接入时有一项破坏性变更：旧的 `update <name> -f <file>` 改为位置参数 `update <name> <file>`，在 CHANGELOG 中标 `!` 并写明迁移方式。

## 数据迁移

如果方案原先存在 qtconsult 旧 provider 的 `/solutions` 下，迁移脚本在 qtconsult 仓 `scripts/migrate_solutions.py`。它支持旧端点拉取或本地导出目录，自动跳过 `claims/` 认领记录，逐条 `POST` 给新数据面，生成 `legacy_name → 新 id` 映射文件并回读对账。

先看计划，不写入：

```bash
python scripts/migrate_solutions.py --dry-run
```

确认后带写令牌执行：

```bash
QTCONSULT_TOKEN=... python scripts/migrate_solutions.py --mapping solution-id-map.json
```

迁移工具的安全约束是重复执行不会意外覆盖新数据面已经产生的业务修改：同名且字段一致的方案幂等复用；同名但字段不一致默认中止；只有显式传 `--overwrite-existing` 才按旧数据整体覆盖并保留原 id。首次迁移后若新数据面已有人改过方案，再次执行会命中字段差异并中止，而不是把旧数据重新覆盖回去。

迁移顺序：停写、导出、导入、对账、切读写，确认新客户端验收通过后再删旧 `/solutions` 路由。看板卡片、认领与实施反馈不迁，继续留在原 provider。

## 验收

先在应用仓跑两层测试：

- Domain 与 Application 契约以标准库为准，各语言包都有契约测试；Rust 正本在 `packages/rust/tests/application.rs`，覆盖定位、五动词语义、错误转换与 `ApplicationError` 语义。五语言契约测试比统一代码结构更重要——标准库统一的是行为契约，不是某一种语言的实现。
- 应用侧补 Adapter 契约测试：HTTP 状态码与资源语义映射、数据读写一致性、仓储行为符合 Port、错误不丢必要信息。qtcloud-consult 在 `tests/`，qtconsult 在 `src/cli/tests/adapter.rs`，用本地桩服务跑真实二进制。

两层都过，再跑各自仓里的测试与本地栈。完成后，你的应用应与其他接入方拥有同一套方案模型、定位行为与错误语义；Rust 命令行还应共享同一棵 `solution` 子树、同一套输出与退出码。
