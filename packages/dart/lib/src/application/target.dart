/// 应用层的对象定位值对象：只做分类、不做查询。
library;

import '../uuid.dart';

/// 目标类型。
enum TargetKind { id, name }

/// 表达“用户想通过什么标识找方案”的纯数据值对象。
final class Target {
  /// 构造一个目标。
  const Target(this.kind, this.value);

  /// 目标类型：id 或 name。
  final TargetKind kind;

  /// 原始目标值。
  final String value;
}

/// 只负责分类：UUID 形状归 `TargetKind.id`，其余归 `TargetKind.name`；
/// 不查询、不判断存在性。
Target parseTarget(String value) {
  return Target(isUuid(value) ? TargetKind.id : TargetKind.name, value);
}
