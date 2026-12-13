# quanttide-consult

咨询管理标准库（Python 包）——咨询管理领域的共享能力。

## 安装

```bash
uv add quanttide-consult
```

## 使用

```python
from quanttide_consult import DOMAIN, VERSION, Solution, criteria_of

print(f"{DOMAIN} v{VERSION}")

solution = Solution(
    id="6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f",
    name="devops-engineering-lifecycle-delivery",
    parent="devops-engineering",
    title="工程生命周期交付",
    description="把一个工程从规划到监控按阶段逐项交付。",
    content="## 验收\n\n- [ ] 换人能只照手册跑通。\n",
)

solution.validate()
criteria_of(solution.content)  # ['换人能只照手册跑通。']
```

## 模型

`Solution`：一份方案。

| 字段 | 类型 | 说明 |
|:--|:--|:--|
| `id` | `str` | 全局唯一标识，UUID |
| `name` | `str` | 方案唯一标识：顶层用目录名，子方案用 `{parent}-{child}` |
| `parent` | `str \| None` | 父方案；顶层方案为 `None` |
| `title` | `str` | 方案标题 |
| `description` | `str` | 一句话摘要 |
| `content` | `str` | 正文，Markdown |

`is_valid` / `validate()` 检查 `id` 为 UUID、必填字段与子方案名前缀；`criteria` / `criteria_of` 从正文任务列表提取验收标准。

## 开发

```bash
uv sync
uv run pytest
```

## 许可

[CC BY 4.0](../../LICENSE)
