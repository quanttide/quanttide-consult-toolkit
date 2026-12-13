import { describe, expect, it } from "vitest";

import type { Solution } from "../src/index.js";

describe("Solution 模型", () => {
  it("子方案带 parent，按 name / parent / title / description / content 构造", () => {
    const solution = {
      name: "devops-engineering-lifecycle-delivery",
      parent: "devops-engineering",
      title: "工程生命周期交付",
      description: "把一个工程从规划到监控按阶段逐项交付。",
      content: "1. 收集\n2. 整理",
    } satisfies Solution;

    expect(solution.name).toBe("devops-engineering-lifecycle-delivery");
    expect(solution.parent).toBe("devops-engineering");
    expect(solution.title).toBe("工程生命周期交付");
    expect(solution.description).toContain("规划到监控");
    expect(solution.content).toContain("整理");
  });

  it("顶层方案可以不带 parent", () => {
    const solution: Solution = {
      name: "devops-engineering",
      title: "工程交付",
      description: "从规划到监控的工程全流程规范。",
      content: "## 方案",
    };

    expect(solution.parent).toBeUndefined();
  });
});
