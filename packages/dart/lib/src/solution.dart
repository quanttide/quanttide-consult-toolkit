/// 方案模型（Solution）——咨询管理领域的一等对象。
///
/// 一个文件夹是一份方案，文件夹里的条目是它的子方案。`id` 是全局唯一标识（UUID），
/// `name` 是方案名：顶层用目录名，子方案用 `{parent}-{child}`；`parent` 指回父方案。
/// 正文是 Markdown，按 需求 → 意图 → 方案 → 验收 四段组织。
library;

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
  factory Solution.fromJson(Map<String, dynamic> json) {
    final parent = json['parent'];
    return Solution(
      id: '${json['id'] ?? ''}',
      name: '${json['name'] ?? ''}',
      title: '${json['title'] ?? ''}',
      description: '${json['description'] ?? ''}',
      content: '${json['content'] ?? ''}',
      parent: parent is String && parent.isNotEmpty ? parent : null,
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

  /// Markdown 正文：需求、意图、方案、验收四段。
  final String content;

  /// 必填字段与命名前缀是否齐备。
  bool get isValid {
    try {
      validate();
    } on ArgumentError {
      return false;
    }
    return true;
  }

  /// 必填字段缺一个、id 不是 UUID、或子方案名前缀不对就抛 `ArgumentError`。
  void validate() {
    if (id.isEmpty) {
      throw ArgumentError('id is required');
    }
    if (!_uuid.hasMatch(id)) {
      throw ArgumentError('id must be a UUID');
    }
    if (name.isEmpty) {
      throw ArgumentError('name is required');
    }
    if (title.isEmpty) {
      throw ArgumentError('title is required');
    }
    if (content.isEmpty) {
      throw ArgumentError('content is required');
    }
    final p = parent;
    if (p != null && p.isNotEmpty && !name.startsWith('$p-')) {
      throw ArgumentError('name must start with parent + "-"');
    }
  }

  /// 验收标准原文，顺序与正文一致。
  List<String> get criteria => criteriaOf(content);
}

/// 正文里的任务列表条目：一条一个验收标准，判定记录按原文落 key。
final RegExp _taskItem = RegExp(
  r'^\s*[-*+]\s+\[[ xX]\]\s+(.+?)[ \t]*$',
  multiLine: true,
);

/// UUID 形状：8-4-4-4-12 位十六进制。
final RegExp _uuid = RegExp(
  r'^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$',
);

/// 从正文里取出验收标准原文，顺序与正文一致。
///
/// 验收标准不单独存字段——它住在正文“验收”段的任务列表条目里（`- [ ] 原文`），
/// 所以标准改了原文，按旧原文落下的判定不再计数。
List<String> criteriaOf(String content) => [
  for (final match in _taskItem.allMatches(content)) match.group(1)!,
];
