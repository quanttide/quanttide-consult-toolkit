# quanttide-consult

咨询管理标准库（TypeScript 包）——咨询管理领域的共享能力。

## 安装

```bash
npm install quanttide-consult
```

## 使用

```ts
import { DOMAIN, VERSION, criteriaOf, isSolution, type Solution } from "quanttide-consult";

console.log(`${DOMAIN} v${VERSION}`);

const solution: Solution = {
  id: "6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f",
  name: "devops-engineering-lifecycle-delivery",
  parent: "devops-engineering",
  title: "工程生命周期交付",
  description: "把一个工程从规划到监控按阶段逐项交付。",
  content: "## 验收\n\n- [ ] 换人能只照手册跑通。\n",
};

isSolution(solution);   // 必填字段与命名前缀
criteriaOf(solution.content); // ["换人能只照手册跑通。"]
```

## 模型

`Solution`：清单里的一条方案。

| 字段 | 类型 | 说明 |
|:--|:--|:--|
| `id` | `string` | 全局唯一标识，UUID，必填 |
| `name` | `string` | 方案唯一标识：顶层用目录名，子方案用 `{parent}-{child}`，如 `devops-engineering-lifecycle-delivery` |
| `parent` | `string?` | 父方案，如 `devops-engineering`；顶层方案为空 |
| `title` | `string` | 方案标题 |
| `description` | `string` | 一句话摘要 |
| `content` | `string` | 正文，Markdown |

## 校验与验收提取

`isSolution(value)` 检查 `id` 是 UUID，`name`、`title`、`content` 非空，且子方案的 `name` 以 `{parent}-` 开头。

`criteriaOf(content)` 从正文的任务列表条目（`- [ ] 原文`）提取验收标准，顺序与正文一致。

## 开发

```bash
npm ci
npm run typecheck
npm test
```

## 许可

[CC BY 4.0](../../LICENSE)
