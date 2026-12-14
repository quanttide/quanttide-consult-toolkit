# Go 包 API 参考

## 操作契约

SDK 提供的能力，按是否经 `SolutionRepository` Port 访问数据面分两类。这里的“访问数据面”都经过 Port，库本身不连存储。

| **操作** | **输入** | **输出** | **是否访问数据面** |
|:--|:--|:--|:--|
| Validate | Solution | error | 否 |
| ValidateForCreate | Solution | error | 否 |
| Criteria | Content | []string | 否 |
| ParseTarget | string | Target | 否 |
| Resolve | Target | Solution / error | 是 |
| Create | Solution | Solution / error | 是 |
| Update | ID + Solution | Solution / error | 是 |
| Delete | ID | error | 是 |

## Domain

数据模型、校验与领域规则；字段与校验的正本在 `docs/specification/solutions`，本文只写 Go 侧的表达。

### Solution

方案模型：一个可独立交付的咨询方法单元，六个字段与报文形状同其余语言包。

```go
type Solution struct {
    ID          string `json:"id"`
    Name        string `json:"name"`
    Parent      string `json:"parent,omitempty"`
    Title       string `json:"title"`
    Description string `json:"description"`
    Content     string `json:"content"`
}
```

行为与边界：用结构体字面量构造，不设构造函数与 Builder——字段本身没有需要构造时维持的不变量，校验是独立一步；json 标签就是报文形状（等价 Rust 的 `serde`）：缺字段按零值处理，`Parent` 为空串即“没有父方案”，序列化时省略 `parent`；不负责校验，不负责生成 id。

错误：无。

示例：

```go
solution := quanttide_consult.Solution{
    ID:          "6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f",
    Name:        "software-engineering-collect",
    Parent:      "software-engineering",
    Title:       "需求收集",
    Description: "把散落的诉求收成一份能开工的需求。",
    Content:     "## 反馈\n\n- [ ] 换人能只照原文复述诉求。\n",
}
```

### Validate、ValidateForCreate 与 ValidationError

领域校验：必填、UUID 与子方案命名前缀；失败载体是 `ValidationError`。`Validate` 校验已存在的方案，`ValidateForCreate` 校验新建输入（允许缺失 `ID`，由存储端生成）。

```go
type ValidationError struct {
    Message string
}

func (e *ValidationError) Error() string

func (s Solution) Validate() error

func (s Solution) ValidateForCreate() error
```

行为与边界：`Validate` 检查 `ID` 必填且为 UUID、`Name` / `Title` / `Content` 非空、`Parent` 非空时 `Name` 必须以 `{parent}-` 开头；`ValidateForCreate` 与它共用同一套字段校验，只放宽 `ID`——`ID` 为空视为合法（交给存储端生成），`ID` 非空时同样必须是 UUID；不虚构占位 id。UUID 形状规则（8-4-4-4-12 位十六进制）与 `ParseTarget` 共用同一份实现；失败时返回 `*ValidationError`，成功返回 `nil`；不检查名称唯一性，不访问仓储——唯一性由数据面裁判。

错误：`*ValidationError`，文案与校验规则一一对应：`id is required`、`id must be a UUID`、`name is required`、`title is required`、`content is required`、`name must start with parent + "-"`；`ValidateForCreate` 不产生 `id is required`，`ID` 非空但不是 UUID 时仍报 `id must be a UUID`。

示例：

```go
err := solution.Validate()
if err != nil {
    var invalid *quanttide_consult.ValidationError
    if errors.As(err, &invalid) {
        log.Printf("方案不合规：%s", invalid.Message)
    }
}
```

### Criteria

验收标准提取：从正文“反馈”段的任务列表条目里取原文。

```go
func Criteria(content string) []string

func (s Solution) Criteria() []string
```

行为与边界：只认二级标题 `## 反馈` 所属章节里的 Markdown 任务列表条目（`- [ ] 原文` / `- [x] 原文` / `- [X] 原文`，列表符号支持 `-`、`*`、`+`，允许行首缩进），顺序与正文一致；章节从 `## 反馈` 标题行开始，到下一个同级或更高级标题（`#` 或 `##`）之前结束，`###` 等更深标题及其条目仍属于反馈段；只认标题文本为 `反馈` 的二级标题，`### 反馈` 不算，没有反馈章节时返回空切片；验收标准不单独存字段，所以标准改了原文，按旧原文落下的判定不再计数；不解析别的 Markdown 结构。

错误：无，纯函数。

示例：`solution.Criteria()` 返回 `[]string{"换人能只照原文复述诉求。"}`。

### Domain 与 Version

```go
const Domain = "consulting-management"
const Version = "0.1.1"
```

行为与边界：`Domain` 是 `scripts/contract.sh` 的 `contract_domain` 钉住的领域英文名，改它要五种语言一起改；`Version` 与本包 CHANGELOG 的版本条目对齐，版本各语言独立计版，不进契约。

错误：无。

示例：`quanttide_consult.Domain`。

## Application

操作定义与应用和领域之间的交互：纯逻辑不碰 HTTP、不碰存储，同步调用。Go 侧特有两点：仓储方法带 `context.Context` 传递取消与超时；错误用封口接口（带不可外部实现的方法）模拟 Rust 的枚举，实现方只能回本包定义的错误，`errors.As` 判别具体类型。

### SolutionRepository

方案存取的 Port：库定义、应用实现、库调用，按 DDD 仓储模式模仿一个方案集合，只做存取、不掺业务规则。

```go
type SolutionRepository interface {
    List(ctx context.Context, parent string) ([]Solution, RepositoryError)
    Get(ctx context.Context, id string) (*Solution, RepositoryError)
    Create(ctx context.Context, solution Solution) (Solution, RepositoryError)
    Update(ctx context.Context, id string, solution Solution) (Solution, RepositoryError)
    Delete(ctx context.Context, id string) RepositoryError
}
```

行为与边界：`List` 的查询条件现只有 `parent` 精确过滤，空串表示不过滤；`Get` 按 id 取，不存在回 `(nil, nil)`，其余错误照报，“读不到”不伪装成“没有”；`Create` 的方案 `ID` 可空，缺省由存储端生成；`Update` 是替换语义——不执行字段合并，不执行局部更新，不隐式保留请求中缺失的字段，替换后的对象必须满足完整领域规范，id 以入参为准；`Delete` 只删这一条。`ctx` 只用于取消与超时，实现原样传给下游 I/O，不做业务判断。输入校验由 SDK 的应用操作（`Create` / `Update`）在调用仓储前完成，实现里不要重做一遍，也不要把业务规则写进实现；反过来，`Create` 与 `Update` 必须返回权威数据面写入后的完整对象（含服务端生成的 id、默认字段与规范化结果），实现对该结果负责，SDK 不重复校验。

错误：三种仓储错误见下节；返回类型是封口接口 `RepositoryError`，实现方只能回这三种。

示例：qtconsult 的兼容壳实现本 Port，把请求转给 qtcloud-consult 数据面：

```go
type HTTPSolutionRepository struct { /* 基址、令牌 */ }

func NewHTTPSolutionRepository(baseURL, token string) *HTTPSolutionRepository

// List:   GET /solutions?parent=
// Get:    404 回 (nil, nil)
// Create: POST /solutions，同 id 409 回 &RepositoryRejectedError{Status: 409, Message: "…"}
// Update: PUT /solutions/{id}，替换语义
// Delete: DELETE /solutions/{id}
```

### RepositoryError

仓储 Port 的错误类型：实现方用它报告存取失败，SDK 负责转成 `ApplicationError`。

```go
type RepositoryError interface {
    error
    repositoryError()
}

type RepositoryNotFoundError struct {
    ID string
}

type RepositoryRejectedError struct {
    Status  int
    Message string
}

type RepositoryUnavailableError struct {
    Message string
}
```

行为与边界：`RepositoryNotFoundError` 表示目标不存在，带 id，`Get` 不用它（用 `(nil, nil)`），`Delete` 与 `Update` 用它；`RepositoryRejectedError` 表示仓储端拒绝了一次已通过本地校验的操作，`Status` 是可选的底层诊断信息而非业务语义（0 表示未提供），SDK 不解读状态码、不依赖 HTTP；`RepositoryUnavailableError` 表示连不上或响应读不了。两类失败的语义不与 Domain 的校验重叠：本地校验省一次往返，不是替代仓储端裁判。

封口是公共 API 的稳定契约：实现中遇到 HTTP、网络、JSON 解析等第三方错误，一律转换为三种标准错误之一——不存在转 `RepositoryNotFoundError`，服务端拒绝转 `RepositoryRejectedError`，连不上或响应读不了转 `RepositoryUnavailableError`，不得把第三方错误原样返回。

错误：`Error()` 文案为 `没有方案：<id>`、`服务端回了 <status>：<message>` / `服务端拒绝：<message>`、`连不上服务端：<message>`；由 `ConvertRepositoryError` 转成 `ApplicationError`。

示例：`Create` 撞 id 时仓储端这样报——`&quanttide_consult.RepositoryRejectedError{Status: 409, Message: "id 已存在"}`。

### ApplicationError

Application 层唯一的错误类型：定位失败、名称撞车、仓储透传与领域校验。它是封口接口，四种具体类型由本包构造。

```go
type ApplicationError interface {
    error
    applicationError()
}

type NotFoundError struct {
    Target string
}

type AmbiguousError struct {
    Name  string
    Count int
}

type RepositoryFailure struct {
    Err RepositoryError
}

type ValidationFailure struct {
    Err *ValidationError
}
```

行为与边界：`NotFoundError` 表示定位不到方案，`Target` 是 id 或 name；`AmbiguousError` 只在按 name 定位撞上多条时产生，`Count` 是命中条数；`RepositoryFailure` 包装 `RepositoryRejectedError` / `RepositoryUnavailableError`；`ValidationFailure` 表示进仓储前的领域校验失败。`RepositoryFailure` 与 `ValidationFailure` 实现 `Unwrap()`，`errors.As` 可以继续取出底层错误。传输层映射归应用：HTTP 状态码由 provider 映射，退出码由 Rust CLI 映射，都不进本包。

错误：见“错误与转换”。

示例：名称撞了三条，`errors.As(err, &ambiguous)` 取到 `&AmbiguousError{Name: "devops-engineering", Count: 3}`。

### ConvertRepositoryError

`RepositoryError` 到 `ApplicationError` 的单向转换，是 Rust `From<RepositoryError>` 的 Go 表达。

```go
func ConvertRepositoryError(err RepositoryError) ApplicationError
```

行为与边界：`err` 为 `nil` 回 `nil`；`RepositoryNotFoundError` 直转成 `NotFoundError{Target: ID}`；`RepositoryRejectedError` 与 `RepositoryUnavailableError` 包进 `RepositoryFailure`。转换单向且全量，不反向。

错误：无，返回转换后的 `ApplicationError`。

示例：`ConvertRepositoryError(&RepositoryNotFoundError{ID: "vibe-coding"})` 返回 `&NotFoundError{Target: "vibe-coding"}`。

### Target 与 ParseTarget

应用层的对象定位值对象：表达“用户想通过什么标识找方案”，只做分类、不做查询。

```go
type TargetKind int

const (
    TargetID TargetKind = iota
    TargetName
)

type Target struct {
    Kind  TargetKind
    Value string
}

// ParseTarget 只负责分类：UUID 形状归 TargetID，其余归 TargetName；不查询、不判断存在性。
func ParseTarget(value string) Target
```

行为与边界：UUID 形状规则来自领域规范（8-4-4-4-12 位十六进制），与 `Validate` 共用同一份实现，不引入 uuid 依赖；空串归 `TargetName`；`Target` 是纯数据，不带任何解析副作用。

错误：无。

示例：`ParseTarget("devops-engineering")` 得 `Target{Kind: TargetName, Value: "devops-engineering"}`；`ParseTarget("75439bbd-6949-40b3-955c-c9ded90be30c")` 得 `Target{Kind: TargetID, Value: "75439bbd-6949-40b3-955c-c9ded90be30c"}`。

### Resolve

应用层的定位操作：按 `Target` 查仓储，找到唯一一条方案或给出分类错误。

```go
func Resolve(
    ctx context.Context,
    repository SolutionRepository,
    target Target,
) (Solution, ApplicationError)
```

行为与边界：`TargetID` 走 `repository.Get`，回 `(nil, nil)` 时构造 `NotFoundError{Target: target.Value}`，回仓储错误时经 `ConvertRepositoryError` 透传；`TargetName` 走 `repository.List(ctx, "")`，按 `Name` 精确过滤，零条 `NotFoundError`、一条成功、多条 `AmbiguousError{Name, Count}`。按 name 定位当前走“列全部后在 SDK 内过滤”，是当前版本的简单定位策略，不是永久的数据访问约束；方案规模变大后可再扩展按 name 的查询接口，本期不预埋。依赖仓储取数、不自己访问存储，也不对找到的方案再做校验。

错误：`NotFoundError` 与 `AmbiguousError` 由定位产生，仓储透传错误包在 `RepositoryFailure`。

示例：

```go
solution, err := quanttide_consult.Resolve(ctx, repo, quanttide_consult.ParseTarget("devops-engineering"))
if err != nil {
    var notFound *quanttide_consult.NotFoundError
    if errors.As(err, &notFound) {
        log.Printf("没有方案：%s", notFound.Target)
    }
}
```

### Create

应用层的新建操作：校验新建输入后经仓储写入，返回服务端生成的完整方案。

```go
func Create(
    ctx context.Context,
    repository SolutionRepository,
    solution Solution,
) (Solution, ApplicationError)
```

行为与边界：新建输入走 `ValidateForCreate()`——`ID` 可为空（由存储端生成），`ID` 非空时必须为 UUID，其余字段按完整领域规范校验；校验不过回 `ValidationFailure`，不发请求；校验通过后调 `repository.Create(ctx, solution)`，仓储错误经 `ConvertRepositoryError` 透传；返回仓储返回的完整 `Solution`（带服务端生成的 id），返回值符合权威数据面契约由 Repository 实现负责，SDK 不对返回值再校验，也不自行生成 id。

错误：`ValidationFailure` 与仓储透传（`RepositoryFailure`）。

示例：

```go
created, err := quanttide_consult.Create(ctx, repo, quanttide_consult.Solution{
    Name:    "vibe-coding",
    Title:   "AI 编程",
    Content: "## 方案\n",
})
if err == nil {
    log.Printf("已新建 %s（%s）", created.Name, created.ID)
}
```

### Update

应用层的替换操作：目标 id 是操作目标，替换内容里的 id 不参与定位。

```go
func Update(
    ctx context.Context,
    repository SolutionRepository,
    id string,
    solution Solution,
) (Solution, ApplicationError)
```

行为与边界：SDK 先把 `solution.ID` 覆盖成 `id`（不因入参里的 id 与目标不同而报错），再做完整领域校验；校验不过回 `ValidationFailure`，不发请求；通过后调 `repository.Update(ctx, id, solution)`，仓储错误透传；替换语义为整条替换——不合并字段、不局部更新、不隐式保留缺失字段；返回仓储结果，返回值以权威数据面为准，不重复校验。

错误：`ValidationFailure` 与仓储透传（`RepositoryFailure`）。

示例：

```go
updated, err := quanttide_consult.Update(ctx, repo, id, quanttide_consult.Solution{
    Name:    "vibe-coding",
    Title:   "AI 编程",
    Content: "## 方案\n",
})
```

### Delete

应用层的删除操作：按已解析出的方案 id 删除这一条。

```go
func Delete(
    ctx context.Context,
    repository SolutionRepository,
    id string,
) ApplicationError
```

行为与边界：只删这一条，不校验、不改数据；按 name 删除先用 `Resolve` 拿到 id 再调本函数；仓储错误经 `ConvertRepositoryError` 透传，成功回 `nil`。

错误：`NotFoundError`（仓储的 `RepositoryNotFoundError` 转换而来）与仓储透传（`RepositoryFailure`）。

示例：

```go
existing, err := quanttide_consult.Resolve(ctx, repo, quanttide_consult.ParseTarget("vibe-coding"))
if err == nil {
    err = quanttide_consult.Delete(ctx, repo, existing.ID)
}
```

## 错误与转换

Application 表达错误语义，传输层（HTTP 状态码、CLI 退出码）映射归各应用。本包保证错误类型与文案一致。

| **来源** | **错误** | **`Error()` 文案** | **说明** |
|:--|:--|:--|:--|
| Domain | `ValidationError` | 规则原文，如 `title is required` | 规则与校验一一对应 |
| Application | `NotFoundError` | `没有方案：<target>` | `Resolve` 定位不到，或 `RepositoryNotFoundError` 转入 |
| Application | `AmbiguousError` | `name「<name>」对上 <count> 条方案，改用 id` | 仅按 name 定位时产生 |
| Application | `RepositoryFailure(RepositoryRejectedError)` | `服务端回了 <status>：<message>` / `服务端拒绝：<message>` | status 为 0 时用后一句 |
| Application | `RepositoryFailure(RepositoryUnavailableError)` | `连不上服务端：<message>` | 连不上或响应读不了 |
| Application | `ValidationFailure` | `方案不合规：<原因>` | 进仓储前校验不过 |

转换规则：

| **RepositoryError** | **ApplicationError** |
|:--|:--|
| `RepositoryNotFoundError` | `NotFoundError{Target: ID}` |
| `RepositoryRejectedError` | `RepositoryFailure{Err: 原错误}` |
| `RepositoryUnavailableError` | `RepositoryFailure{Err: 原错误}` |
