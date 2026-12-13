"""方案模型（Solution）——咨询管理领域的一等对象。

一个文件夹是一份方案，文件夹里的条目是它的子方案。``id`` 是全局唯一标识（UUID），
``name`` 是方案名：顶层用目录名，子方案用 ``{parent}-{child}``；``parent`` 指回父方案。
正文是 Markdown，按 需求 → 意图 → 方案 → 验收 四段组织。
"""

from __future__ import annotations

import re
from collections.abc import Mapping
from dataclasses import dataclass

# 正文里的任务列表条目：一条一个验收标准，判定记录按原文落 key
_TASK_ITEM = re.compile(r"^\s*[-*+]\s+\[[ xX]\]\s+(.+?)[ \t]*$")
_UUID = re.compile(
    r"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$", re.IGNORECASE
)


@dataclass(frozen=True)
class Solution:
    """一个咨询解决方案：标识、父方案、标题、一句话描述与 Markdown 正文。"""

    #: 全局唯一标识，UUID。
    id: str
    #: 本方案唯一标识：顶层用目录名，子方案用 ``{parent}-{child}``。
    name: str
    #: 方案标题。
    title: str
    #: 一句话摘要。
    description: str
    #: Markdown 正文：需求、意图、方案、验收四段。
    content: str
    #: 父方案；顶层方案为空。
    parent: str | None = None

    @classmethod
    def from_dict(cls, row: Mapping[str, object]) -> Solution:
        """从 JSON 对象解析。"""
        parent = row.get("parent")
        return cls(
            id=str(row.get("id") or ""),
            name=str(row.get("name") or ""),
            title=str(row.get("title") or ""),
            description=str(row.get("description") or ""),
            content=str(row.get("content") or ""),
            parent=str(parent) if parent else None,
        )

    @property
    def is_valid(self) -> bool:
        """必填字段与命名前缀是否齐备。"""
        try:
            self.validate()
        except ValueError:
            return False
        return True

    def validate(self) -> None:
        """必填字段缺一个、id 不是 UUID、或子方案名前缀不对就抛 ``ValueError``。"""
        if not self.id:
            raise ValueError("id is required")
        if not _UUID.match(self.id):
            raise ValueError("id must be a UUID")
        if not self.name:
            raise ValueError("name is required")
        if not self.title:
            raise ValueError("title is required")
        if not self.content:
            raise ValueError("content is required")
        if self.parent and not self.name.startswith(f"{self.parent}-"):
            raise ValueError('name must start with parent + "-"')

    @property
    def criteria(self) -> list[str]:
        """验收标准原文，顺序与正文一致。"""
        return criteria_of(self.content)


def criteria_of(content: str) -> list[str]:
    """从正文里取出验收标准原文，顺序与正文一致。

    验收标准不单独存字段——它住在正文“验收”段的任务列表条目里（``- [ ] 原文``），
    所以标准改了原文，按旧原文落下的判定不再计数。
    """
    out: list[str] = []
    for line in content.splitlines():
        match = _TASK_ITEM.match(line)
        if match:
            out.append(match.group(1))
    return out
