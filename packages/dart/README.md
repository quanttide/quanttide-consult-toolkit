# quanttide_consult

咨询管理标准库（Dart 包）——咨询管理领域的共享能力。

## 安装

```yaml
dependencies:
  quanttide_consult: ^0.0.0
```

## 使用

```dart
import 'package:quanttide_consult/quanttide_consult.dart';

void main() {
  final solution = Solution(
    id: '6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f',
    name: 'devops-engineering-lifecycle-delivery',
    parent: 'devops-engineering',
    title: '工程生命周期交付',
    description: '把一个工程从规划到监控按阶段逐项交付。',
    content: '## 验收\n\n- [ ] 换人能只照手册跑通。\n',
  );

  solution.validate();
  print(solution.criteria); // ['换人能只照手册跑通。']
  print('$domain v$version');
}
```

`validate()` 检查 `id` 为 UUID，`name`、`title`、`content` 非空，且子方案名以 `{parent}-` 开头；`criteria` / `criteriaOf` 从正文任务列表提取验收标准。

## 开发

```bash
dart pub get
dart analyze lib/ test/
dart test
```

## 许可

[CC BY 4.0](../../LICENSE)
