/// 应用层错误：仓储 Port 错误、应用层唯一错误类型与单向转换。
library;

import '../solution.dart';

/// 仓储 Port 的错误类型：实现方用它报告存取失败，SDK 负责转成 `ApplicationError`。
sealed class RepositoryError implements Exception {
  const RepositoryError();
}

/// 目标不存在。
final class RepositoryNotFoundError extends RepositoryError {
  /// 构造一条“目标不存在”错误。
  const RepositoryNotFoundError(this.id);

  /// 不存在的方案 id。
  final String id;

  @override
  String toString() => '没有方案：$id';
}

/// 数据面返回了非成功响应，且不属于资源不存在或服务不可用。
final class RepositoryRejectedError extends RepositoryError {
  /// 构造一条“数据面拒绝”错误。
  const RepositoryRejectedError(this.message, {this.status});

  /// 数据面返回的说明。
  final String message;

  /// 可选的底层状态码；仅用于诊断，不构成业务语义。
  final int? status;

  @override
  String toString() =>
      status == null ? '服务端拒绝：$message' : '服务端回了 $status：$message';
}

/// 连不上数据面或响应读不了。
final class RepositoryUnavailableError extends RepositoryError {
  /// 构造一条“数据面不可用”错误。
  const RepositoryUnavailableError(this.message);

  /// 失败原因。
  final String message;

  @override
  String toString() => '连不上服务端：$message';
}

/// Application 层唯一的错误类型：定位失败、名称撞车、仓储透传与领域校验。
sealed class ApplicationError implements Exception {
  const ApplicationError();
}

/// 定位不到方案。
final class NotFoundError extends ApplicationError {
  /// 构造一条“定位不到”错误。
  const NotFoundError(this.target);

  /// 定位用的目标：id 或 name。
  final String target;

  @override
  String toString() => '没有方案：$target';
}

/// 按 name 定位撞了多条。
final class AmbiguousError extends ApplicationError {
  /// 构造一条“名称撞车”错误。
  const AmbiguousError(this.name, this.count);

  /// 撞车的方案名。
  final String name;

  /// 命中条数。
  final int count;

  @override
  String toString() => 'name「$name」对上 $count 条方案，改用 id';
}

/// 仓储错误透传。
final class RepositoryFailure extends ApplicationError {
  /// 构造一条仓储透传错误。
  const RepositoryFailure(this.repositoryError);

  /// 底层仓储错误。
  final RepositoryError repositoryError;

  @override
  String toString() => repositoryError.toString();
}

/// 进仓储前领域校验失败。
final class ValidationFailure extends ApplicationError {
  /// 构造一条领域校验失败错误。
  const ValidationFailure(this.validationError);

  /// 底层领域校验错误。
  final ValidationError validationError;

  @override
  String toString() => '方案不合规：$validationError';
}

/// `RepositoryError` 到 `ApplicationError` 的单向转换。
ApplicationError toApplicationError(RepositoryError error) {
  return switch (error) {
    RepositoryNotFoundError(:final id) => NotFoundError(id),
    RepositoryRejectedError() => RepositoryFailure(error),
    RepositoryUnavailableError() => RepositoryFailure(error),
  };
}
