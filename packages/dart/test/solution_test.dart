import 'package:quanttide_consult/quanttide_consult.dart';
import 'package:test/test.dart';

const solutionId = '6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f';

Solution solution({
  String id = solutionId,
  String name = 'devops-engineering',
  String? parent,
  String title = '工程交付',
  String description = '',
  String content = '## 反馈\n',
}) {
  return Solution(
    id: id,
    name: name,
    parent: parent,
    title: title,
    description: description,
    content: content,
  );
}

void main() {
  test('子方案带 parent，验收标准从反馈段任务列表提取', () {
    final item = Solution(
      id: solutionId,
      name: 'devops-engineering-lifecycle-delivery',
      parent: 'devops-engineering',
      title: '工程生命周期交付',
      description: '把一个工程从规划到监控按阶段逐项交付。',
      content: '## 反馈\n\n- [ ] 换人能只照手册跑通。\n',
    );

    expect(item.isValid, isTrue);
    expect(item.isChild, isTrue);
    expect(item.criteria, ['换人能只照手册跑通。']);
  });

  test('顶层方案可以不带 parent', () {
    final top = Solution(
      id: solutionId,
      name: 'devops-engineering',
      title: '工程交付',
      description: '',
      content: '## 反思\n',
    );

    expect(top.parent, isNull);
    expect(top.isChild, isFalse);
    expect(top.isValid, isTrue);
    expect(solution(parent: '').isChild, isFalse);
  });

  test('校验必填字段、id 格式与命名前缀', () {
    expect(
      () => solution(id: '', name: '方案', title: '标题', content: '正文').validate(),
      throwsA(
        isA<ValidationError>().having(
          (e) => e.toString(),
          'message',
          'id is required',
        ),
      ),
    );
    expect(
      () => solution(
        id: 'not-a-uuid',
        name: '方案',
        title: '标题',
        content: '正文',
      ).validate(),
      throwsA(
        isA<ValidationError>().having(
          (e) => e.toString(),
          'message',
          'id must be a UUID',
        ),
      ),
    );
    expect(
      () => solution(name: '', title: '标题', content: '正文').validate(),
      throwsA(
        isA<ValidationError>().having(
          (e) => e.toString(),
          'message',
          'name is required',
        ),
      ),
    );
    expect(
      () => solution(title: '', content: '正文').validate(),
      throwsA(
        isA<ValidationError>().having(
          (e) => e.toString(),
          'message',
          'title is required',
        ),
      ),
    );
    expect(
      () => solution(content: '').validate(),
      throwsA(
        isA<ValidationError>().having(
          (e) => e.toString(),
          'message',
          'content is required',
        ),
      ),
    );
    expect(
      () => solution(
        name: 'lifecycle-delivery',
        parent: 'devops-engineering',
        content: '正文',
      ).validate(),
      throwsA(
        isA<ValidationError>().having(
          (e) => e.toString(),
          'message',
          'name must start with parent + "-"',
        ),
      ),
    );
    expect(
      solution(name: 'lifecycle-delivery', parent: 'devops-engineering'),
      isA<Solution>().having((s) => s.isValid, 'isValid', isFalse),
    );
  });

  test('ValidationError 兼容 ArgumentError', () {
    expect(() => solution(id: '').validate(), throwsArgumentError);
    expect(() => solution(id: '').validate(), throwsA(isA<ValidationError>()));
  });

  test('validateForCreate 允许空 id，其余规则同 validate', () {
    expect(
      () => solution(id: '', name: 'vibe-coding').validateForCreate(),
      returnsNormally,
    );
    expect(
      () => solution(id: 'not-a-uuid', name: 'vibe-coding').validateForCreate(),
      throwsA(isA<ValidationError>()),
    );
    expect(
      () =>
          solution(id: '', name: 'vibe-coding', title: '').validateForCreate(),
      throwsA(isA<ValidationError>()),
    );
  });

  test('fromJson 文本字段缺失、null 取空串，非字符串抛 FormatException', () {
    final parsed = Solution.fromJson(const {});
    expect(parsed.id, '');
    expect(parsed.name, '');
    expect(parsed.title, '');
    expect(parsed.description, '');
    expect(parsed.content, '');
    expect(parsed.parent, isNull);

    final withNulls = Solution.fromJson(const {
      'id': null,
      'name': null,
      'title': null,
      'description': null,
      'content': null,
      'parent': null,
    });
    expect(withNulls.toJson(), {
      'id': '',
      'name': '',
      'title': '',
      'description': '',
      'content': '',
    });

    expect(
      () => Solution.fromJson(const {'id': 123}),
      throwsA(isA<FormatException>()),
    );
    expect(
      () => Solution.fromJson(const {'description': []}),
      throwsA(isA<FormatException>()),
    );
    expect(
      () => Solution.fromJson(const {'content': {}}),
      throwsA(isA<FormatException>()),
    );
  });

  test('parent 缺失、null、空串或非字符串归 null，非空字符串保留', () {
    expect(Solution.fromJson(const {'parent': ''}).parent, isNull);
    expect(Solution.fromJson(const {'parent': 1}).parent, isNull);
    expect(Solution.fromJson(const {'parent': []}).parent, isNull);
    expect(
      Solution.fromJson(const {'parent': 'devops-engineering'}).parent,
      'devops-engineering',
    );
  });

  test('toJson 省略 null 的 parent，有父方案时保留', () {
    final top = solution();
    expect(top.toJson().containsKey('parent'), isFalse);

    final child = solution(
      name: 'devops-engineering-lifecycle-delivery',
      parent: 'devops-engineering',
    );
    final json = child.toJson();
    expect(json['parent'], 'devops-engineering');
    expect(Solution.fromJson(json).toJson(), json);
  });

  test('只把反馈段里的任务列表条目当验收标准', () {
    const content =
        '## 方案\n\n- [ ] 不应提取\n\n'
        '## 反馈\n\n'
        '- [ ] 读得到有权限的仓库。\n'
        '- [x] 改动落在本人分支。\n'
        '  - [ ] 换人能跑通。\n'
        '- 普通列表项不算标准。\n'
        '\n### 补充说明\n\n'
        '- [X] 补充条目。\n'
        '\n## 附录\n\n'
        '- [ ] 附录不算。\n';

    expect(criteriaOf(content), ['读得到有权限的仓库。', '改动落在本人分支。', '换人能跑通。', '补充条目。']);
  });

  test('没有反馈章节时返回空列表，### 反馈 不算', () {
    expect(criteriaOf('# 方案\n\n- [ ] 一条\n'), isEmpty);
    expect(criteriaOf('### 反馈\n\n- [ ] 一条\n'), isEmpty);
    expect(criteriaOf('## 反馈 ##\n\n- [ ] 一条\n'), isEmpty);
  });

  test('按行匹配：空条目、续行与围栏代码块不特殊处理', () {
    const content =
        '## 反馈\n\n'
        '- [ ]\n'
        '- [ ] 第一条\n'
        '  续行不并入上一条\n'
        '```\n'
        '- [ ] 代码块行按普通行处理\n'
        '```\n';

    expect(criteriaOf(content), ['第一条', '代码块行按普通行处理']);
  });
}
