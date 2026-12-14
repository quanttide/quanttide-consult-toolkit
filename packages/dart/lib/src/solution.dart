/// 方案模型（Solution）——咨询管理领域的一等对象。
///
/// 一个文件夹是一份方案，文件夹里的条目是它的子方案。`id` 是全局唯一标识（UUID），
/// `name` 是方案名：顶层用目录名，子方案用 `{parent}-{child}`；`parent` 指回父方案。
/// 正文是 Markdown，按 困境 → 原因 → 处方 → 反馈 四段组织。
library;

import 'uuid.dart';

/// 一个咨询解决方案：全局标识、方案名、父方案、标题、一句话描述与 Markdown 正文。
class Solution {
  /// 构造一份方案。
  const Solution({
    required this.id,
    required this.name,
    required this.title,
    required this.description,
    required this.content,
    this.parent,
  });

  /// 从 JSON 对象解析。
  ///
  /// 文本字段缺失或为 `null` 时取空串，非字符串抛 `FormatException`；
  /// `parent` 缺失、为 `null`、空串或非字符串都归 `null`。
  factory Solution.fromJson(Map<String, dynamic> json) {
    return Solution(
      id: _stringField(json, 'id'),
      name: _stringField(json, 'name'),
      title: _stringField(json, 'title'),
      description: _stringField(json, 'description'),
      content: _stringField(json, 'content'),
      parent: _parentField(json['parent']),
    );
  }

  /// 全局唯一标识，UUID。
  final String id;

  /// 本方案唯一标识：顶层用目录名，子方案用 `{parent}-{child}`。
  final String name;

  /// 父方案；顶层方案为 `null`。
  final String? parent;

  /// 方案标题。
  final String title;

  /// 一句话摘要。
  final String description;

  /// Markdown 正文：困境、原因、处方、反馈四段。
  final String content;

  /// 转成 JSON 对象；`parent` 为 `null` 时省略该字段。
  Map<String, dynamic> toJson() {
    final row = <String, dynamic>{'id': id, 'name': name};
    final p = parent;
    if (p != null) {
      row['parent'] = p;
    }
    row['title'] = title;
    row['description'] = description;
    row['content'] = content;
    return row;
  }

  /// 是否是子方案：`parent` 非空。
  bool get isChild {
    final p = parent;
    return p != null && p.isNotEmpty;
  }

  /// 必填字段与命名前缀是否齐备。
  bool get isValid {
    try {
      validate();
    } on ArgumentError {
      return false;
    }
    return true;
  }

  /// 必填字段缺一个、id 不是 UUID、或子方案名前缀不对就抛 `ValidationError`。
  void validate() {
    if (id.isEmpty) {
      throw ValidationError('id is required');
    }
    if (!isUuid(id)) {
      throw ValidationError('id must be a UUID');
    }
    _validateFields();
  }

  /// 新建前校验：id 可为空串（缺省由存储端生成），非空时必须是 UUID，其余字段同 `validate`。
  void validateForCreate() {
    if (id.isNotEmpty && !isUuid(id)) {
      throw ValidationError('id must be a UUID');
    }
    _validateFields();
  }

  void _validateFields() {
    if (name.isEmpty) {
      throw ValidationError('name is required');
    }
    if (title.isEmpty) {
      throw ValidationError('title is required');
    }
    if (content.isEmpty) {
      throw ValidationError('content is required');
    }
    final p = parent;
    if (p != null && p.isNotEmpty && !name.startsWith('$p-')) {
      throw ValidationError('name must start with parent + "-"');
    }
  }

  /// 验收标准原文，顺序与正文一致。
  List<String> get criteria => criteriaOf(content);
}

/// 领域校验失败：原因文案与校验规则一一对应。
class ValidationError extends ArgumentError {
  /// 构造一条校验失败。
  ValidationError(String message) : super(message);

  @override
  String toString() => '$message';
}

String _stringField(Map<String, dynamic> json, String key) {
  final value = json[key];
  if (value == null) {
    return '';
  }
  if (value is String) {
    return value;
  }
  throw FormatException('$key must be a string');
}

String? _parentField(Object? value) {
  return value is String && value.isNotEmpty ? value : null;
}

/// 正文里的任务列表条目：一条一个验收标准，判定记录按原文落 key。
final RegExp _taskItem = RegExp(r'^\s*[-*+]\s+\[[ xX]\]\s+(.+?)[ \t]*$');

/// 从正文“反馈”段（二级标题 `## 反馈` 所属章节）取出验收标准原文，顺序与正文一致。
///
/// 章节到下一个同级或更高级标题（`#` 或 `##`）为止，`###` 等更深标题及其条目仍属于反馈段；
/// 没有反馈章节时返回空列表。
/// 验收标准不单独存字段——它住在正文“反馈”段的任务列表条目里（`- [ ] 原文`），
/// 所以标准改了原文，按旧原文落下的判定不再计数。
List<String> criteriaOf(String content) {
  final out = <String>[];
  var inFeedback = false;
  for (final rawLine in content.split('\n')) {
    final line = rawLine.endsWith('\r')
        ? rawLine.substring(0, rawLine.length - 1)
        : rawLine;
    final heading = _parseHeading(line);
    if (heading != null) {
      if (heading.level <= 2) {
        inFeedback = heading.level == 2 && heading.title == '反馈';
      }
      continue;
    }
    if (!inFeedback) {
      continue;
    }
    final match = _taskItem.firstMatch(line);
    if (match != null) {
      out.add(match.group(1)!);
    }
  }
  return out;
}

({int level, String title})? _parseHeading(String line) {
  final trimmed = line.trimLeft();
  if (!trimmed.startsWith('#')) {
    return null;
  }
  var level = 0;
  while (level < trimmed.length && trimmed[level] == '#') {
    level++;
  }
  if (level > 6) {
    return null;
  }
  final rest = trimmed.substring(level);
  if (rest.isNotEmpty && rest[0] != ' ' && rest[0] != '\t') {
    return null;
  }
  return (level: level, title: rest.trim());
}
