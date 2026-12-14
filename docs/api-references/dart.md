# Dart 包 API 参考

`quanttide_consult` 是咨询管理标准库的 Dart 包，也是 Solution Management SDK。公共 API 按依赖方向分两块：Domain 与 Application；条目挂在包入口 `package:quanttide_consult/quanttide_consult.dart`，纯逻辑同步，访问数据面的操作返回 `Future`。领域模型与校验的正本在 `docs/specification/solutions`，本文只写 Dart 侧的表达。

## 操作契约

SDK 提供的能力，按是否经 `SolutionRepository` Port 访问数据面分两类。这里的“访问数据面”都经过 Port，库本身不连存储。失败用异常表达：Domain 抛 `ValidationError`，Application 抛 `ApplicationError` 子类，仓储实现抛 `RepositoryError` 子类。

| **操作** | **输入** | **输出** | **是否访问数据面** |
|:--|:--|:--|:--|
| Validate | Solution | void | 否 |
| ValidateForCreate | Solution | void | 否 |
| Criteria | String | `List<String>` | 否 |
| ParseTarget | String | Target | 否 |
| List | parent（可选） | `Future<List<Solution>>` | 是 |
| Resolve | Target | `Future<Solution>` | 是 |
| Create | Solution | `Future<Solution>` | 是 |
| Update | ID + Solution | `Future<Solution>` | 是 |
| Delete | ID | `Future<void>` | 是 |

## Domain

数据模型、校验与领域规则；纯逻辑，不碰仓储。

### Solution

方案模型：一个可独立交付的咨询方法单元，六个字段与报文形状同其余语言包。

```dart
class Solution {
  const Solution({
    required this.id,
    required this.name,
    required this.title,
    required this.description,
    required this.content,
    this.parent,
  });

  /// 从 JSON 对象解析。
  factory Solution.fromJson(Map<String, dynamic> json) {
    /* 文本字段缺失或 null 归空串，非字符串抛 FormatException；parent 非字符串归 null */
  }

  /// 转成 JSON 对象。
  Map<String, dynamic> toJson() {
    /* parent 为 null 时省略该字段 */
  }

  /// 是否是子方案：`parent` 非空。
  bool get isChild;

  final String id;
  final String name;
  final String? parent;
  final String title;
  final String description;
  final String content;
}
```

行为与边界：用 const 构造函数的具名参数构造，字段 `final` 不可变，不设 Builder——字段本身没有需要构造时维持的不变量，校验是独立一步；字段名就是报文形状；`toJson` 省略为 `null` 的 `parent`；`isChild` 在 `parent` 非空时为 `true`（`null` 或空串为 `false`）；`content` 是 Markdown 正文，按困境、原因、处方、反馈四段组织；`description` 构造时必填、允许空串；不负责校验，不负责生成 id。

`fromJson` 是行为确定的边界适配器，吃 `jsonDecode` 的结果：

| **字段** | **JSON 值** | **结果** |
|:--|:--|:--|
| `id` / `name` / `title` / `description` / `content` | 缺失、`null` | 空字符串 |
| `id` / `name` / `title` / `description` / `content` | 字符串 | 原值 |
| `id` / `name` / `title` / `description` / `content` | 其他类型 | 抛 `FormatException` |
| `parent` | 缺失、`null`、空字符串、非字符串 | `null` |
| `parent` | 非空字符串 | 原值 |

错误：`FormatException`，文本字段的 JSON 值不是字符串且不是 `null` 时抛出；`parent` 非字符串归 `null`，不抛出。

示例：

```dart
const solution = Solution(
  id: '6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f',
  name: 'software-engineering-collect',
  parent: 'software-engineering',
  title: '需求收集',
  description: '把散落的诉求收成一份能开工的需求。',
  content: '## 反馈\n\n- [ ] 换人能只照原文复述诉求。\n',
);

final payload = solution.toJson();
```

### Validate、ValidateForCreate 与 ValidationError

领域校验：必填、UUID 与子方案命名前缀；失败载体是 `ValidationError`（`ArgumentError` 的子类，既有 `throwsArgumentError` 的调用方不受影响）。`validate` 校验已存在的方案，`validateForCreate` 校验新建输入（允许缺失 `id`，由存储端生成）。

```dart
class ValidationError extends ArgumentError {
  ValidationError(String message) : super(message);

  @override
  String toString() => '$message';
}

class Solution {
  bool get isValid;

  void validate();

  void validateForCreate();
}
```

行为与边界：`validate` 检查 `id` 必填且为 UUID、`name` / `title` / `content` 非空、`parent` 非空时 `name` 必须以 `{parent}-` 开头；`validateForCreate` 与它共用同一套字段校验，只放宽 `id`——`id` 为空串视为合法（交给存储端生成），`id` 非空时同样必须是 UUID；不虚构占位 id。`description` 构造时必填、允许空串，不参与非空校验。UUID 形状规则（8-4-4-4-12 位十六进制）与 `parseTarget` 共用同一份实现，不引入 uuid 包；通过返回 `void`，失败抛第一条违规规则的 `ValidationError`；`isValid` 等价于 `validate()` 不抛出，返回 `bool`；不检查名称唯一性，不访问仓储——唯一性由数据面裁判。

错误：`ValidationError`，`toString()` 与校验规则一一对应：`id is required`、`id must be a UUID`、`name is required`、`title is required`、`content is required`、`name must start with parent + "-"`；`validateForCreate` 不产生 `id is required`，`id` 非空但不是 UUID 时仍报 `id must be a UUID`。

示例：

```dart
try {
  solution.validate();
} on ValidationError catch (error) {
  print('方案不合规：$error');
}
```

### Criteria

验收标准提取：从正文“反馈”段的任务列表条目里取原文。

```dart
List<String> criteriaOf(String content);

class Solution {
  List<String> get criteria;
}
```

行为与边界：只认二级标题 `## 反馈` 所属章节里的 Markdown 任务列表条目（`- [ ] 原文` / `- [x] 原文` / `- [X] 原文`，列表符号支持 `-`、`*`、`+`，允许行首缩进，缩进的子列表条目照常提取），顺序与正文一致；章节从 `## 反馈` 标题行开始，到下一个同级或更高级标题（`#` 或 `##`）之前结束，`###` 等更深标题及其条目仍属于反馈段；只认标题文本为 `反馈` 的二级标题，`### 反馈` 不算，标题按行首 `#` 数与空白后的整段文本判定，不处理尾随 `#` 等 ATX 扩展，没有反馈章节时返回空列表；验收标准不单独存字段，所以标准改了原文，按旧原文落下的判定不再计数；按行级匹配，不做完整 Markdown 解析——不识别围栏代码块与行内代码（其中的任务列表行按普通行处理），续行不并入上一条，`- [ ]` 后没有内容的条目不提取；章节边界是本契约的一部分，各语言实现须一致。

错误：无，纯函数。

示例：

```dart
const content = '''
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
''';

criteriaOf(content); // ['第一条', '子列表', '第二条', '第三条']
```

### domain 与 version

```dart
const String domain = 'consulting-management';
const String version = '0.1.0-alpha.2';
```

行为与边界：`domain` 是 `scripts/contract.sh` 的 `contract_domain` 钉住的领域英文名，改它要五种语言一起改；`version` 与 `pubspec.yaml` 的 `version` 对齐，版本各语言独立计版，不进契约。

错误：无。

示例：`print('$domain v$version');`。

## Application

操作定义与应用和领域之间的交互：纯逻辑不碰 HTTP、不碰存储。Dart 侧按语言习惯表达五点：访问数据面的操作返回 `Future`（Dart 的 HTTP 客户端天然异步）；错误用 `sealed class` 层级加具体子类，`on` / `switch` 判别类型——仓储实现抛 `RepositoryError` 子类，SDK 转成 `ApplicationError` 子类，非 `RepositoryError` 的未知异常原样透传；读操作面向 `SolutionQueryRepository`，只读客户端只实现查询 Port，完整仓储实现带写动词的 `SolutionRepository`；`delete` 不是保留字，应用操作直接导出 `delete`；库不设 `context` 参数，取消与超时由仓储实现按各自客户端处理。

### SolutionQueryRepository 与 SolutionRepository

方案存取的 Port：库定义、应用实现、库调用，按 DDD 仓储模式模仿一个方案集合，只做存取、不掺业务规则。查询 Port 只含读动词，仓储 Port 继承查询 Port 再补写动词。

```dart
abstract interface class SolutionQueryRepository {
  Future<List<Solution>> list({String? parent});
  Future<Solution?> get(String id);
}

abstract interface class SolutionRepository
    implements SolutionQueryRepository {
  @override
  Future<List<Solution>> list({String? parent});

  @override
  Future<Solution?> get(String id);

  Future<Solution> create(Solution solution);
  Future<Solution> update(String id, Solution solution);
  Future<void> delete(String id);
}
```

行为与边界：`list` 的查询条件现只有 `parent` 精确过滤，`null` 或空串表示不过滤；`get` 按 id 取，不存在 resolve `null`，其余错误照报，“读不到”不伪装成“没有”；`create` 的方案 `id` 可空（空串），缺省由存储端生成；`update` 是替换语义——不执行字段合并，不执行局部更新，不隐式保留请求中缺失的字段，替换后的对象必须满足完整领域规范，id 以入参为准；`delete` 只删这一条。输入校验由 SDK 的应用操作（`create` / `update`）在调用仓储前完成，实现里不要重做一遍，也不要把业务规则写进实现；反过来，`create` 与 `update` 必须返回权威数据面写入后的完整对象（含服务端生成的 id、默认字段与规范化结果），该对象须满足 `Solution` 的结构契约，实现对该结果负责，SDK 不重复校验。

错误：三种仓储错误见下节；`get` 用 resolve `null` 表达不存在，不用 `RepositoryNotFoundError`；实现中遇到可识别的 HTTP、网络、JSON 解析等底层错误，一律转换为三种标准错误之一后再 reject，不得把可识别的底层错误原样 reject；非 `RepositoryError` 的未知异常由 SDK 原样透传。

示例：HTTP 仓储实现本 Port，把请求转给数据面：

```dart
class HttpSolutionRepository implements SolutionRepository {
  HttpSolutionRepository({required String base, String? token});

  // list:   GET /solutions?parent=
  // get:    404 返回 null
  // create: POST /solutions，同 id 409 抛 RepositoryRejectedError('id 已存在', status: 409)
  // update: PUT /solutions/{id}，替换语义
  // delete: DELETE /solutions/{id}
}
```

### RepositoryError

仓储 Port 的错误类型：实现方用它报告存取失败，SDK 负责转成 `ApplicationError`。

```dart
sealed class RepositoryError implements Exception {
  const RepositoryError();
}

final class RepositoryNotFoundError extends RepositoryError {
  const RepositoryNotFoundError(this.id);

  final String id;

  @override
  String toString() => '没有方案：$id';
}

final class RepositoryRejectedError extends RepositoryError {
  const RepositoryRejectedError(this.message, {this.status});

  final String message;
  final int? status;

  @override
  String toString() =>
      status == null ? '服务端拒绝：$message' : '服务端回了 $status：$message';
}

final class RepositoryUnavailableError extends RepositoryError {
  const RepositoryUnavailableError(this.message);

  final String message;

  @override
  String toString() => '连不上服务端：$message';
}
```

行为与边界：`RepositoryNotFoundError` 表示目标不存在，带 id，`get` 不用它（resolve `null`），`delete` 与 `update` 用它；`RepositoryRejectedError` 表示数据面明确返回了一个非成功响应，且该响应不属于资源不存在或服务不可用，`status` 是可选的底层诊断信息而非业务语义（`null` 表示未提供），SDK 不解读状态码、不依赖 HTTP；`RepositoryUnavailableError` 表示连不上或响应读不了。两类失败的语义不与 Domain 的校验重叠：本地校验省一次往返，不是替代仓储端裁判。`sealed` 层级可在 `switch` 里穷尽三个变体，不留默认分支。

公共契约约定实现方只回这三种仓储错误：实现中遇到可识别的 HTTP、网络、JSON 解析等底层错误，一律转换为三种标准错误之一——不存在转 `RepositoryNotFoundError`，其余非成功响应转 `RepositoryRejectedError`，连不上或响应读不了转 `RepositoryUnavailableError`，不得把可识别的底层错误原样抛出。SDK 只对这三种仓储错误做转换；仓储实现若仍抛出其他未知异常（非 `RepositoryError`），SDK 原样透传，不猜、不改写成业务错误。

错误：`toString()` 文案为 `没有方案：<id>`、`服务端回了 <status>：<message>` / `服务端拒绝：<message>`、`连不上服务端：<message>`；由 `toApplicationError` 转成 `ApplicationError`。

示例：`create` 撞 id 时仓储端这样拒绝——`throw RepositoryRejectedError('id 已存在', status: 409);`。

### ApplicationError

Application 层唯一的错误类型：定位失败、名称撞车、仓储透传与领域校验；SDK 自身产生的应用层失败都归入这里，非 `RepositoryError` 的未知异常原样透传。四个具体子类由本包构造。

```dart
sealed class ApplicationError implements Exception {
  const ApplicationError();
}

final class NotFoundError extends ApplicationError {
  const NotFoundError(this.target);

  final String target;

  @override
  String toString() => '没有方案：$target';
}

final class AmbiguousError extends ApplicationError {
  const AmbiguousError(this.name, this.count);

  final String name;
  final int count;

  @override
  String toString() => 'name「$name」对上 $count 条方案，改用 id';
}

final class RepositoryFailure extends ApplicationError {
  const RepositoryFailure(this.repositoryError);

  final RepositoryError repositoryError;

  @override
  String toString() => repositoryError.toString();
}

final class ValidationFailure extends ApplicationError {
  const ValidationFailure(this.validationError);

  final ValidationError validationError;

  @override
  String toString() => '方案不合规：$validationError';
}
```

行为与边界：`NotFoundError` 表示定位不到方案，`target` 是 id 或 name；`AmbiguousError` 只在按 name 定位撞上多条时产生，`name` 是撞车的方案名，`count` 是命中条数；`RepositoryFailure` 包装 `RepositoryRejectedError` / `RepositoryUnavailableError`，`toString()` 沿用底层仓储错误的文案；`ValidationFailure` 表示进仓储前的领域校验失败，`toString()` 为 `方案不合规：<原因>`（`ValidationError.toString()` 只出规则原文，不夹 `ArgumentError` 前缀）。类型判别用 `on` / `switch`；传输层映射归应用：HTTP 状态码由 provider 映射，退出码由 CLI 映射，都不进本包。

错误：见“错误与转换”。

示例：名称撞了三条，`catch` 里 `error is AmbiguousError` 取到 `error.name == 'devops-engineering'`、`error.count == 3`。

### toApplicationError

`RepositoryError` 到 `ApplicationError` 的单向转换，是 Rust `From<RepositoryError>`、Go `ConvertRepositoryError` 与 TypeScript `toApplicationError` 的 Dart 表达。

```dart
ApplicationError toApplicationError(RepositoryError error);
```

行为与边界：`RepositoryNotFoundError` 直转成 `NotFoundError(target = id)`；`RepositoryRejectedError` 与 `RepositoryUnavailableError` 包进 `RepositoryFailure`；转换单向且全量，不反向；不会返回 `AmbiguousError` 或 `ValidationFailure`。

错误：无，返回转换后的 `ApplicationError`。

示例：`toApplicationError(const RepositoryNotFoundError('vibe-coding'))` 返回 `NotFoundError`，`target` 为 `'vibe-coding'`。

### Target 与 parseTarget

应用层的对象定位值对象：表达“用户想通过什么标识找方案”，只做分类、不做查询。

```dart
enum TargetKind { id, name }

final class Target {
  const Target(this.kind, this.value);

  final TargetKind kind;
  final String value;
}

/// 只负责分类：UUID 形状归 TargetKind.id，其余归 TargetKind.name；不查询、不判断存在性。
Target parseTarget(String value);
```

行为与边界：UUID 形状规则来自领域规范（8-4-4-4-12 位十六进制），与 `validate` 共用同一份实现，不引入 uuid 包；空串归 `TargetKind.name`；`Target` 是纯数据值对象，不带任何解析副作用，也不是领域实体。

错误：无。

示例：`parseTarget('devops-engineering')` 得 `Target(TargetKind.name, 'devops-engineering')`；`parseTarget('75439bbd-6949-40b3-955c-c9ded90be30c')` 得 `Target(TargetKind.id, '75439bbd-6949-40b3-955c-c9ded90be30c')`。

### list

应用层的列表操作：经查询 Port 取方案清单，失败转成 `ApplicationError`。

```dart
Future<List<Solution>> list(
  SolutionQueryRepository repository, {
  String? parent,
});
```

行为与边界：`parent` 为 `null` 或空串时不过滤，否则按 `parent` 精确过滤；排序沿用数据面返回顺序，SDK 不重排；依赖仓储取数、不自己访问存储，不做领域校验；仓储错误经 `toApplicationError` 转换后抛出，非 `RepositoryError` 的未知异常原样透传。

错误：仓储透传（`RepositoryFailure`，或仓储的 `RepositoryNotFoundError` 转成 `NotFoundError`）；列表本身不产生 `AmbiguousError`。

示例：

```dart
final solutions = await list(repo);
```

### resolve

应用层的定位操作：按 `Target` 查仓储，找到唯一一条方案或抛出分类错误。

```dart
Future<Solution> resolve(SolutionQueryRepository repository, Target target);
```

行为与边界：`TargetKind.id` 走 `repository.get(target.value)`，得到 `null` 时抛 `NotFoundError(target.value)`，仓储错误经 `toApplicationError` 转换；`TargetKind.name` 走 `repository.list()`，按 `name` 精确过滤，零条 `NotFoundError`、一条返回该方案、多条 `AmbiguousError(name, count)`。按 name 定位当前走“列全部后在 SDK 内过滤”，是当前版本的简单定位策略，不是永久的数据访问约束；方案规模变大后可再扩展按 name 的查询接口，本期不预埋。依赖仓储取数、不自己访问存储，也不对找到的方案再做校验。

错误：`NotFoundError` 与 `AmbiguousError` 由定位产生，仓储透传错误包在 `RepositoryFailure`（Future 以 `ApplicationError` reject）。

示例：

```dart
final solution = await resolve(repo, parseTarget('devops-engineering'));
```

### create

应用层的新建操作：校验新建输入后经仓储写入，返回服务端生成的完整方案。

```dart
Future<Solution> create(SolutionRepository repository, Solution solution);
```

行为与边界：新建输入走 `validateForCreate`——`id` 可为空串（由存储端生成），`id` 非空时必须为 UUID，其余字段按完整领域规范校验；`Solution` 在 `create` 场景允许空 `id` 是应用层输入约定，不代表完整持久化领域对象允许空 `id`；校验不过抛 `ValidationFailure`，不发请求；校验通过后调 `repository.create(solution)`，仓储错误经 `toApplicationError` 转换；返回仓储返回的完整 `Solution`（带服务端生成的 id），返回值符合权威数据面契约由 Repository 实现负责，SDK 不对返回值再校验，也不自行生成 id。

错误：`ValidationFailure` 与仓储透传（`RepositoryFailure`）。

示例：

```dart
final created = await create(
  repo,
  const Solution(
    id: '',
    name: 'vibe-coding',
    title: 'AI 编程',
    description: '',
    content: '## 方案\n',
  ),
);
print('已新建 ${created.name}（${created.id}）');
```

### update

应用层的替换操作：目标 id 是操作目标，替换内容里的 id 不参与定位。

```dart
Future<Solution> update(
  SolutionRepository repository,
  String id,
  Solution solution,
);
```

行为与边界：SDK 先以目标 `id` 覆盖输入的 `id`（不因入参里的 id 与目标不同而报错，也不修改调用方传入的不可变实例，内部手动复制六个字段构造副本，不引入 `copyWith` 或额外依赖），再按 `validate` 做完整领域校验；校验不过抛 `ValidationFailure`，不发请求；通过后调 `repository.update(id, filled)`，仓储错误透传；替换语义为整条替换——不合并字段、不局部更新、不隐式保留缺失字段；返回仓储结果，返回值以权威数据面为准，不重复校验。

错误：`ValidationFailure` 与仓储透传（`RepositoryFailure`）。

示例：

```dart
final updated = await update(
  repo,
  'devops-engineering',
  const Solution(
    id: '',
    name: 'devops-engineering',
    title: 'DevOps 工程',
    description: '从规划到监控的工程全流程规范。',
    content: '## 方案\n',
  ),
);
```

### delete

应用层的删除操作：按已解析出的方案 id 删除这一条。

```dart
Future<void> delete(SolutionRepository repository, String id);
```

行为与边界：只删这一条，不校验、不改数据；按 name 删除先用 `resolve` 拿到 id 再调本函数；仓储错误经 `toApplicationError` 转换，成功 resolve `void`。

错误：`NotFoundError`（仓储的 `RepositoryNotFoundError` 转换而来）与仓储透传（`RepositoryFailure`）。

示例：

```dart
final existing = await resolve(repo, parseTarget('vibe-coding'));
await delete(repo, existing.id);
```

## 错误与转换

Application 表达错误语义，传输层（HTTP 状态码、CLI 退出码）映射归各应用。本包保证错误类型与文案一致。

| **来源** | **错误** | **`toString()` 文案** | **说明** |
|:--|:--|:--|:--|
| Domain | `ValidationError` | 规则原文，如 `title is required` | 规则与校验一一对应 |
| Application | `NotFoundError` | `没有方案：<target>` | `resolve` 定位不到，或 `RepositoryNotFoundError` 转入 |
| Application | `AmbiguousError` | `name「<name>」对上 <count> 条方案，改用 id` | 仅按 name 定位时产生 |
| Application | `RepositoryFailure(RepositoryRejectedError)` | `服务端回了 <status>：<message>` / `服务端拒绝：<message>` | status 为 `null` 时用后一句 |
| Application | `RepositoryFailure(RepositoryUnavailableError)` | `连不上服务端：<message>` | 连不上或响应读不了 |
| Application | `ValidationFailure` | `方案不合规：<原因>` | 进仓储前校验不过 |

转换规则：

| **RepositoryError** | **ApplicationError** |
|:--|:--|
| `RepositoryNotFoundError` | `NotFoundError(target = ID)` |
| `RepositoryRejectedError` | `RepositoryFailure(repositoryError = 原错误)` |
| `RepositoryUnavailableError` | `RepositoryFailure(repositoryError = 原错误)` |
