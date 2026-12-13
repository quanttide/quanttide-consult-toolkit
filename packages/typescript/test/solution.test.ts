import { describe, expect, it } from "vitest";

import type { Solution } from "../src/index.js";

describe("Solution 模型", () => {
  it("按 name / title / description / content 构造", () => {
    const solution = {
      name: "software-engineering",
      title: "软件工程",
      description: "追求可控的技术债务。",
      content: "1. 收集\n2. 整理",
    } satisfies Solution;

    expect(solution.name).toBe("software-engineering");
    expect(solution.title).toBe("软件工程");
    expect(solution.description).toContain("技术债务");
    expect(solution.content).toContain("整理");
  });
});
