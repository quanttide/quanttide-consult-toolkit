import 'package:quanttide_consult/quanttide_consult.dart';
import 'package:test/test.dart';

const solutionId = '6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f';
const otherId = '75439bbd-6949-40b3-955c-c9ded90be30c';

Solution solution({
  String id = solutionId,
  String name = 'devops-engineering',
  String? parent,
  String title = '工程交付',
  String description = '从规划到监控的工程全流程规范。',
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

class FakeRepository implements SolutionRepository {
  List<Solution> solutions = [];
  Object? listError;
  Object? getError;
  Object? createError;
  Object? updateError;
  Object? deleteError;
  Solution? createResult;
  Solution? updateResult;

  final List<String> calls = [];
  Solution? lastCreated;
  String? lastUpdateId;
  Solution? lastUpdated;

  @override
  Future<List<Solution>> list({String? parent}) async {
    calls.add('list:${parent ?? ''}');
    if (listError != null) throw listError!;
    if (parent == null || parent.isEmpty) return solutions;
    return solutions.where((item) => item.parent == parent).toList();
  }

  @override
  Future<Solution?> get(String id) async {
    calls.add('get:$id');
    if (getError != null) throw getError!;
    for (final item in solutions) {
      if (item.id == id) return item;
    }
    return null;
  }

  @override
  Future<Solution> create(Solution solution) async {
    calls.add('create:${solution.name}');
    lastCreated = solution;
    if (createError != null) throw createError!;
    return createResult ?? solution;
  }

  @override
  Future<Solution> update(String id, Solution solution) async {
    calls.add('update:$id');
    lastUpdateId = id;
    lastUpdated = solution;
    if (updateError != null) throw updateError!;
    return updateResult ?? solution;
  }

  @override
  Future<void> delete(String id) async {
    calls.add('delete:$id');
    if (deleteError != null) throw deleteError!;
  }
}

class ReadOnlyRepository implements SolutionQueryRepository {
  ReadOnlyRepository(this.solutions);

  final List<Solution> solutions;

  @override
  Future<List<Solution>> list({String? parent}) async => solutions;

  @override
  Future<Solution?> get(String id) async {
    for (final item in solutions) {
      if (item.id == id) return item;
    }
    return null;
  }
}

void main() {
  group('错误类型与转换', () {
    test('仓储错误文案与字段', () {
      const notFound = RepositoryNotFoundError('vibe-coding');
      expect(notFound.id, 'vibe-coding');
      expect(notFound.toString(), '没有方案：vibe-coding');

      const rejectedWithStatus = RepositoryRejectedError('id 已存在', status: 409);
      expect(rejectedWithStatus.message, 'id 已存在');
      expect(rejectedWithStatus.status, 409);
      expect(rejectedWithStatus.toString(), '服务端回了 409：id 已存在');

      const rejected = RepositoryRejectedError('字段不全');
      expect(rejected.toString(), '服务端拒绝：字段不全');

      const unavailable = RepositoryUnavailableError('超时');
      expect(unavailable.toString(), '连不上服务端：超时');
    });

    test('应用错误文案', () {
      expect(const NotFoundError('vibe-coding').toString(), '没有方案：vibe-coding');
      expect(
        const AmbiguousError('devops-engineering', 3).toString(),
        'name「devops-engineering」对上 3 条方案，改用 id',
      );
      expect(
        const RepositoryFailure(
          RepositoryRejectedError('坏了', status: 500),
        ).toString(),
        '服务端回了 500：坏了',
      );
      final invalid = _invalidError();
      expect(ValidationFailure(invalid).toString(), '方案不合规：title is required');
    });

    test('toApplicationError 单向转换三种仓储错误', () {
      final notFound = toApplicationError(
        const RepositoryNotFoundError('vibe-coding'),
      );
      expect(notFound, isA<NotFoundError>());
      expect((notFound as NotFoundError).target, 'vibe-coding');

      const rejected = RepositoryRejectedError('id 已存在', status: 409);
      final rejectedFailure = toApplicationError(rejected);
      expect(rejectedFailure, isA<RepositoryFailure>());
      expect(
        (rejectedFailure as RepositoryFailure).repositoryError,
        same(rejected),
      );

      const unavailable = RepositoryUnavailableError('超时');
      final unavailableFailure = toApplicationError(unavailable);
      expect(unavailableFailure, isA<RepositoryFailure>());
      expect(
        (unavailableFailure as RepositoryFailure).repositoryError,
        same(unavailable),
      );
    });
  });

  group('Target 与 parseTarget', () {
    test('UUID 形状归 id，其余归 name', () {
      final byId = parseTarget(solutionId);
      expect(byId.kind, TargetKind.id);
      expect(byId.value, solutionId);

      final byName = parseTarget('devops-engineering');
      expect(byName.kind, TargetKind.name);
      expect(byName.value, 'devops-engineering');

      final empty = parseTarget('');
      expect(empty.kind, TargetKind.name);
      expect(empty.value, '');
    });
  });

  group('list', () {
    test('列出方案并透传 parent 过滤', () async {
      final top = solution();
      final child = solution(
        id: otherId,
        name: 'software-engineering-collect',
        parent: 'software-engineering',
      );
      final repo = FakeRepository()..solutions = [top, child];

      expect(await list(repo), [top, child]);
      expect(await list(repo, parent: 'software-engineering'), [child]);
    });

    test('只读查询 Port 可直接用于 list 与 resolve', () async {
      final item = solution();
      final repo = ReadOnlyRepository([item]);

      expect(await list(repo), [item]);
      expect(
        await resolve(repo, const Target(TargetKind.id, solutionId)),
        item,
      );
    });

    test('仓储错误经 toApplicationError 转换，未知异常原样透传', () async {
      final broken = FakeRepository()
        ..listError = const RepositoryNotFoundError('x');
      await expectLater(list(broken), throwsA(isA<NotFoundError>()));

      final unavailable = FakeRepository()
        ..listError = const RepositoryUnavailableError('超时');
      await expectLater(list(unavailable), throwsA(isA<RepositoryFailure>()));

      final unknown = StateError('boom');
      final crashing = FakeRepository()..listError = unknown;
      Object? caught;
      try {
        await list(crashing);
      } catch (error) {
        caught = error;
      }
      expect(caught, same(unknown));
    });
  });

  group('resolve', () {
    test('按 id 取到方案，get 返回 null 时 NotFound', () async {
      final found = solution();
      final repo = FakeRepository()..solutions = [found];

      expect(
        await resolve(repo, const Target(TargetKind.id, solutionId)),
        found,
      );

      final missing = FakeRepository();
      await expectLater(
        resolve(missing, const Target(TargetKind.id, solutionId)),
        throwsA(
          isA<NotFoundError>().having((e) => e.target, 'target', solutionId),
        ),
      );
    });

    test('按 name 过滤：唯一成功，零条 NotFound，多条 Ambiguous', () async {
      final one = solution();
      final unique = FakeRepository()..solutions = [one];
      expect(
        await resolve(
          unique,
          const Target(TargetKind.name, 'devops-engineering'),
        ),
        one,
      );

      final none = FakeRepository()..solutions = [solution(name: 'other')];
      await expectLater(
        resolve(none, const Target(TargetKind.name, 'devops-engineering')),
        throwsA(isA<NotFoundError>()),
      );

      final many = FakeRepository()..solutions = [one, solution(id: otherId)];
      await expectLater(
        resolve(many, const Target(TargetKind.name, 'devops-engineering')),
        throwsA(
          isA<AmbiguousError>()
              .having((e) => e.name, 'name', 'devops-engineering')
              .having((e) => e.count, 'count', 2),
        ),
      );
    });

    test('仓储错误经 toApplicationError 透传，未知异常原样透传', () async {
      final broken = FakeRepository()
        ..getError = const RepositoryRejectedError('坏了', status: 500);
      await expectLater(
        resolve(broken, const Target(TargetKind.id, solutionId)),
        throwsA(isA<RepositoryFailure>()),
      );

      final unknown = StateError('boom');
      final crashing = FakeRepository()..getError = unknown;
      Object? caught;
      try {
        await resolve(crashing, const Target(TargetKind.id, solutionId));
      } catch (error) {
        caught = error;
      }
      expect(caught, same(unknown));
      expect(caught, isNot(isA<ApplicationError>()));
    });
  });

  group('create', () {
    test('校验失败抛 ValidationFailure 且不调仓储', () async {
      final repo = FakeRepository();
      await expectLater(
        create(repo, solution(id: '', title: '')),
        throwsA(
          isA<ValidationFailure>().having(
            (e) => e.toString(),
            'message',
            '方案不合规：title is required',
          ),
        ),
      );
      expect(repo.calls, isEmpty);
    });

    test('新建允许 id 空串，返回仓储给出的完整方案', () async {
      final created = solution(
        id: solutionId,
        name: 'vibe-coding',
        title: 'AI 编程',
      );
      final repo = FakeRepository()..createResult = created;
      final input = solution(id: '', name: 'vibe-coding', title: 'AI 编程');

      final result = await create(repo, input);
      expect(result, same(created));
      expect(repo.lastCreated, same(input));
    });

    test('仓储错误转成 ApplicationError', () async {
      final repo = FakeRepository()
        ..createError = const RepositoryRejectedError('id 已存在', status: 409);
      await expectLater(
        create(repo, solution(id: '', name: 'vibe-coding')),
        throwsA(isA<RepositoryFailure>()),
      );
    });
  });

  group('update', () {
    test('以目标 id 覆盖入参 id，不修改调用方对象', () async {
      final input = solution(id: 'ignored-id');
      final updated = solution();
      final repo = FakeRepository()..updateResult = updated;

      final result = await update(repo, solutionId, input);
      expect(result, same(updated));
      expect(input.id, 'ignored-id');
      expect(repo.lastUpdateId, solutionId);
      expect(repo.lastUpdated?.id, solutionId);
      expect(repo.lastUpdated?.name, input.name);
    });

    test('目标 id 不是 UUID 时抛 ValidationFailure，不发请求', () async {
      final repo = FakeRepository();
      await expectLater(
        update(repo, 'not-a-uuid', solution()),
        throwsA(
          isA<ValidationFailure>().having(
            (e) => e.toString(),
            'message',
            '方案不合规：id must be a UUID',
          ),
        ),
      );
      expect(repo.calls, isEmpty);
    });

    test('仓储拒绝转成 RepositoryFailure', () async {
      final repo = FakeRepository()
        ..updateError = const RepositoryRejectedError('字段不全', status: 400);
      await expectLater(
        update(repo, solutionId, solution()),
        throwsA(isA<RepositoryFailure>()),
      );
    });
  });

  group('delete', () {
    test('成功时完成', () async {
      final repo = FakeRepository();
      await delete(repo, solutionId);
      expect(repo.calls, ['delete:$solutionId']);
    });

    test('仓储 NotFound 转成 NotFoundError，未知异常原样透传', () async {
      final missing = FakeRepository()
        ..deleteError = const RepositoryNotFoundError(solutionId);
      await expectLater(
        delete(missing, solutionId),
        throwsA(
          isA<NotFoundError>().having((e) => e.target, 'target', solutionId),
        ),
      );

      final unknown = StateError('boom');
      final broken = FakeRepository()..deleteError = unknown;
      Object? caught;
      try {
        await delete(broken, solutionId);
      } catch (error) {
        caught = error;
      }
      expect(caught, same(unknown));
    });
  });
}

ValidationError _invalidError() {
  try {
    solution(title: '').validate();
  } on ValidationError catch (error) {
    return error;
  }
  throw StateError('expected ValidationError');
}
