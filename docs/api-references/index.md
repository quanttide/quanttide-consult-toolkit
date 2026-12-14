# 量潮咨询标准库 API 参考

`quanttide-consult` 五语言包实现同一套 Solution Management SDK 契约：Rust、Go、TypeScript、Python 与 Dart 共用同一份领域模型、校验规则、仓储 Port、定位行为与错误语义。领域模型与校验的正本在 `docs/specification/solutions`，本文件把五份语言参考合为一处；逐语言语法示例见文末的分语言参考。

## 语言入口

| **语言** | **入口** | **调用风格** | **错误表达** | **分语言参考** |
|:--|:--|:--|:--|:--|
| Rust | `quanttide_consult`，`cli` feature 含 CLI 集成 | 同步；`Result` 与枚举 | `Result` + `RepositoryError` / `ApplicationError` | [Rust](rust.md) |
| Go | `quanttide_consult` | 同步；仓储方法带 `context.Context` | 封口 `error` 接口 + `errors.As` | [Go](go.md) |
| TypeScript | `quanttide-consult` | 访问数据面返回 `Promise` | `Error` 子类 + `instanceof`，未知异常原样透传 | [TypeScript](typescript.md) |
| Python | `quanttide_consult` | 同步 | 异常；`ValueError` / `Exception` 子类 | [Python](python.md) |
| Dart | `package:quanttide_consult/quanttide_consult.dart` | 访问数据面返回 `Future` | 异常；`sealed class` 层级 | [Dart](dart.md) |

## 操作契约

SDK 提供的能力，按是否经 `SolutionRepository` Port 访问数据面分两类。这里的“访问数据面”都经过 Port，库本身不连存储。写操作先过 Domain 校验再碰仓储，校验不过不发请求。

| **操作** | **输入** | **结果** | **是否访问数据面** |
|:--|:--|:--|:--|
| Validate | Solution | 校验通过或 `ValidationError` | 否 |
| ValidateForCreate | Solution | 校验通过或 `ValidationError` | 否 |
| Criteria | 正文内容 | 验收标准原文列表 | 否 |
| ParseTarget | string | `Target` | 否 |
| Resolve | `Target` | `Solution` | 是 |
| Create | Solution | 写入后的完整 `Solution` | 是 |
| Update | ID + Solution | 替换后的完整 `Solution` | 是 |
| Delete | ID | 无返回或错误 | 是 |

操作名按语言绑定：

| **操作** | **Rust** | **Go** | **TypeScript** | **Python** | **Dart** |
|:--|:--|:--|:--|:--|:--|
| Validate | `Solution::validate` | `Solution.Validate` | `validate` | `Solution.validate` | `Solution.validate` |
| ValidateForCreate | `Solution::validate_for_create` | `Solution.ValidateForCreate` | `validateForCreate` | `Solution.validate_for_create` | `Solution.validateForCreate` |
| Criteria | `criteria` / `Solution::criteria` | `Criteria` / `Solution.Criteria` | `criteriaOf` | `criteria_of` / `Solution.criteria` | `criteriaOf` / `Solution.criteria` |
| ParseTarget | `Target::parse` | `ParseTarget` | `parseTarget` | `parse_target` | `parseTarget` |
| Resolve | `resolve` | `Resolve` | `resolve` | `resolve` | `resolve` |
| Create | `cli::execute` 编排 | `Create` | `create` | `create` | `create` |
| Update | `cli::execute` 编排 | `Update` | `update` | `update` | `update` |
| Delete | `cli::execute` 编排 | `Delete` | `deleteSolution` | `delete` | `delete` |

Rust 的 Application 层直接导出 `resolve`、仓储 Port 与错误类型，写操作由 `cli` feature 的 `execute` 编排；其余四种语言直接导出 `create`、`update`、`delete` 应用操作函数。

## Domain

数据模型、校验与领域规则；纯逻辑，不碰仓储。各语言的模型、校验与常量口径一致，只在语法和失败载体上不同。

### Solution 模型

一个可独立交付的咨询方法单元，六个字段与报文形状一致：

| **字段** | **说明** | **约束** |
|:--|:--|:--|
| `id` | 全局唯一标识 | UUID，8-4-4-4-12 位十六进制 |
| `name` | 方案唯一标识 | 顶层用目录名，子方案用 `{parent}-{child}` |
| `parent` | 父方案 | 可缺省；缺省或空串都表示顶层 |
| `title` | 方案标题 | 非空 |
| `description` | 一句话摘要 | 可为空串，不参与非空校验 |
| `content` | Markdown 正文 | 非空，按困境、原因、处方、反馈四段组织 |

字段名就是报文形状，直接对应 JSON；`parent` 缺省时序列化省略该字段，缺失的文本字段按空串处理，`parent` 为空串等同于缺省。构造不负责校验，也不生成 id。

| **语言** | **构造与报文** |
|:--|:--|
| Rust | `Solution::new(...)` 与 `.with_parent(...)`；`serde` feature 打开报文互转，`parent` 为 `None` 时省略 |
| Go | 结构体字面量 + json 标签；`Parent` 为空串时 `omitempty` 省略 |
| TypeScript | `Solution` 接口与对象字面量；`SolutionInput` 把 `id` 放宽为可选；`parent` 缺省或不下发 |
| Python | `frozen dataclass`；`Solution.from_dict` 吃 `json.loads` 结果，`to_dict` 省略为 `None` 的 `parent` |
| Dart | `const` 构造函数；`Solution.fromJson` 与 `toJson`；`parent` 为 `null` 时省略，文本字段非字符串时抛 `FormatException` |

示例报文：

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

### 领域校验

`validate` 校验已存在的方案：`id` 必填且为 UUID，`name` / `title` / `content` 非空，`parent` 非空时 `name` 必须以 `{parent}-` 开头。`validate_for_create` 与它共用同一套字段校验，只放宽 `id`——空串或缺省视为合法，交给存储端生成，非空时同样必须是 UUID，不虚构占位 id。

`description` 构造或解析时必须为字符串、允许空串；TypeScript 的 `validate` 与 `validateForCreate` 对缺失或非字符串报 `description is required`，其余语言在构造或解析时归为空串。校验不检查名称唯一性、不访问仓储，唯一性由数据面裁判。UUID 形状规则与 `Target` 解析共用同一份实现，不引入 uuid 依赖。

失败文案与校验规则一一对应：

- `id is required`
- `id must be a UUID`
- `name is required`
- `title is required`
- `description is required`（仅 TypeScript 对缺失或非字符串报出）
- `content is required`
- `name must start with parent + "-"`

| **语言** | **失败载体** | **辅助入口** |
|:--|:--|:--|
| Rust | `ValidationError`，`Result<(), ValidationError>` | 无 |
| Go | `*ValidationError{Message}`，返回 `error` | 无 |
| TypeScript | `ValidationError extends Error`，返回 `ValidationError \| null` | `isSolution(value)` |
| Python | `ValidationError(ValueError)`，抛异常 | `Solution.is_valid` |
| Dart | `ValidationError(ArgumentError)`，抛异常 | `Solution.isValid` |

### 验收标准提取

验收标准住在正文的 `## 反馈` 章节里，不单独存字段；标准改了原文，按旧原文落下的判定不再计数。

只认二级标题 `## 反馈` 所属章节里的 Markdown 任务列表条目，支持 `- [ ]`、`- [x]`、`- [X]`，列表符号支持 `-`、`*`、`+`，允许行首缩进，缩进的子列表条目照常提取，顺序与正文一致。章节从 `## 反馈` 标题行开始，到下一个同级或更高级标题（`#` 或 `##`）之前结束；`###` 等更深标题及其条目仍属于反馈段。标题按行首 `#` 数与空白后的整段文本判定，`### 反馈` 不算。没有反馈章节时返回空列表；按行级匹配，不做完整 Markdown 解析，不识别围栏代码块与行内代码，续行不并入上一条，`- [ ]` 后没有内容的条目不提取。

```markdown
## 方案

正文。

## 反馈

- [ ] 第一条
  - [ ] 子列表
- [x] 第二条

### 补充说明

- [ ] 第三条

## 附录

- [ ] 不应提取
```

提取结果为 `["第一条", "子列表", "第二条", "第三条"]`。

### 常量

五语言共用领域英文名 `"consulting-management"`，由 `scripts/contract.sh` 的 `contract_domain` 钉住，改它要五种语言一起改。版本各语言独立计版，不进契约，取值以各包清单为准。

| **语言** | **领域常量** | **版本常量** |
|:--|:--|:--|
| Rust | `DOMAIN` | `VERSION` |
| Go | `Domain` | `Version` |
| TypeScript | `DOMAIN` | `VERSION` |
| Python | `DOMAIN` | `__version__` |
| Dart | `domain` | `version` |

## Application

操作定义与应用和领域之间的交互：纯逻辑不碰 HTTP、不碰存储。同步或异步按语言习惯：Rust、Go、Python 同步，TypeScript 返回 `Promise`，Dart 返回 `Future`；Go 的仓储方法额外带 `context.Context`，只传递取消与超时，不做业务判断，其余语言不设 `context`，取消与超时由仓储实现按各自客户端处理。

### SolutionRepository

方案存取的 Port：库定义、应用实现、库调用，按 DDD 仓储模式模仿一个方案集合，只做存取、不掺业务规则。

| **方法** | **契约** |
|:--|:--|
| `list` | 查询条件现只有 `parent` 精确过滤，空值或空串表示不过滤 |
| `get` | 按 id 取；不存在回空值，不伪装成其他错误；其余错误照报 |
| `create` | 方案 id 可空，缺省由存储端生成；返回写入后的完整方案 |
| `update` | 整条替换，不合并字段、不局部更新、不隐式保留缺失字段；id 以入参为准 |
| `delete` | 只删这一条；不存在回 `NotFound` 仓储错误 |

输入校验由 SDK 在调用仓储前完成，实现里不要重做一遍，也不要把业务规则写进实现。`create` 与 `update` 必须返回权威数据面写入后的完整对象，含服务端生成的 id、默认字段与规范化结果，实现对该结果负责，SDK 不重复校验。

各语言 Port 签名：

```rust
pub trait SolutionRepository {
    fn list(&self, parent: Option<&str>) -> Result<Vec<Solution>, RepositoryError>;
    fn get(&self, id: &str) -> Result<Option<Solution>, RepositoryError>;
    fn create(&self, solution: &Solution) -> Result<Solution, RepositoryError>;
    fn update(&self, id: &str, solution: &Solution) -> Result<Solution, RepositoryError>;
    fn delete(&self, id: &str) -> Result<(), RepositoryError>;
}
```

```go
type SolutionRepository interface {
    List(ctx context.Context, parent string) ([]Solution, RepositoryError)
    Get(ctx context.Context, id string) (*Solution, RepositoryError)
    Create(ctx context.Context, solution Solution) (Solution, RepositoryError)
    Update(ctx context.Context, id string, solution Solution) (Solution, RepositoryError)
    Delete(ctx context.Context, id string) RepositoryError
}
```

```ts
export interface SolutionRepository {
  list(parent?: string): Promise<Solution[]>;
  get(id: string): Promise<Solution | null>;
  create(solution: SolutionInput): Promise<Solution>;
  update(id: string, solution: SolutionInput): Promise<Solution>;
  delete(id: string): Promise<void>;
}
```

```python
class SolutionRepository(Protocol):
    def list(self, parent: str | None = None) -> list[Solution]: ...
    def get(self, id: str) -> Solution | None: ...
    def create(self, solution: Solution) -> Solution: ...
    def update(self, id: str, solution: Solution) -> Solution: ...
    def delete(self, id: str) -> None: ...
```

```dart
abstract interface class SolutionRepository {
  Future<List<Solution>> list({String? parent});
  Future<Solution?> get(String id);
  Future<Solution> create(Solution solution);
  Future<Solution> update(String id, Solution solution);
  Future<void> delete(String id);
}
```

各语言的 `get` 不存在表达：Rust `Ok(None)`、Go `(nil, nil)`、TypeScript `null`、Python `None`、Dart `null`。HTTP 仓储实现分别用 `HttpSolutionRepository` / `HTTPSolutionRepository`：`GET /solutions?parent=`、`GET` 404 映射为不存在、`POST /solutions` 同 id 409 映射为 `Rejected`、`PUT /solutions/{id}` 替换语义、`DELETE /solutions/{id}`。

### Target 与 Resolve

`Target` 是应用层的纯数据值对象，表达“通过 id 还是 name 找方案”；解析只做分类，不查询、不判断存在性。UUID 形状规则（8-4-4-4-12 位十六进制）归 id，其余归 name，空串归 name。

| **语言** | **目标表示** | **解析入口** |
|:--|:--|:--|
| Rust | `Target::Id(String)` / `Target::Name(String)` | `Target::parse` |
| Go | `Target{Kind, Value}`，`TargetID` / `TargetName` | `ParseTarget` |
| TypeScript | `{ kind: "id" \| "name"; value: string }` | `parseTarget` |
| Python | `Target(kind, value)`，`kind` 为 `"id"` / `"name"` | `parse_target` |
| Dart | `Target(TargetKind.id / name, value)` | `parseTarget` |

`resolve` 按目标查仓储：id 走 `get`，不存在回 `NotFound`；name 走 `list` 按名称精确过滤，零条 `NotFound`、一条成功、多条 `Ambiguous` 并带条数。按 name 定位当前走“列全部后在 SDK 内过滤”，是当前版本的简单定位策略，不是永久的数据访问约束；方案规模变大后可扩展按 name 的查询接口，本期不预埋。依赖仓储取数，不自己访问存储，也不对找到的方案再做校验。

### Create

新建输入先走 `validate_for_create`：id 允许为空，空串或缺省都表示请求数据面生成 ID；id 非空时必须为 UUID；其余字段按完整领域规范校验。各语言按自身类型系统表达空值，不要求构造形式一致。校验不过回 `ValidationFailure`，不发请求。校验通过后调用仓储 `create`，仓储错误按转换规则透传；返回仓储返回的完整 `Solution`，不自行生成 id，也不对返回值再校验。

`Solution` 是持久化模型，完整持久化对象必须有非空 UUID；创建输入允许空 id 是应用层输入约定，不代表持久化领域对象允许空 id。

### Update

目标 id 是操作目标，替换语义为整条替换——不合并字段、不局部更新、不隐式保留缺失字段；替换后的完整对象必须满足领域规范，返回值以权威数据面为准，不重复校验。

五语言 Application 的 `update` 契约一致：目标 id 是操作目标，输入对象的 id 不参与定位；SDK 先以目标 id 覆盖输入的 id（不因入参 id 与目标不同而报错，也不修改调用方传入的对象），再按 `validate` 做完整领域校验，不过回 `ValidationFailure`。

Rust CLI 在文件输入适配层额外保护：文件 id 与目标 id 一致才更新，不一致回 `Validation` 不静默覆盖；文件缺 id 由 SDK 补目标 id，再走 `validate`。这是 CLI 的文件策略，不是 Application 契约的特殊规则。

### Delete

按已解析出的方案 id 删除这一条，不校验、不改数据。按 name 删除先用 `resolve` 拿到 id 再调删除；仓储的 `RepositoryNotFoundError` 转为 `NotFoundError`，其余仓储错误包进 `RepositoryFailure`，成功返回无值。

## 错误与转换

错误分两层，转换单向，应用层只感知 `ApplicationError`。仓储实现报告存取失败用 `RepositoryError`，SDK 负责转成 `ApplicationError`；传输层映射——HTTP 状态码、CLI 退出码——归各应用，不进本包。

### RepositoryError

仓储 Port 的错误类型，三种语义：

| **语义** | **约束与说明** |
|:--|:--|
| 不存在 | 带 id；`get` 不用它，用空值表达；`delete` 与 `update` 用它 |
| 服务端拒绝 | 带可选 status 与 message；status 是底层诊断信息而非业务语义，SDK 不解读状态码、不依赖 HTTP |
| 服务端不可用 | 带 message；表示连不上或响应读不了 |

两类失败的语义不与 Domain 的 `Validation` 重叠：本地校验省一次往返，不是替代仓储端裁判。实现中遇到可识别的 HTTP、网络、JSON 解析等底层错误，一律转换为三种标准错误之一，不得原样返回；非 `RepositoryError` 的未知异常在 TypeScript / Python / Dart 中原样透传。

| **语义** | **Rust** | **Go** | **TypeScript** | **Python** | **Dart** |
|:--|:--|:--|:--|:--|:--|
| 不存在 | `NotFound { id }` | `RepositoryNotFoundError{ID}` | `RepositoryNotFoundError(id)` | `RepositoryNotFoundError(id)` | `RepositoryNotFoundError(id)` |
| 服务端拒绝 | `Rejected { status: Option<u16>, message }` | `RepositoryRejectedError{Status, Message}`，`Status` 为 0 表示未提供 | `RepositoryRejectedError(message, status?)` | `RepositoryRejectedError(message, status=None)` | `RepositoryRejectedError(message, status: ...)` |
| 服务端不可用 | `Unavailable { message }` | `RepositoryUnavailableError{Message}` | `RepositoryUnavailableError(message)` | `RepositoryUnavailableError(message)` | `RepositoryUnavailableError(message)` |

### ApplicationError

应用层唯一的错误类型，四类语义：

| **变体** | **说明** |
|:--|:--|
| `NotFound` | 定位不到方案；`target` 是 id 或 name |
| `Ambiguous` | 只在按 name 定位撞上多条时产生；带方案名与命中条数 |
| `Repository` | 包装 `RepositoryRejectedError` / `RepositoryUnavailableError` |
| `Validation` | 进仓储前的领域校验失败 |

| **语义** | **Rust** | **Go** | **TypeScript** | **Python** | **Dart** |
|:--|:--|:--|:--|:--|:--|
| 定位不到 | `NotFound { target }` | `NotFoundError{Target}` | `NotFoundError(target)` | `NotFoundError(target)` | `NotFoundError(target)` |
| 名称撞车 | `Ambiguous { name, count }` | `AmbiguousError{Name, Count}` | `AmbiguousError(solutionName, count)` | `AmbiguousError(name, count)` | `AmbiguousError(name, count)` |
| 仓储透传 | `Repository(RepositoryError)` | `RepositoryFailure{Err}` | `RepositoryFailure(repositoryError)` | `RepositoryFailure(repository_error)` | `RepositoryFailure(repositoryError)` |
| 领域校验 | `Validation(ValidationError)` | `ValidationFailure{Err}` | `ValidationFailure(validationError)` | `ValidationFailure(validation_error)` | `ValidationFailure(validationError)` |

### 转换规则

`RepositoryError` 到 `ApplicationError` 单向且全量，不反向：

| **RepositoryError** | **ApplicationError** |
|:--|:--|
| `RepositoryNotFoundError` | `NotFoundError`，`target` 取原 id |
| `RepositoryRejectedError` | `RepositoryFailure`，原错误包入 |
| `RepositoryUnavailableError` | `RepositoryFailure`，原错误包入 |

转换入口：Rust `From<RepositoryError> for ApplicationError`、Go `ConvertRepositoryError`、TypeScript / Dart `toApplicationError`、Python `to_application_error`。`resolve` 对 `get` 的空值显式构造 `NotFound`，不由转换函数代劳。`Ambiguous` 与 `Validation` 不由转换函数产生。

### 错误文案

| **来源** | **错误** | **文案** | **说明** |
|:--|:--|:--|:--|
| Domain | `ValidationError` | 规则原文，如 `title is required` | 规则与校验一一对应 |
| Application | `NotFoundError` | `没有方案：<target>` | `resolve` 定位不到，或 `RepositoryNotFoundError` 转入 |
| Application | `AmbiguousError` | `name「<name>」对上 <count> 条方案，改用 id` | 仅按 name 定位时产生 |
| Application | `RepositoryFailure(RepositoryRejectedError)` | `服务端回了 <status>：<message>` / `服务端拒绝：<message>` | status 缺省时用后一句 |
| Application | `RepositoryFailure(RepositoryUnavailableError)` | `连不上服务端：<message>` | 连不上或响应读不了 |
| Application | `ValidationFailure` | `方案不合规：<原因>` | 进仓储前校验不过 |

Go 用 `Error()`、Python 用 `str(error)`、TypeScript 用 `message`、Dart 用 `toString()`、Rust 用 `Display` 输出同一套文案。Go 的 `RepositoryFailure` 与 `ValidationFailure` 实现 `Unwrap()`，可用 `errors.As` 取出底层错误；TypeScript / Python / Dart 用 `instanceof` / `except` 或 `on` / `switch` 判别类型。

## Rust CLI integration

只有 Rust 包带 CLI 集成，位于 `cli` feature 下，才引入 clap。命令树归应用，形状归 SDK；两个命令行工具挂同一棵 `SolutionCommand` 子树，应用侧只保留全局参数与自有命令。

### SolutionCommand 与 execute

```rust
#[derive(clap::Subcommand)]
pub enum SolutionCommand {
    /// 列清单（读公开）
    List { #[arg(long)] parent: Option<String> },
    /// 看一条：id 或 name（读公开）
    Get { target: String },
    /// 新建：文件是一条方案的 JSON
    Create { file: PathBuf },
    /// 整条替换：文件就是替换后的完整方案
    Update { target: String, file: PathBuf },
    /// 删除：只删这一条
    Delete { target: String },
}
```

`execute` 的入口签名：

```rust
pub fn execute(
    command: &SolutionCommand,
    repository: &dyn SolutionRepository,
    source: &str,
) -> ExitCode
```

`execute` 编排 Input、Application、Renderer、ExitCode 四段：`source` 是清单计数行里的数据面标识；List 按 name 排序并渲染清单，空清单给空态文案；Create 与 Update 先读文件、反序列化成 `Solution`、过 Domain 校验，不过不发请求；Get、Update、Delete 先 `resolve` 目标；输出走渲染函数打到标准输出，错误打到标准错误并按映射表定退出码；凭据由应用传入的仓储实现持有，`execute` 不取令牌。文件读取与 JSON 解析是输入适配，不进 Application。

### 渲染

三个纯函数吃结构化数据、返回 `String`，不直接打印，方便快照测试：

```rust
pub fn render_list(solutions: &[Solution], source: &str) -> String;
pub fn render_solution(solution: &Solution) -> String;
pub fn render_receipt(action: &str, solution: &Solution) -> String;
```

`render_list` 出清单计数行与缩进行；`render_solution` 出单条 `id:` 块加 `content` 字段的 Markdown 原文，渲染只展示、不解释、不重组领域数据；`render_receipt` 出写入回执一行。渲染不感知错误，错误文案由 `execute` 按映射表输出。

### 错误与退出码

Application 表达错误语义，CLI 映射进程退出码：运行失败一律 1，用法错误由 clap 自管。

| **来源** | **错误** | **退出码** | **说明** |
|:--|:--|:--|:--|
| Application | `NotFound` | 1 | 定位不到方案 |
| Application | `Ambiguous` | 1 | 名称撞了多条 |
| Application | `Repository(Rejected)` | 1 | 仓储端拒绝，status 与 message 透传 |
| Application | `Repository(Unavailable)` | 1 | 仓储端连不上，message 带原因 |
| Application | `Validation` | 1 | 进入仓储前校验不过，不发请求 |
| CLI | 输入文件读取或解析失败 | 1 | 输入适配层产生，不经 Application |
| clap | 用法错误 | clap 自管 | 参数与子命令用法问题 |
