/// 应用层操作：列表、定位、新建、替换与删除。
library;

import '../solution.dart';
import 'error.dart';
import 'repository.dart';
import 'target.dart';

/// 列方案：按 `parent` 过滤，失败经 `toApplicationError` 转成 `ApplicationError`。
Future<List<Solution>> list(
  SolutionQueryRepository repository, {
  String? parent,
}) {
  return _throughRepository(() => repository.list(parent: parent));
}

/// 按 `Target` 查仓储，找到唯一一条方案或抛出分类错误。
Future<Solution> resolve(
  SolutionQueryRepository repository,
  Target target,
) async {
  if (target.kind == TargetKind.id) {
    final solution = await _throughRepository(
      () => repository.get(target.value),
    );
    if (solution == null) {
      throw NotFoundError(target.value);
    }
    return solution;
  }

  final solutions = await _throughRepository(() => repository.list());
  final matches = solutions
      .where((solution) => solution.name == target.value)
      .toList();
  if (matches.isEmpty) {
    throw NotFoundError(target.value);
  }
  if (matches.length > 1) {
    throw AmbiguousError(target.value, matches.length);
  }
  return matches.first;
}

/// 校验新建输入后经仓储写入，返回服务端生成的完整方案。
Future<Solution> create(
  SolutionRepository repository,
  Solution solution,
) async {
  try {
    solution.validateForCreate();
  } on ValidationError catch (error) {
    throw ValidationFailure(error);
  }
  return _throughRepository(() => repository.create(solution));
}

/// 以目标 id 覆盖入参 id 后完整校验，再经仓储整条替换。
Future<Solution> update(
  SolutionRepository repository,
  String id,
  Solution solution,
) async {
  final filled = Solution(
    id: id,
    name: solution.name,
    parent: solution.parent,
    title: solution.title,
    description: solution.description,
    content: solution.content,
  );
  try {
    filled.validate();
  } on ValidationError catch (error) {
    throw ValidationFailure(error);
  }
  return _throughRepository(() => repository.update(id, filled));
}

/// 按已解析出的方案 id 删除这一条。
Future<void> delete(SolutionRepository repository, String id) {
  return _throughRepository(() => repository.delete(id));
}

Future<T> _throughRepository<T>(Future<T> Function() call) async {
  try {
    return await call();
  } on RepositoryError catch (error) {
    throw toApplicationError(error);
  }
}
