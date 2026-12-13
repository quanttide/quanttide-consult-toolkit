import { describe, expect, it } from "vitest";

import { criteriaOf, isSolution, type Solution } from "../src/index.js";

const ID = "6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f";

describe("Solution 模型", () => {
  it("子方案带 parent，按 id / name / parent / title / description / content 构造", () => {
    const solution = {
      id: ID,
      name: "devops-engineering-lifecycle-delivery",
      parent: "devops-engineering",
      title: "工程生命周期交付",
      description: "把一个工程从规划到监控按阶段逐项交付。",
      content: "1. 收集\n2. 整理",
    } satisfies Solution;

    expect(solution.id).toBe(ID);
    expect(solution.name).toBe("devops-engineering-lifecycle-delivery");
    expect(solution.parent).toBe("devops-engineering");
    expect(isSolution(solution)).toBe(true);
  });

  it("顶层方案可以不带 parent", () => {
    const solution: Solution = {
      id: ID,
      name: "devops-engineering",
      title: "工程交付",
      description: "从规划到监控的工程全流程规范。",
      content: "## 方案",
    };

    expect(solution.parent).toBeUndefined();
    expect(isSolution(solution)).toBe(true);
  });

  it("必填字段缺一个、id 不是 UUID 或前缀不对就不算方案", () => {
    const base = { id: ID, name: "方案", title: "标题", description: "", content: "正文" };

    expect(isSolution({ ...base, id: "" })).toBe(false);
    expect(isSolution({ ...base, id: "not-a-uuid" })).toBe(false);
    expect(isSolution({ ...base, name: "" })).toBe(false);
    expect(isSolution({ ...base, title: "" })).toBe(false);
    expect(isSolution({ ...base, content: "" })).toBe(false);
    expect(
      isSolution({
        ...base,
        name: "lifecycle-delivery",
        parent: "devops-engineering",
      }),
    ).toBe(false);
    expect(isSolution(null)).toBe(false);
  });

  it("只把任务列表条目当验收标准", () => {
    const content =
      "## 验收\n\n- [ ] 读得到有权限的仓库。\n- [x] 改动落在本人分支。\n  - [ ] 换人能跑通。\n- 普通列表项不算标准。\n";

    expect(criteriaOf(content)).toEqual([
      "读得到有权限的仓库。",
      "改动落在本人分支。",
      "换人能跑通。",
    ]);
  });
});
