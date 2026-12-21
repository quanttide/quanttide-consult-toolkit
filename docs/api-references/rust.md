# Rust 库 API 参考

## 操作契约

SDK 提供的能力，按是否经 `SolutionRepository` Port 访问数据面分两类。这里的“访问数据面”都经过 Port，库本身不连存储；写操作由 `cli` feature 的 `execute` 编排。

| **操作** | **输入** | **输出** | **是否访问数据面** |
|:--|:--|:--|:--|
| Validate | Solution | Result<(), ValidationError> | 否 |
| ValidateForCreate | Solution | Result<(), ValidationError> | 否 |
| Criteria | Content | Vec<&str> | 否 |
| ParseTarget | string | Target | 否 |
| Resolve | Target | Result<Solution, ApplicationError> | 是 |
| Create | Solution | Result<Solution, ApplicationError> | 是 |
| Update | ID + Solution | Result<Solution, ApplicationError> | 是 |
| Delete | ID | Result<(), ApplicationError> | 是 |

## Domain

数据模型、校验与领域规则；字段与校验的正本在 `docs/specification/solutions`，本文只写 Rust 侧表达。

- `Solution`：结构体与构造。
- `validate`、`validate_for_create` 与 `ValidationError`：必填、UUID、子方案前缀校验，失败回 `ValidationError`；`validate_for_create` 允许新建时 `id` 为空，其余规则相同。
- `criteria`：验收标准提取，只认正文二级标题 `## 反馈` 所属章节的任务列表条目（到下一个 `#` / `##` 标题为止，`###` 等更深标题仍属于反馈段；没有反馈章节返回空列表）。
- `DOMAIN`、`VERSION`：常量。
- `serde` feature：字段与报文同口径；`parent` 为 `None` 时省略，空串归 `None`；缺省字段按空值处理。

## Application

操作定义与应用和领域之间的交互，纯逻辑不碰 HTTP，全同步——两个调用方都是阻塞式 CLI，不引 async。

### SolutionRepository

方案存取的 Port：库定义、应用实现、库调用，按 DDD 仓储模式模仿一个方案集合，只做存取、不掺业务规则。

```rust
pub trait SolutionRepository {
    fn list(&self, parent: Option<&str>) -> Result<Vec<Solution>, RepositoryError>;
    fn get(&self, id: &str) -> Result<Option<Solution>, RepositoryError>;
    fn create(&self, solution: &Solution) -> Result<Solution, RepositoryError>;
    fn update(&self, id: &str, solution: &Solution) -> Result<Solution, RepositoryError>;
    fn delete(&self, id: &str) -> Result<(), RepositoryError>;
}
```

行为与边界：`list` 的查询条件现只有 parent 精确过滤；`get` 对不存在回 `Ok(None)`，其余错误照报，“读不到”不伪装成“没有”；`create` 的方案 id 可空，缺省由存储端生成；`update` 是替换语义——不执行字段合并，不执行局部更新，不隐式保留请求中缺失的字段，替换后的对象必须满足完整领域规范，id 以入参为准；`delete` 只删这一条。校验由 SDK 在调用仓储前完成，实现里不要重做一遍，也不要把业务规则写进实现。

错误：三变体见下节；`NotFound` 在 Application 层直转，`Rejected` 与 `Unavailable` 包进 `ApplicationError::Repository`。

示例：`http` feature 提供 `HttpSolutionRepository` 作为本契约的 HTTP 实现（provider 基址 + 写令牌；读公开、写带 Bearer；`get` 的 404 回 `Ok(None)`，`update` / `delete` 的 404 回 `NotFound`，4xx/5xx 回 `Rejected`，传输与解析失败回 `Unavailable`）：

```rust
use quanttide_consult::http::HttpSolutionRepository;

pub struct HttpSolutionRepository { /* 基址、令牌 */ }

impl HttpSolutionRepository {
    pub fn new(base: impl Into<String>, token: Option<String>) -> Self;
}

impl SolutionRepository for HttpSolutionRepository {
    fn list(&self, parent: Option<&str>) -> Result<Vec<Solution>, RepositoryError> { /* GET /solutions?parent= */ }
    fn get(&self, id: &str) -> Result<Option<Solution>, RepositoryError> { /* 404 回 Ok(None) */ }
    fn create(&self, s: &Solution) -> Result<Solution, RepositoryError> { /* POST，同 id 回 409 */ }
    fn update(&self, id: &str, s: &Solution) -> Result<Solution, RepositoryError> { /* PUT，替换语义 */ }
    fn delete(&self, id: &str) -> Result<(), RepositoryError> { /* DELETE */ }
}
```

### RepositoryError

仓储 Port 的错误类型：实现方用它报告存取失败，SDK 负责转成 `ApplicationError`。

```rust
pub enum RepositoryError {
    NotFound { id: String },
    Rejected { status: Option<u16>, message: String },
    Unavailable { message: String },
}
```

行为与边界：`NotFound` 表示目标不存在，带 id，`get` 不用它（用 `Ok(None)`），`delete` 与 `update` 用它；`Rejected` 表示仓储端拒绝了一次已通过本地校验的操作，`status` 是可选的底层诊断信息而非业务语义——SDK 不解读状态码、不依赖 HTTP；`Unavailable` 表示连不上或响应读不了。两类失败的语义不与 Domain 的 `Validation` 重叠：本地校验省一次往返，不是替代仓储端裁判。

错误：被 `ApplicationError::Repository` 包装后透传给 CLI，转换单向，规则见下节。

示例：create 撞 id 时仓储端这样报——`Err(RepositoryError::Rejected { status: Some(409), message: "id 已存在".into() })`。

### ApplicationError

Application 层唯一的错误类型：CLI 只处理它，CLI 输入错误由 CLI 自行处理，不进这个类型。

```rust
pub enum ApplicationError {
    NotFound { target: String },
    Ambiguous { name: String, count: usize },
    Repository(RepositoryError),
    Validation(ValidationError),
}
```

行为与边界：转换单向且全量——`From<RepositoryError>` 把 `NotFound { id }` 直转成 `NotFound { target }`，把 `Rejected` 与 `Unavailable` 包进 `Repository`；定位对 `get` 的 `Ok(None)` 显式构造 `NotFound`，不存在两套处理方式。`Ambiguous` 只在按 name 定位时产生；`Validation` 只在碰仓储之前产生。

错误：各变体的退出码见“错误与退出码”。

示例：按 name 定位撞了三条，回 `Ambiguous { name: "devops-engineering", count: 3 }`。

### Target 与 resolve

应用层的对象定位：`Target` 是纯数据值对象，`parse` 只做分类，`resolve` 是应用操作，依赖仓储取数、不自己访问存储。

```rust
pub enum Target {
    Id(String),
    Name(String),
}

impl Target {
    /// 只负责分类：UUID 形状归 Id，其余归 Name；不查询、不判断存在性。
    pub fn parse(value: &str) -> Self;
}

pub fn resolve(
    repository: &dyn SolutionRepository,
    target: &Target,
) -> Result<Solution, ApplicationError>
```

行为与边界：`parse` 的 UUID 形状规则来自领域规范（8-4-4-4-12 位十六进制），与 `validate` 共用同一份实现，不引入 uuid 依赖；`resolve` 的规则：`Id` 按 id 查，`Ok(None)` 回 `NotFound`；`Name` 列清单按 name 过滤，零条 `NotFound`、一条成功、多条 `Ambiguous`。两个工具共享同一套定位行为。

错误：`NotFound` 与 `Ambiguous` 由定位产生，仓储透传错误包在 `Repository`。

示例：`resolve(&repo, &Target::parse("devops-engineering"))` 返回该方案，或 `Ambiguous`。

## CLI integration

`cli` feature 下可用，才引入 clap。命令树归应用，形状归 SDK。

### SolutionCommand

solution 子树的命令定义：五动词，帮助文案、参数形状与目标语义都在这里定，两个工具打同一棵子树。

```rust
#[derive(clap::Subcommand)]
pub enum SolutionCommand {
    /// 列清单（读公开）
    List {
        /// 只看某个父方案下的子方案
        #[arg(long)]
        parent: Option<String>,
    },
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

行为与边界：文件入参统一为位置参数；全局参数与凭据获取是应用的事，不进这个枚举；帮助文案由 SDK 维护。

错误：解析与用法错误由 clap 自管。

示例：应用侧挂载见 `execute`。

### execute

CLI 的执行入口：编排 Input、Application、Renderer、ExitCode 四段，应用一个调用拿到完整终端行为。

```rust
pub fn execute(
    command: &SolutionCommand,
    repository: &dyn SolutionRepository,
    source: &str,
) -> ExitCode
```

行为与边界：`source` 是清单计数行里的数据面标识（应用传入自己的基址）；List 按 name 排序并渲染清单，空清单给空态文案；Create 与 Update 先读文件、反序列化成 `Solution`、过 Domain 校验，不过不发请求（Create 走 `validate_for_create`，id 可为空由存储端生成；Update 走 `validate`）；Update 的 id 规则——目标 id 与文件 id 一致才更新，不一致回 `Validation` 不静默覆盖，文件缺 id 由 SDK 补目标 id；Get、Update、Delete 先 `resolve` 目标；输出走渲染函数打到标准输出；错误打到标准错误并按映射表定退出码；凭据已在应用传入的仓储实现里，`execute` 不取令牌。文件读取是输入适配，不进 Application。

错误：ApplicationError 是 Application 层唯一的错误类型；输入错误（读文件、JSON 不合法）由 CLI 自行处理，两路汇进同一张退出码映射。

示例：

```rust
Command::Solution(cmd) => {
    let solutions = ProviderSolutions::from_env(); // 基址与凭据，应用自己的事
    quanttide_consult::cli::execute(&cmd, &solutions, &base)
}
```

### 渲染

三个纯函数：吃结构化数据、返回 `String`，不直接打印，两个工具输出一致、可快照测试：

```rust
pub fn render_list(solutions: &[Solution], source: &str) -> String;
pub fn render_solution(solution: &Solution) -> String;
pub fn render_receipt(action: &str, solution: &Solution) -> String;
```

行为与边界：`render_list` 出清单计数行与缩进行；`render_solution` 出单条 `id:` 块加 `content` 字段的 Markdown 原文——正文是 Solution 的字段，渲染只展示、不解释、不重组领域数据；`render_receipt` 出写入回执一行。渲染不感知错误，错误文案由 `execute` 按映射表出。

错误：无，纯函数。

示例：`render_receipt("create", &solution)` 出 `已新建 devops-engineering（857b440a-…）`。

## 错误与退出码

初版映射，两个工具共用一张。Application 表达错误语义，CLI 映射进程退出码：运行失败一律 1，用法错误由 clap 自管。

| **来源** | **错误** | **退出码** | **说明** |
|:--|:--|:--|:--|
| Application | `NotFound` | 1 | 定位不到方案 |
| Application | `Ambiguous` | 1 | 名称撞了多条 |
| Application | `Repository(Rejected)` | 1 | 仓储端拒绝，status 与 message 透传 |
| Application | `Repository(Unavailable)` | 1 | 仓储端连不上，message 带原因 |
| Application | `Validation` | 1 | 进入仓储前校验不过，不发请求 |
| CLI | 输入文件读取或解析失败 | 1 | 输入适配层产生，不经 Application |
| clap | 用法错误 | clap 自管 | 参数与子命令用法问题 |


## 咨询单（Consultation）

Consultation 是咨询与实施的一等对象，字段口径与 provider 的 `/consultations` 一致。

### 领域模型

- `Consultation`：`id` / `question` / `hope` / `background` / `status` / `solution` / `owner` / `urgent` / `reply` / `checks` / `delivery` / `feedback`；`validate` 校验 `id` 为 UUID、`question` 与 `hope` 非空，`validate_for_create` 允许新建时 `id` 为空。
- `ConsultationStatus`：四态 `Pending` / `InProgress` / `Verifying` / `Resolved`，接口取值 `pending` / `in_progress` / `verifying` / `resolved`；`as_str` / `parse` / `label`。
- `ConsultationFeedback`：`result` / `note` / `proof` / `author`；`author` 客户端留空，服务端按调用方身份回填。`FeedbackResult::parse` 认 `resolved` / `partial` / `unresolved`。
- 状态流转纯函数：`reply_directly`（直接答复进入待验证）、`adopt`（采用方案进入实施中并按步骤数初始化勾选）、`set_step`（按步骤数补齐并勾选/取消）、`submit_delivery`（全部勾完才可交付，进入待验证）、`submit_feedback`（`resolved` 进入已解决，其余退回待响应）。

### ConsultationRepository

```rust
pub struct ConsultationFilter {
    pub status: Option<ConsultationStatus>,
    pub solution: Option<String>,
    pub owner: Option<String>,
    pub urgent: Option<bool>,
}

pub trait ConsultationRepository {
    fn list(&self, filter: &ConsultationFilter) -> Result<Vec<Consultation>, RepositoryError>;
    fn get(&self, id: &str) -> Result<Option<Consultation>, RepositoryError>;
    fn create(&self, consultation: &Consultation) -> Result<Consultation, RepositoryError>;
    fn update(&self, id: &str, consultation: &Consultation) -> Result<Consultation, RepositoryError>;
    fn delete(&self, id: &str) -> Result<(), RepositoryError>;
}
```

`RepositoryError` 增加 `ConsultationNotFound { id }`（显示“没有咨询：{id}”），`ApplicationError` 增加同名变体，转换规则与 `Solution` 一致。

`http` feature 提供 `HttpConsultationRepository::new(base, token)`：`list` 编码 `status` / `solution` / `owner` / `urgent` 查询参数；`get` 记住响应 `ETag`，`update` 自动带 `If-Match`（412 映射 `Rejected { status: Some(412) }`）；`get` 的 404 回 `Ok(None)`，`update` / `delete` 的 404 回 `ConsultationNotFound`。

### CLI integration

`cli` feature 新增 `ConsultationCommand` 与 `execute_consultation`：

```rust
pub enum ConsultationCommand {
    List { status: Option<String>, solution: Option<String>, owner: Option<String>, urgent: Option<bool> },
    Get { id: String },
    Create { file: PathBuf },
    Reply { id: String, text: String },
    Adopt { id: String, solution: String },
    Check { id: String, step: usize, undo: bool },
    Deliver { id: String, text: String },
    Feedback { id: String, result: String, note: Option<String>, proof: Option<String> },
    Delete { id: String },
}

pub fn execute_consultation(
    command: &ConsultationCommand,
    consultations: &dyn ConsultationRepository,
    solutions: &dyn SolutionRepository,
    source: &str,
) -> ExitCode;
```

`adopt` 与 `check` 按方案名从 `SolutionRepository` 取验收标准条数；`check` 的 `step` 从 1 开始，`--undo` 取消勾选；写入统一先按完整领域规则校验再整条替换，`reply` / `adopt` / `check` / `deliver` / `feedback` 的状态流转由领域纯函数完成，与 studio 同口径。
