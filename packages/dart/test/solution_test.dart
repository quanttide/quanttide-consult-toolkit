import 'package:quanttide_consult/quanttide_consult.dart';
import 'package:test/test.dart';

const id = '6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f';

void main() {
  test('子方案带 parent，验收标准从任务列表提取', () {
    final solution = Solution(
      id: id,
      name: 'devops-engineering-lifecycle-delivery',
      parent: 'devops-engineering',
      title: '工程生命周期交付',
      description: '把一个工程从规划到监控按阶段逐项交付。',
      content: '## 验收\n\n- [ ] 换人能只照手册跑通。\n',
    );

    expect(solution.isValid, isTrue);
    expect(solution.criteria, ['换人能只照手册跑通。']);
  });

  test('顶层方案可以不带 parent', () {
    final solution = Solution(
      id: id,
      name: 'devops-engineering',
      title: '工程交付',
      description: '',
      content: '## 方案\n',
    );

    expect(solution.parent, isNull);
    expect(solution.isValid, isTrue);
  });

  test('校验必填字段、id 格式与命名前缀', () {
    expect(
      () => Solution(
        id: '',
        name: '方案',
        title: '标题',
        description: '',
        content: '正文',
      ).validate(),
      throwsArgumentError,
    );
    expect(
      () => Solution(
        id: 'not-a-uuid',
        name: '方案',
        title: '标题',
        description: '',
        content: '正文',
      ).validate(),
      throwsArgumentError,
    );
    expect(
      () => Solution(
        id: id,
        name: '',
        title: '标题',
        description: '',
        content: '正文',
      ).validate(),
      throwsArgumentError,
    );
    expect(
      () => Solution(
        id: id,
        name: 'lifecycle-delivery',
        parent: 'devops-engineering',
        title: '标题',
        description: '',
        content: '正文',
      ).validate(),
      throwsArgumentError,
    );
  });

  test('只把任务列表条目当验收标准', () {
    const content =
        '## 验收\n\n- [ ] 读得到有权限的仓库。\n- [x] 改动落在本人分支。\n  - [ ] 换人能跑通。\n- 普通列表项不算标准。\n';

    expect(criteriaOf(content), ['读得到有权限的仓库。', '改动落在本人分支。', '换人能跑通。']);
  });
}
