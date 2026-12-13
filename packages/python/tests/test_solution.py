import pytest

from quanttide_consult import Solution, criteria_of


def test_child_solution_carries_parent():
    solution = Solution(
        name="devops-engineering-lifecycle-delivery",
        parent="devops-engineering",
        title="工程生命周期交付",
        description="把一个工程从规划到监控按阶段逐项交付。",
        content="## 验收\n\n- [ ] 换人能只照手册跑通。\n",
    )

    assert solution.is_valid
    assert solution.criteria == ["换人能只照手册跑通。"]


def test_top_level_solution_has_no_parent():
    solution = Solution(
        name="devops-engineering",
        title="工程交付",
        description="",
        content="## 方案\n",
    )

    assert solution.parent is None
    assert solution.is_valid


def test_validate_requires_fields_and_prefix():
    with pytest.raises(ValueError, match="name is required"):
        Solution(name="", title="标题", description="", content="正文").validate()
    with pytest.raises(ValueError, match="title is required"):
        Solution(name="缺标题", title="", description="", content="正文").validate()
    with pytest.raises(ValueError, match="content is required"):
        Solution(name="缺正文", title="标题", description="", content="").validate()
    with pytest.raises(ValueError, match="name must start with parent"):
        Solution(
            name="lifecycle-delivery",
            parent="devops-engineering",
            title="标题",
            description="",
            content="正文",
        ).validate()


def test_criteria_takes_task_items_only():
    content = (
        "## 验收\n\n- [ ] 读得到有权限的仓库。\n- [x] 改动落在本人分支。\n"
        "  - [ ] 换人能跑通。\n- 普通列表项不算标准。\n"
    )

    assert criteria_of(content) == ["读得到有权限的仓库。", "改动落在本人分支。", "换人能跑通。"]
