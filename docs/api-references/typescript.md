# TypeScript 包 API 参考

`quanttide-consult` 是咨询管理标准库的 TypeScript 包，也是 Solution Management SDK。公共 API 按依赖方向分两块：Domain 与 Application；纯逻辑同步，访问数据面的操作返回 `Promise`。条目挂在包入口，领域模型与校验的正本在 `docs/specification/solutions`，本文只写 TypeScript 侧的表达。

## 操作契约

SDK 提供的能力，按是否经 `SolutionRepository` Port 访问数据面分两类。这里的“访问数据面”都经过 Port，库本身不连存储。

| **操作** | **输入** | **输出** | **是否访问数据面** |
|:--|:--|:--|:--|
| Validate | unknown | ValidationError \| null | 否 |
| ValidateForCreate | unknown | ValidationError \| null | 否 |
| Criteria | Content | string[] | 否 |
| ParseTarget | string | Target | 否 |
| Resolve | Target | `Promise<Solution>` | 是 |
| Create | SolutionInput | `Promise<Solution>` | 是 |
| Update | ID + SolutionInput | `Promise<Solution>` | 是 |
| Delete | ID | `Promise<void>` | 是 |

## Domain

数据模型、校验与领域规则；纯函数，不碰仓储，不抛异常表达预期内的校验结果。

### Solution 与 SolutionInput

方案模型：一个可独立交付的咨询方法单元，六个字段与报文形状同其余语言包。

```ts
export interface Solution {
  /** 全局唯一标识，UUID */
  id: string;
  /** 本方案唯一标识：顶层用目录名，子方案用 `{parent}-{child}` */
  name: string;
  /** 父方案；顶层方案省略 */
  parent?: string;
  /** 方案标题 */
  title: string;
  /** 一句话摘要 */
  description: string;
  /** 正文：Markdown，按困境、原因、处方、反馈四段组织 */
  content: string;
}

/** 新建与替换的输入：除 id 外同 Solution；id 可省 */
export type SolutionInput = Omit<Solution, "id"> & { id?: string };
```

行为与边界：用对象字面量构造，不设类、构造函数与 Builder——字段本身没有需要构造时维持的不变量，校验是独立一步；字段名就是报文形状，直接走原生 `JSON.stringify` / `JSON.parse`；`parent` 的规范表达是缺省（`undefined`）或不下发该字段，序列化时省略，`parent: ""` 是兼容表达，与缺省同义，均表示“没有父方案”，不做自动规范化；不负责校验，不负责生成 id。

错误：无。

示例：

```ts
const solution: Solution = {
  id: "6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f",
  name: "software-engineering-collect",
  parent: "software-engineering",
  title: "需求收集",
  description: "把散落的诉求收成一份能开工的需求。",
  content: "## 反馈\n\n- [ ] 换人能只照原文复述诉求。\n",
};
```

### Validate、ValidateForCreate 与 ValidationError

领域校验：必填、UUID 与子方案命名前缀；返回 `ValidationError | null`，规则与 Go / Rust 同口径。`validate` 校验已存在的方案，`validateForCreate` 校验新建输入（允许缺失 `id`，由存储端生成）。

```ts
export class ValidationError extends Error {
  constructor(message: string);
}

export function validate(value: unknown): ValidationError | null;
export function validateForCreate(value: unknown): ValidationError | null;
```

行为与边界：`validate` 检查 `id` 必填且为 UUID、`name` / `title` / `content` 非空、`description` 为字符串（允许空串）、`parent` 非空时 `name` 以 `{parent}-` 开头；`validateForCreate` 与它共用同一套字段校验，只放宽 `id`——`id` 缺省、`undefined` 或空串视为合法（交给存储端生成），非空时同样必须是 UUID；不虚构占位 id。`value` 接受 `unknown`（JSON 解析结果可直接传入）；UUID 形状规则（8-4-4-4-12 位十六进制）与 `parseTarget` 共用同一份实现，不引入 uuid 依赖；通过返回 `null`，失败返回第一条违规规则的 `ValidationError`；不检查名称唯一性，不访问仓储——唯一性由数据面裁判。

错误：`ValidationError`，`name` 固定为 `"ValidationError"`，`message` 与校验规则一一对应：`id is required`、`id must be a UUID`、`name is required`、`title is required`、`description is required`、`content is required`、`name must start with parent + "-"`；`validateForCreate` 不产生 `id is required`，`id` 非空但不是 UUID 时仍报 `id must be a UUID`。

示例：

```ts
const invalid = validate(solution);
if (invalid) {
  console.error(`方案不合规：${invalid.message}`);
}
```

### isSolution

类型守卫：现有 Domain 校验的布尔入口，等价于 `validate(value) === null`。

```ts
export function isSolution(value: unknown): value is Solution;
```

行为与边界：校验规则、字段判定与 `validate` 完全同一份；通过时把 `unknown` 收窄为 `Solution`；不返回原因——要拿失败原因用 `validate`。

错误：无，返回布尔值。

示例：

```ts
if (isSolution(payload)) {
  console.log(payload.name);
}
```

### Criteria

验收标准提取：从正文“反馈”段的任务列表条目里取原文。

```ts
export function criteriaOf(content: string): string[];
```

行为与边界：只认二级标题 `## 反馈` 所属章节里的 Markdown 任务列表条目（`- [ ] 原文` / `- [x] 原文` / `- [X] 原文`，列表符号支持 `-`、`*`、`+`，允许行首缩进），顺序与正文一致；章节从 `## 反馈` 标题行开始，到下一个同级或更高级标题（`#` 或 `##`）之前结束，`###` 等更深标题及其条目仍属于反馈段；只认标题文本为 `反馈` 的二级标题，`### 反馈` 不算，没有反馈章节时返回空数组；验收标准不单独存字段，所以标准改了原文，按旧原文落下的判定不再计数；不解析别的 Markdown 结构；领域语义与其余语言包的 `Criteria` / `criteria` 相同，命名沿用 TypeScript 包的既有导出，章节边界是本契约的一部分，各语言实现须一致。

错误：无，纯函数。

示例：`criteriaOf(solution.content)` 返回 `["换人能只照原文复述诉求。"]`。

### Domain 与 Version

```ts
export const DOMAIN = "consulting-management";
export const VERSION: string;
```

行为与边界：`DOMAIN` 是 `scripts/contract.sh` 的 `contract_domain` 钉住的领域英文名，改它要五种语言一起改；`VERSION` 与 `package.json` 的 `version` 对齐，版本各语言独立计版，不进契约。

错误：无。

示例：`import { DOMAIN, VERSION } from "quanttide-consult"`。

## Application

操作定义与应用和领域之间的交互：纯逻辑不碰 HTTP、不碰存储。TypeScript 侧按语言习惯表达三点：访问数据面的操作返回 `Promise`（仓储实现天然是异步 HTTP 客户端）；错误用 `Error` 子类加抽象基类，`instanceof` 判别具体类型，错误按归一化契约管理——SDK 自身产生的失败一律是本包定义的错误类型，仓储实现可识别的底层异常必须转换为 `RepositoryError`，SDK 把 `RepositoryError` 转换为 `ApplicationError`，非 `RepositoryError` 的未知异常原样透传；`delete` 是 JavaScript 保留字，应用操作导出名为 `deleteSolution`，仓储接口的方法名仍叫 `delete`。库不设 `context` 参数，取消与超时由仓储实现按各自客户端处理，库只依赖 Promise 的完成与拒绝。

### SolutionRepository

方案存取的 Port：库定义、应用实现、库调用，按 DDD 仓储模式模仿一个方案集合，只做存取、不掺业务规则。

```ts
export interface SolutionRepository {
  list(parent?: string): Promise<Solution[]>;
  get(id: string): Promise<Solution | null>;
  create(solution: SolutionInput): Promise<Solution>;
  update(id: string, solution: SolutionInput): Promise<Solution>;
  delete(id: string): Promise<void>;
}
```

行为与边界：`list` 的查询条件现只有 `parent` 精确过滤，省略或空串表示不过滤；`get` 按 id 取，不存在 resolve `null`，其余错误照报，“读不到”不伪装成“没有”；`create` 的方案 `id` 可空，缺省由存储端生成；`update` 是替换语义——不执行字段合并，不执行局部更新，不隐式保留请求中缺失的字段，替换后的对象必须满足完整领域规范，id 以入参为准；`delete` 只删这一条。输入校验由 SDK 的应用操作（`create` / `update`）在调用仓储前完成，实现里不要重做一遍，也不要把业务规则写进实现；`create` 与 `update` 必须返回权威数据面写入后的完整对象（含服务端生成的 id、默认字段与规范化结果），该对象须满足 `Solution` 的结构契约（字段齐备、类型正确，`id` 为服务端落库的非空 UUID），实现对该结果负责，SDK 不重复校验。

错误：三种仓储错误见下节；实现应把可识别的 HTTP、网络、JSON 解析等底层异常先转换为 `RepositoryError` 子类再 reject，不得把可识别的底层异常原样 reject；非 `RepositoryError` 的未知异常由 SDK 原样透传。

示例：qtcloud-consult 的 HTTP 客户端实现本 Port，把请求转给数据面：

```ts
export class HttpSolutionRepository implements SolutionRepository {
  constructor(base: string, token?: string);

  // list:   GET /solutions?parent=
  // get:    404 返回 null
  // create: POST /solutions，同 id 409 reject new RepositoryRejectedError(...)
  // update: PUT /solutions/{id}，替换语义
  // delete: DELETE /solutions/{id}
}
```

### RepositoryError

仓储 Port 的错误类型：实现方用它报告存取失败，SDK 负责转成 `ApplicationError`。

```ts
export abstract class RepositoryError extends Error {}

export class RepositoryNotFoundError extends RepositoryError {
  readonly id: string;
  constructor(id: string);
}

export class RepositoryRejectedError extends RepositoryError {
  readonly status?: number;
  constructor(message: string, status?: number);
}

export class RepositoryUnavailableError extends RepositoryError {
  constructor(message: string);
}
```

行为与边界：`RepositoryNotFoundError` 表示目标不存在，带 id，`get` 不用它（resolve `null`），`delete` 与 `update` 用它；`RepositoryRejectedError` 表示仓储端拒绝了一次已通过本地校验的操作，`status` 是可选的底层诊断信息而非业务语义（缺省表示未提供），SDK 不解读状态码、不依赖 HTTP；`RepositoryUnavailableError` 表示连不上或响应读不了。两类失败的语义不与 Domain 的校验重叠：本地校验省一次往返，不是替代仓储端裁判。

封口是公共 API 的稳定契约：实现中遇到可识别的 HTTP、网络、JSON 解析等底层错误，一律转换为三种标准错误之一——不存在转 `RepositoryNotFoundError`，服务端拒绝转 `RepositoryRejectedError`，连不上或响应读不了转 `RepositoryUnavailableError`，不得把可识别的底层错误原样 reject。SDK 只对这三种仓储错误做转换；仓储实现若仍抛出其他未知异常（非 `RepositoryError`），SDK 原样透传，不猜、不改写成业务错误，也不宣称它属于本包错误类型。

错误：`name` 固定为对应类名（`RepositoryNotFoundError`、`RepositoryRejectedError`、`RepositoryUnavailableError`），`message` 文案为 `没有方案：<id>`、`服务端回了 <status>：<message>` / `服务端拒绝：<message>`、`连不上服务端：<message>`；由 `toApplicationError` 转成 `ApplicationError`。

示例：`create` 撞 id 时仓储端这样拒绝——`new RepositoryRejectedError("id 已存在", 409)`。

### ApplicationError

Application 层唯一的错误类型：定位失败、名称撞车、仓储透传与领域校验；SDK 自身产生的应用层失败都归入这里，非 `RepositoryError` 的未知异常原样透传。它有一个抽象基类，四个具体子类由本包构造。

```ts
export abstract class ApplicationError extends Error {}

export class NotFoundError extends ApplicationError {
  readonly target: string;
  constructor(target: string);
}

export class AmbiguousError extends ApplicationError {
  readonly solutionName: string;
  readonly count: number;
  constructor(solutionName: string, count: number);
}

export class RepositoryFailure extends ApplicationError {
  readonly repositoryError: RepositoryError;
  constructor(repositoryError: RepositoryError);
}

export class ValidationFailure extends ApplicationError {
  readonly validationError: ValidationError;
  constructor(validationError: ValidationError);
}
```

行为与边界：`NotFoundError` 表示定位不到方案，`target` 是 id 或 name；`AmbiguousError` 只在按 name 定位撞上多条时产生，`solutionName` 是撞车的方案名，`count` 是命中条数——`name` 继承自 `Error`，固定为类名，不承载业务字段；`RepositoryFailure` 包装 `RepositoryRejectedError` / `RepositoryUnavailableError`，`message` 沿用底层仓储错误的文案；`ValidationFailure` 表示进仓储前的领域校验失败，`message` 为 `方案不合规：<原因>`。所有错误类构造时都把 `name` 设为类名（如 `"NotFoundError"`、`"AmbiguousError"`），类型判别以 `instanceof` 为主、`name` 供日志与序列化识别类型；传输层映射归应用：HTTP 状态码由 provider 映射，退出码由 CLI 映射，都不进本包。

错误：见“错误与转换”。

示例：名称撞了三条，`catch` 里 `if (error instanceof AmbiguousError)` 取到 `solutionName === "devops-engineering"`、`count === 3`。

### toApplicationError

`RepositoryError` 到 `ApplicationError` 的单向转换，是 Rust `From<RepositoryError>` 与 Go `ConvertRepositoryError` 的 TypeScript 表达。

```ts
export function toApplicationError(error: RepositoryError): ApplicationError;
```

行为与边界：`RepositoryNotFoundError` 直转成 `NotFoundError(target = id)`；`RepositoryRejectedError` 与 `RepositoryUnavailableError` 包进 `RepositoryFailure`；转换单向且全量，不反向；不会返回 `AmbiguousError` 或 `ValidationFailure`。

错误：无，返回转换后的 `ApplicationError`。

示例：`toApplicationError(new RepositoryNotFoundError("vibe-coding"))` 返回 `NotFoundError`，`target` 为 `"vibe-coding"`。

### Target 与 parseTarget

应用层的对象定位值对象：表达“用户想通过什么标识找方案”，只做分类、不做查询。

```ts
export type Target =
  | { kind: "id"; value: string }
  | { kind: "name"; value: string };

/** 只负责分类：UUID 形状归 "id"，其余归 "name"；不查询、不判断存在性。 */
export function parseTarget(value: string): Target;
```

行为与边界：UUID 形状规则来自领域规范（8-4-4-4-12 位十六进制），与 `validate` 共用同一份实现，不引入 uuid 依赖；空串归 `name`；`Target` 是纯数据值对象，不带任何解析副作用，也不是领域实体。

错误：无。

示例：`parseTarget("devops-engineering")` 得 `{ kind: "name", value: "devops-engineering" }`；`parseTarget("75439bbd-6949-40b3-955c-c9ded90be30c")` 得 `{ kind: "id", value: "75439bbd-6949-40b3-955c-c9ded90be30c" }`。

### Resolve

应用层的定位操作：按 `Target` 查仓储，找到唯一一条方案或 reject 分类错误。

```ts
export function resolve(
  repository: SolutionRepository,
  target: Target,
): Promise<Solution>;
```

行为与边界：`kind: "id"` 走 `repository.get(target.value)`，得到 `null` 时 reject `NotFoundError(target.value)`，仓储错误经 `toApplicationError` 转换；`kind: "name"` 走 `repository.list()`，按 `name` 精确过滤，零条 `NotFoundError`、一条 resolve 该方案、多条 `AmbiguousError(solutionName, count)`。按 name 定位当前走“列全部后在 SDK 内过滤”，是当前版本的简单定位策略，不是永久的数据访问约束；方案规模变大后可再扩展按 name 的查询接口，本期不预埋。依赖仓储取数、不自己访问存储，也不对找到的方案再做校验。

错误：reject `NotFoundError` 与 `AmbiguousError` 由定位产生，仓储透传错误包在 `RepositoryFailure`。

示例：

```ts
const solution = await resolve(repo, parseTarget("devops-engineering"));
```

### Create

应用层的新建操作：校验新建输入后经仓储写入，resolve 服务端生成的完整方案。

```ts
export function create(
  repository: SolutionRepository,
  solution: SolutionInput,
): Promise<Solution>;
```

行为与边界：新建输入走 `validateForCreate`——`id` 可省（由存储端生成），`id` 非空时必须为 UUID，其余字段按完整领域规范校验；校验不过 reject `ValidationFailure`，不发请求；校验通过后调 `repository.create(solution)`，仓储错误经 `toApplicationError` 转换；resolve 仓储返回的完整 `Solution`（带服务端生成的 id），返回值符合权威数据面契约由 Repository 实现负责，SDK 不对返回值再校验，也不自行生成 id。

错误：`ValidationFailure` 与仓储透传（`RepositoryFailure`）。

示例：

```ts
const created = await create(repo, {
  name: "vibe-coding",
  title: "AI 编程",
  description: "",
  content: "## 方案\n",
});
console.log(`已新建 ${created.name}（${created.id}）`);
```

### Update

应用层的替换操作：目标 id 是操作目标，替换内容里的 id 不参与定位。

```ts
export function update(
  repository: SolutionRepository,
  id: string,
  solution: SolutionInput,
): Promise<Solution>;
```

行为与边界：SDK 先把输入的 `id` 覆盖成目标 `id`（不因入参里的 id 与目标不同而报错，也不修改调用方传入的对象），再按 `validate` 做完整领域校验；校验不过 reject `ValidationFailure`，不发请求；通过后调 `repository.update(id, filled)`，仓储错误透传；替换语义为整条替换——不合并字段、不局部更新、不隐式保留缺失字段；resolve 仓储结果，返回值以权威数据面为准，不重复校验。

错误：`ValidationFailure` 与仓储透传（`RepositoryFailure`）。

示例：

```ts
const updated = await update(repo, "devops-engineering", {
  name: "devops-engineering",
  title: "DevOps 工程",
  description: "从规划到监控的工程全流程规范。",
  content: "## 方案\n",
});
```

### deleteSolution

应用层的删除操作：按已解析出的方案 id 删除这一条。

```ts
export function deleteSolution(
  repository: SolutionRepository,
  id: string,
): Promise<void>;
```

行为与边界：只删这一条，不校验、不改数据；按 name 删除先用 `resolve` 拿到 id 再调本函数；仓储错误经 `toApplicationError` 转换，成功 resolve `undefined`；`delete` 是保留字，导出名用 `deleteSolution`。

错误：`NotFoundError`（仓储的 `RepositoryNotFoundError` 转换而来）与仓储透传（`RepositoryFailure`）。

示例：

```ts
const existing = await resolve(repo, parseTarget("vibe-coding"));
await deleteSolution(repo, existing.id);
```

## 错误与转换

Application 表达错误语义，传输层（HTTP 状态码、CLI 退出码）映射归各应用。本包保证错误类型与文案一致。

| **来源** | **错误** | **`message` 文案** | **说明** |
|:--|:--|:--|:--|
| Domain | `ValidationError` | 规则原文，如 `title is required` | 规则与校验一一对应 |
| Application | `NotFoundError` | `没有方案：<target>` | `resolve` 定位不到，或 `RepositoryNotFoundError` 转入 |
| Application | `AmbiguousError` | `name「<solutionName>」对上 <count> 条方案，改用 id` | 仅按 name 定位时产生 |
| Application | `RepositoryFailure(RepositoryRejectedError)` | `服务端回了 <status>：<message>` / `服务端拒绝：<message>` | status 缺省时用后一句 |
| Application | `RepositoryFailure(RepositoryUnavailableError)` | `连不上服务端：<message>` | 连不上或响应读不了 |
| Application | `ValidationFailure` | `方案不合规：<原因>` | 进仓储前校验不过 |

转换规则：

| **RepositoryError** | **ApplicationError** |
|:--|:--|
| `RepositoryNotFoundError` | `NotFoundError(target = ID)` |
| `RepositoryRejectedError` | `RepositoryFailure(repositoryError = 原错误)` |
| `RepositoryUnavailableError` | `RepositoryFailure(repositoryError = 原错误)` |
