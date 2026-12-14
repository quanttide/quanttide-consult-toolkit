# Python 包 API 参考

`quanttide-consult` 是咨询管理标准库的 Python 包，也是 Solution Management SDK。公共 API 按依赖方向分两块：Domain 与 Application；条目挂在包入口 `quanttide_consult`，全同步调用，不引 async。领域模型与校验的正本在 `docs/specification/solutions`，本文只写 Python 侧的表达。

## 操作契约

SDK 提供的能力，按是否经 `SolutionRepository` Port 访问数据面分两类。这里的“访问数据面”都经过 Port，库本身不连存储。失败用异常表达：Domain 抛 `ValidationError`，Application 抛 `ApplicationError` 子类，仓储实现抛 `RepositoryError` 子类。

| **操作** | **输入** | **输出** | **是否访问数据面** |
|:--|:--|:--|:--|
| Validate | Solution | None | 否 |
| ValidateForCreate | Solution | None | 否 |
| Criteria | str | list[str] | 否 |
| ParseTarget | str | Target | 否 |
| Resolve | Target | Solution | 是 |
| Create | Solution | Solution | 是 |
| Update | ID + Solution | Solution | 是 |
| Delete | ID | None | 是 |

## Domain

数据模型、校验与领域规则；纯逻辑，不碰仓储，失败载体是 `ValidationError`。

### Solution

方案模型：一个可独立交付的咨询方法单元，六个字段与报文形状同其余语言包。

```python
@dataclass(frozen=True)
class Solution:
    id: str
    name: str
    title: str
    description: str
    content: str
    parent: str | None = None

    @classmethod
    def from_dict(cls, row: Mapping[str, object]) -> Solution: ...

    def to_dict(self) -> dict[str, str]: ...
```

行为与边界：用 dataclass 构造，`frozen=True` 不可变，不设构造函数与 Builder——字段本身没有需要构造时维持的不变量，校验是独立一步；字段名就是报文形状，`from_dict` 吃 `json.loads` 的结果：缺字段按空串处理，`parent` 为 `None` 或空串都归 `None`；`to_dict` 省略为 `None` 的 `parent`；`content` 是 Markdown 正文，按困境、原因、处方、反馈四段组织；`description` 构造时必填、允许空串；不负责校验，不负责生成 id。

错误：无。

示例：

```python
solution = Solution(
    id="6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f",
    name="software-engineering-collect",
    parent="software-engineering",
    title="需求收集",
    description="把散落的诉求收成一份能开工的需求。",
    content="## 反馈\n\n- [ ] 换人能只照原文复述诉求。\n",
)

payload = solution.to_dict()
```

### Validate、ValidateForCreate 与 ValidationError

领域校验：必填、UUID 与子方案命名前缀；失败载体是 `ValidationError`（`ValueError` 的子类，既有按 `ValueError` 捕获的调用方不受影响）。`validate` 校验已存在的方案，`validate_for_create` 校验新建输入（允许缺失 `id`，由存储端生成）。

```python
class ValidationError(ValueError):
    """领域校验失败：原因文案与校验规则一一对应。"""


class Solution:
    @property
    def is_valid(self) -> bool: ...

    def validate(self) -> None: ...

    def validate_for_create(self) -> None: ...
```

行为与边界：`validate` 检查 `id` 必填且为 UUID、`name` / `title` / `content` 非空、`parent` 非空时 `name` 必须以 `{parent}-` 开头；`validate_for_create` 与它共用同一套字段校验，只放宽 `id`——`id` 为空串视为合法（交给存储端生成），`id` 非空时同样必须是 UUID；不虚构占位 id。`description` 构造时必填、允许空串，不参与非空校验。UUID 形状规则（8-4-4-4-12 位十六进制）与 `parse_target` 共用同一份实现，不引入 uuid 依赖；通过返回 `None`，失败抛第一条违规规则的 `ValidationError`；`is_valid` 等价于 `validate()` 不抛出，返回 `bool`；不检查名称唯一性，不访问仓储——唯一性由数据面裁判。

错误：`ValidationError`，`str(error)` 与校验规则一一对应：`id is required`、`id must be a UUID`、`name is required`、`title is required`、`content is required`、`name must start with parent + "-"`；`validate_for_create` 不产生 `id is required`，`id` 非空但不是 UUID 时仍报 `id must be a UUID`。

示例：

```python
try:
    solution.validate()
except ValidationError as error:
    print(f"方案不合规：{error}")
```

### Criteria

验收标准提取：从正文“反馈”段的任务列表条目里取原文。

```python
def criteria_of(content: str) -> list[str]: ...


class Solution:
    @property
    def criteria(self) -> list[str]: ...
```

行为与边界：只认二级标题 `## 反馈` 所属章节里的 Markdown 任务列表条目（`- [ ] 原文` / `- [x] 原文` / `- [X] 原文`，列表符号支持 `-`、`*`、`+`，允许行首缩进，缩进的子列表条目照常提取），顺序与正文一致；章节从 `## 反馈` 标题行开始，到下一个同级或更高级标题（`#` 或 `##`）之前结束，`###` 等更深标题及其条目仍属于反馈段；只认标题文本为 `反馈` 的二级标题，`### 反馈` 不算，标题按行首 `#` 数与空白后的整段文本判定，不处理尾随 `#` 等 ATX 扩展，没有反馈章节时返回空列表；验收标准不单独存字段，所以标准改了原文，按旧原文落下的判定不再计数；按行级匹配，不做完整 Markdown 解析——不识别围栏代码块与行内代码（其中的任务列表行按普通行处理），续行不并入上一条，`- [ ]` 后没有内容的条目不提取；章节边界是本契约的一部分，各语言实现须一致。

错误：无，纯函数。

示例：

```python
content = """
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
"""

assert criteria_of(content) == ["第一条", "子列表", "第二条", "第三条"]
```

### DOMAIN 与 __version__

```python
DOMAIN = "consulting-management"
__version__ = "0.1.0-alpha.1"
```

行为与边界：`DOMAIN` 是 `scripts/contract.sh` 的 `contract_domain` 钉住的领域英文名，改它要五种语言一起改；`__version__` 与 `pyproject.toml` 的 `version` 对齐，版本各语言独立计版，不进契约。

错误：无。

示例：`from quanttide_consult import DOMAIN, __version__`。

## Application

操作定义与应用和领域之间的交互：纯逻辑不碰 HTTP、不碰存储，全同步调用。Python 侧按语言习惯表达四点：Port 用 `typing.Protocol` 定义，实现方不强制继承；仓储方法与应用操作失败一律抛异常，仓储实现抛 `RepositoryError` 子类，SDK 转成 `ApplicationError` 子类；`delete` 不是保留字，应用操作直接导出 `delete`；库不设 `context` 参数，取消与超时由仓储实现按各自客户端处理。

### SolutionRepository

方案存取的 Port：库定义、应用实现、库调用，按 DDD 仓储模式模仿一个方案集合，只做存取、不掺业务规则。

```python
class SolutionRepository(Protocol):
    def list(self, parent: str | None = None) -> list[Solution]: ...
    def get(self, id: str) -> Solution | None: ...
    def create(self, solution: Solution) -> Solution: ...
    def update(self, id: str, solution: Solution) -> Solution: ...
    def delete(self, id: str) -> None: ...
```

行为与边界：`list` 的查询条件现只有 `parent` 精确过滤，`None` 或空串表示不过滤；`get` 按 id 取，不存在返回 `None`，其余错误照抛，“读不到”不伪装成“没有”；`create` 的方案 `id` 可空（空串），缺省由存储端生成；`update` 是替换语义——不执行字段合并，不执行局部更新，不隐式保留请求中缺失的字段，替换后的对象必须满足完整领域规范，id 以入参为准；`delete` 只删这一条。输入校验由 SDK 的应用操作（`create` / `update`）在调用仓储前完成，实现里不要重做一遍，也不要把业务规则写进实现；反过来，`create` 与 `update` 必须返回权威数据面写入后的完整对象（含服务端生成的 id、默认字段与规范化结果），实现对该结果负责，SDK 不重复校验。

错误：三种仓储错误见下节；`get` 用返回 `None` 表达不存在，不用 `RepositoryNotFoundError`；实现中遇到可识别的 HTTP、网络、JSON 解析等底层错误，一律转换为三种标准错误之一后抛出，不得把可识别的底层错误原样抛出；非 `RepositoryError` 的未知异常由 SDK 原样透传。

示例：HTTP 仓储实现本 Port，把请求转给数据面：

```python
class HTTPSolutionRepository:
    def __init__(self, base_url: str, token: str | None = None) -> None: ...

    # list:   GET /solutions?parent=
    # get:    404 返回 None
    # create: POST /solutions，同 id 409 抛 RepositoryRejectedError("id 已存在", status=409)
    # update: PUT /solutions/{id}，替换语义
    # delete: DELETE /solutions/{id}
```

### RepositoryError

仓储 Port 的错误类型：实现方用它报告存取失败，SDK 负责转成 `ApplicationError`。

```python
class RepositoryError(Exception): ...


class RepositoryNotFoundError(RepositoryError):
    id: str

    def __init__(self, id: str) -> None: ...


class RepositoryRejectedError(RepositoryError):
    message: str
    status: int | None

    def __init__(self, message: str, status: int | None = None) -> None: ...


class RepositoryUnavailableError(RepositoryError):
    message: str

    def __init__(self, message: str) -> None: ...
```

行为与边界：`RepositoryNotFoundError` 表示目标不存在，带 id，`get` 不用它（返回 `None`），`delete` 与 `update` 用它；`RepositoryRejectedError` 表示数据面明确返回了一个非成功响应，且该响应不属于资源不存在或服务不可用，`status` 是可选的底层诊断信息而非业务语义（`None` 表示未提供），SDK 不解读状态码、不依赖 HTTP；`RepositoryUnavailableError` 表示连不上或响应读不了。两类失败的语义不与 Domain 的校验重叠：本地校验省一次往返，不是替代仓储端裁判。

公共契约约定实现方只回这三种仓储错误：实现中遇到可识别的 HTTP、网络、JSON 解析等底层错误，一律转换为三种标准错误之一——不存在转 `RepositoryNotFoundError`，其余非成功响应转 `RepositoryRejectedError`，连不上或响应读不了转 `RepositoryUnavailableError`，不得把可识别的底层错误原样抛出。SDK 只对这三种仓储错误做转换；仓储实现若仍抛出其他未知异常（非 `RepositoryError`），SDK 原样透传，不猜、不改写成业务错误。

错误：`str(error)` 文案为 `没有方案：<id>`、`服务端回了 <status>：<message>` / `服务端拒绝：<message>`、`连不上服务端：<message>`；由 `to_application_error` 转成 `ApplicationError`。

示例：`create` 撞 id 时仓储端这样拒绝——`raise RepositoryRejectedError("id 已存在", status=409)`。

### ApplicationError

Application 层唯一的错误类型：定位失败、名称撞车、仓储透传与领域校验；SDK 自身产生的应用层失败都归入这里，非 `RepositoryError` 的未知异常原样透传。四个具体子类由本包构造。

```python
class ApplicationError(Exception): ...


class NotFoundError(ApplicationError):
    target: str

    def __init__(self, target: str) -> None: ...


class AmbiguousError(ApplicationError):
    name: str
    count: int

    def __init__(self, name: str, count: int) -> None: ...


class RepositoryFailure(ApplicationError):
    repository_error: RepositoryError

    def __init__(self, repository_error: RepositoryError) -> None: ...


class ValidationFailure(ApplicationError):
    validation_error: ValidationError

    def __init__(self, validation_error: ValidationError) -> None: ...
```

行为与边界：`NotFoundError` 表示定位不到方案，`target` 是 id 或 name；`AmbiguousError` 只在按 name 定位撞上多条时产生，`name` 是撞车的方案名，`count` 是命中条数；`RepositoryFailure` 包装 `RepositoryRejectedError` / `RepositoryUnavailableError`，`str(error)` 沿用底层仓储错误的文案；`ValidationFailure` 表示进仓储前的领域校验失败，`str(error)` 为 `方案不合规：<原因>`。类型判别用 `except` / `isinstance`；传输层映射归应用：HTTP 状态码由 provider 映射，退出码由 CLI 映射，都不进本包。

错误：见“错误与转换”。

示例：名称撞了三条，`except AmbiguousError as error` 取到 `error.name == "devops-engineering"`、`error.count == 3`。

### to_application_error

`RepositoryError` 到 `ApplicationError` 的单向转换，是 Rust `From<RepositoryError>` 与 Go `ConvertRepositoryError` 的 Python 表达。

```python
def to_application_error(error: RepositoryError) -> ApplicationError: ...
```

行为与边界：`RepositoryNotFoundError` 直转成 `NotFoundError(target = id)`；`RepositoryRejectedError` 与 `RepositoryUnavailableError` 包进 `RepositoryFailure`；转换单向且全量，不反向；不会返回 `AmbiguousError` 或 `ValidationFailure`。

错误：无，返回转换后的 `ApplicationError`。

示例：`to_application_error(RepositoryNotFoundError("vibe-coding"))` 返回 `NotFoundError`，`target` 为 `"vibe-coding"`。

### Target 与 parse_target

应用层的对象定位值对象：表达“用户想通过什么标识找方案”，只做分类、不做查询。

```python
@dataclass(frozen=True)
class Target:
    kind: Literal["id", "name"]
    value: str


def parse_target(value: str) -> Target: ...
```

行为与边界：UUID 形状规则来自领域规范（8-4-4-4-12 位十六进制），与 `validate` 共用同一份实现，不引入 uuid 依赖；空串归 `"name"`；`Target` 是纯数据值对象，不带任何解析副作用，也不是领域实体。

错误：无。

示例：`parse_target("devops-engineering")` 得 `Target(kind="name", value="devops-engineering")`；`parse_target("75439bbd-6949-40b3-955c-c9ded90be30c")` 得 `Target(kind="id", value="75439bbd-6949-40b3-955c-c9ded90be30c")`。

### resolve

应用层的定位操作：按 `Target` 查仓储，找到唯一一条方案或抛出分类错误。

```python
def resolve(repository: SolutionRepository, target: Target) -> Solution: ...
```

行为与边界：`kind == "id"` 走 `repository.get(target.value)`，得到 `None` 时抛 `NotFoundError(target.value)`，仓储错误经 `to_application_error` 转换；`kind == "name"` 走 `repository.list()`，按 `name` 精确过滤，零条 `NotFoundError`、一条返回该方案、多条 `AmbiguousError(name, count)`。按 name 定位当前走“列全部后在 SDK 内过滤”，是当前版本的简单定位策略，不是永久的数据访问约束；方案规模变大后可再扩展按 name 的查询接口，本期不预埋。依赖仓储取数、不自己访问存储，也不对找到的方案再做校验。

错误：`NotFoundError` 与 `AmbiguousError` 由定位产生，仓储透传错误包在 `RepositoryFailure`。

示例：

```python
solution = resolve(repo, parse_target("devops-engineering"))
```

### create

应用层的新建操作：校验新建输入后经仓储写入，返回服务端生成的完整方案。

```python
def create(repository: SolutionRepository, solution: Solution) -> Solution: ...
```

行为与边界：新建输入走 `validate_for_create`——`id` 可为空串（由存储端生成），`id` 非空时必须为 UUID，其余字段按完整领域规范校验；`Solution` 在 `create` 场景允许空 `id` 是应用层输入约定，不代表完整持久化领域对象允许空 `id`；校验不过抛 `ValidationFailure`，不发请求；校验通过后调 `repository.create(solution)`，仓储错误经 `to_application_error` 转换；返回仓储返回的完整 `Solution`（带服务端生成的 id），返回值符合权威数据面契约由 Repository 实现负责，SDK 不对返回值再校验，也不自行生成 id。

错误：`ValidationFailure` 与仓储透传（`RepositoryFailure`）。

示例：

```python
created = create(
    repo,
    Solution(
        id="",
        name="vibe-coding",
        title="AI 编程",
        description="",
        content="## 方案\n",
    ),
)
print(f"已新建 {created.name}（{created.id}）")
```

### update

应用层的替换操作：目标 id 是操作目标，替换内容里的 id 不参与定位。

```python
def update(repository: SolutionRepository, id: str, solution: Solution) -> Solution: ...
```

行为与边界：SDK 先以目标 `id` 覆盖输入的 `id`（不因入参里的 id 与目标不同而报错，也不修改调用方传入的 frozen 实例，内部复制字段构造副本，不引入额外依赖），再按 `validate` 做完整领域校验；校验不过抛 `ValidationFailure`，不发请求；通过后调 `repository.update(id, filled)`，仓储错误透传；替换语义为整条替换——不合并字段、不局部更新、不隐式保留缺失字段；返回仓储结果，返回值以权威数据面为准，不重复校验。

错误：`ValidationFailure` 与仓储透传（`RepositoryFailure`）。

示例：

```python
updated = update(
    repo,
    "devops-engineering",
    Solution(
        id="",
        name="devops-engineering",
        title="DevOps 工程",
        description="从规划到监控的工程全流程规范。",
        content="## 方案\n",
    ),
)
```

### delete

应用层的删除操作：按已解析出的方案 id 删除这一条。

```python
def delete(repository: SolutionRepository, id: str) -> None: ...
```

行为与边界：只删这一条，不校验、不改数据；按 name 删除先用 `resolve` 拿到 id 再调本函数；仓储错误经 `to_application_error` 转换，成功返回 `None`。

错误：`NotFoundError`（仓储的 `RepositoryNotFoundError` 转换而来）与仓储透传（`RepositoryFailure`）。

示例：

```python
existing = resolve(repo, parse_target("vibe-coding"))
delete(repo, existing.id)
```

## 错误与转换

Application 表达错误语义，传输层（HTTP 状态码、CLI 退出码）映射归各应用。本包保证错误类型与文案一致。

| **来源** | **错误** | **`str(error)` 文案** | **说明** |
|:--|:--|:--|:--|
| Domain | `ValidationError` | 规则原文，如 `title is required` | 规则与校验一一对应 |
| Application | `NotFoundError` | `没有方案：<target>` | `resolve` 定位不到，或 `RepositoryNotFoundError` 转入 |
| Application | `AmbiguousError` | `name「<name>」对上 <count> 条方案，改用 id` | 仅按 name 定位时产生 |
| Application | `RepositoryFailure(RepositoryRejectedError)` | `服务端回了 <status>：<message>` / `服务端拒绝：<message>` | status 为 `None` 时用后一句 |
| Application | `RepositoryFailure(RepositoryUnavailableError)` | `连不上服务端：<message>` | 连不上或响应读不了 |
| Application | `ValidationFailure` | `方案不合规：<原因>` | 进仓储前校验不过 |

转换规则：

| **RepositoryError** | **ApplicationError** |
|:--|:--|
| `RepositoryNotFoundError` | `NotFoundError(target = ID)` |
| `RepositoryRejectedError` | `RepositoryFailure(repository_error = 原错误)` |
| `RepositoryUnavailableError` | `RepositoryFailure(repository_error = 原错误)` |
