/// 方案存取的 Port：库定义、应用实现、库调用，只做存取、不掺业务规则。
library;

import '../solution.dart';

/// 方案存取的 Port。
abstract interface class SolutionRepository {
  /// 列清单；`parent` 精确过滤，`null` 或空串表示不过滤。
  Future<List<Solution>> list({String? parent});

  /// 按 id 取一条；不存在返回 `null`。
  Future<Solution?> get(String id);

  /// 新建；方案 `id` 可空（空串），缺省由存储端生成。
  Future<Solution> create(Solution solution);

  /// 整条替换；替换语义，id 以入参为准。
  Future<Solution> update(String id, Solution solution);

  /// 只删这一条。
  Future<void> delete(String id);
}
