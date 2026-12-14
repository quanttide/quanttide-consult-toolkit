# quanttide_consult

咨询管理标准库（Dart 包）——咨询管理领域的共享能力。

## 安装

```yaml
dependencies:
  quanttide_consult: ^0.1.0-alpha.2
```

## 使用

```dart
import 'package:quanttide_consult/quanttide_consult.dart';

void main() {
  const solution = Solution(
    id: '6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f',
    name: 'devops-engineering-lifecycle-delivery',
    parent: 'devops-engineering',
    title: '工程生命周期交付',
    description: '把一个工程从规划到监控按阶段逐项交付。',
    content: '## 反馈\n\n- [ ] 换人能只照手册跑通。\n',
  );

  solution.validate();
  print(solution.criteria); // ['换人能只照手册跑通。']
  print('$domain v$version');
}
```

`validate()` 检查 `id` 为 UUID，`name`、`title`、`content` 非空，且子方案名以 `{parent}-` 开头；`validateForCreate()` 允许空 `id`；`criteria` / `criteriaOf` 从正文 `## 反馈` 章节的任务列表提取验收标准；`isChild` 判断是否为子方案；`Solution.fromJson` / `toJson` 是对外报文形状。

Application 层通过 `SolutionQueryRepository` / `SolutionRepository` Port 访问数据面，提供 `list`、`resolve`、`create`、`update`、`delete`、`parseTarget`、`toApplicationError`，以及封闭的 `RepositoryError` / `ApplicationError` 错误体系；只读客户端只需实现查询 Port。完整契约见 [`docs/api-references/dart.md`](../../docs/api-references/dart.md)。

## 开发

```bash
dart pub get
dart analyze lib/ test/
dart test
```

## 许可

[CC BY 4.0](../../LICENSE)
