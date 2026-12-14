import { describe, expect, it } from "vitest";

import {
  ValidationError,
  criteriaOf,
  isSolution,
  validate,
  validateForCreate,
  type Solution,
} from "../src/index.js";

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
      content: "## 处方",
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
    expect(isSolution({ ...base, description: undefined })).toBe(false);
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
});

describe("validate 与 validateForCreate", () => {
  const valid = {
    id: ID,
    name: "devops-engineering-lifecycle-delivery",
    parent: "devops-engineering",
    title: "工程生命周期交付",
    description: "",
    content: "## 反馈\n",
  };

  it("通过时返回 null，isSolution 与 validate 同口径", () => {
    expect(validate(valid)).toBeNull();
    expect(isSolution(valid)).toBe(true);
    expect(validateForCreate(valid)).toBeNull();
  });

  it("按规则顺序返回第一条 ValidationError", () => {
    const cases: Array<[unknown, string]> = [
      [{ ...valid, id: "" }, "id is required"],
      [{ ...valid, id: "not-a-uuid" }, "id must be a UUID"],
      [{ ...valid, name: "" }, "name is required"],
      [{ ...valid, title: "" }, "title is required"],
      [{ ...valid, description: undefined }, "description is required"],
      [{ ...valid, content: "" }, "content is required"],
      [
        { ...valid, name: "lifecycle-delivery", parent: "devops-engineering" },
        'name must start with parent + "-"',
      ],
    ];

    for (const [value, message] of cases) {
      const error = validate(value);
      expect(error).toBeInstanceOf(ValidationError);
      expect(error?.message).toBe(message);
      expect(error?.name).toBe("ValidationError");
    }
  });

  it("validateForCreate 允许 id 缺省、undefined 或空串", () => {
    const withoutId = { ...valid, id: undefined };
    expect(validateForCreate(withoutId)).toBeNull();
    expect(validateForCreate({ ...valid, id: "" })).toBeNull();
    expect(validateForCreate({ ...valid, id: "not-a-uuid" })?.message).toBe(
      "id must be a UUID",
    );
    expect(validateForCreate({ ...valid, title: "" })?.message).toBe("title is required");
  });
});

describe("criteriaOf", () => {
  it("只提取 ## 反馈 章节里的任务列表条目", () => {
    const content = [
      "## 困境",
      "",
      "- [ ] 困境里的不算。",
      "",
      "## 反馈",
      "",
      "- [ ] 读得到有权限的仓库。",
      "- [x] 改动落在本人分支。",
      "  - [ ] 换人能跑通。",
      "* [X] 星号条目也算。",
      "+ [ ] 加号条目也算。",
      "- 普通列表项不算标准。",
      "",
      "### 指标",
      "",
      "- [ ] 更深标题里的条目仍属于反馈段。",
      "",
      "## 处方",
      "",
      "- [ ] 反馈段之后的也不算。",
    ].join("\n");

    expect(criteriaOf(content)).toEqual([
      "读得到有权限的仓库。",
      "改动落在本人分支。",
      "换人能跑通。",
      "星号条目也算。",
      "加号条目也算。",
      "更深标题里的条目仍属于反馈段。",
    ]);
  });

  it("只认二级标题，没有反馈章节返回空数组", () => {
    expect(criteriaOf("## 困境\n\n- [ ] 不算。\n")).toEqual([]);
    expect(criteriaOf("### 反馈\n\n- [ ] 不算。\n")).toEqual([]);
    expect(criteriaOf("# 反馈\n\n- [ ] 不算。\n")).toEqual([]);
    expect(criteriaOf("")).toEqual([]);
  });
});
