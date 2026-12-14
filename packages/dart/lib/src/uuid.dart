/// UUID 形状：8-4-4-4-12 位十六进制。
final RegExp _uuidPattern = RegExp(
  r'^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$',
);

/// 是否 UUID 形状；领域校验与目标定位共用同一份规则。
bool isUuid(String value) => _uuidPattern.hasMatch(value);
