# quanttide-consult

咨询管理标准库（TypeScript 包）——咨询管理领域的共享能力，也是 Solution Management SDK；Domain 管模型与校验，Application 管存取 Port、定位与错误转换。

## 安装

```bash
npm install quanttide-consult
```

## 使用

```ts
import {
  DOMAIN,
  VERSION,
  criteriaOf,
  isSolution,
  type Solution,
} from "quanttide-consult";

console.log(`${DOMAIN} v${VERSION}`);

const solution: Solution = {
  id: "6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f",
  name: "devops-engineering-lifecycle-delivery",
  parent: "devops-engineering",
  title: "工程生命周期交付",
  description: "把一个工程从规划到监控按阶段逐项交付。",
  content: "## 反馈\n\n- [ ] 换人能只照手册跑通。\n",
};

isSolution(solution); // 必填字段与命名前缀
criteriaOf(solution.content); // ["换人能只照手册跑通。"]
```

应用层实现 `SolutionRepository` Port 后，可直接复用定位与写入操作：

```ts
import { resolve, parseTarget, update, type SolutionRepository } from "quanttide-consult";

const solution = await resolve(repo as SolutionRepository, parseTarget("devops-engineering"));
const updated = await update(repo as SolutionRepository, solution.id, {
  name: "devops-engineering",
  title: "工程交付",
  description: "从规划到监控的工程全流程规范。",
  content: "## 处方\n",
});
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
| `content` | `string` | 正文，Markdown，按困境、原因、处方、反馈四段组织 |

## 校验与验收提取

`validate(value)` / `isSolution(value)` 检查 `id` 是 UUID，`name`、`title`、`content` 非空，`description` 为字符串，且子方案的 `name` 以 `{parent}-` 开头。新建输入用 `validateForCreate(value)`，允许 `id` 缺省。

`criteriaOf(content)` 只从正文 `## 反馈` 章节提取任务列表条目（`- [ ] 原文`），顺序与正文一致；到下一个 `#` / `##` 标题结束，`###` 等更深标题仍属于反馈段。

## 应用层

- `SolutionRepository`：`list` / `get` / `create` / `update` / `delete` 五方法 Port，`update` 是整条替换语义。
- `resolve` / `create` / `update` / `deleteSolution`：应用操作，校验后经仓储执行，失败统一 reject `ApplicationError` 子类。
- `parseTarget`：UUID 形状归 `id`，其余归 `name`。
- 错误：`RepositoryError` 三子类由仓储实现抛出，`toApplicationError` 转成 `ApplicationError` 子类。

完整契约见 [API 参考](../../docs/api-references/typescript.md)。

## 开发

```bash
npm ci
npm run typecheck
npm test
```

## 许可

[CC BY 4.0](../../LICENSE)
