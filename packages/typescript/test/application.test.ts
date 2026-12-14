import { describe, expect, it, vi } from "vitest";

import {
  AmbiguousError,
  ApplicationError,
  NotFoundError,
  RepositoryError,
  RepositoryFailure,
  RepositoryNotFoundError,
  RepositoryRejectedError,
  RepositoryUnavailableError,
  ValidationFailure,
  create,
  deleteSolution,
  parseTarget,
  resolve,
  toApplicationError,
  update,
  type Solution,
  type SolutionRepository,
} from "../src/index.js";

const ID = "6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f";
const OTHER_ID = "75439bbd-6949-40b3-955c-c9ded90be30c";

function solution(overrides: Partial<Solution> = {}): Solution {
  return {
    id: ID,
    name: "devops-engineering",
    title: "工程交付",
    description: "从规划到监控的工程全流程规范。",
    content: "## 反馈\n",
    ...overrides,
  };
}

function repository(overrides: Partial<SolutionRepository> = {}): SolutionRepository {
  return {
    list: vi.fn(async () => []),
    get: vi.fn(async () => null),
    create: vi.fn(async (input) => solution({ ...input, id: ID })),
    update: vi.fn(async (_id, input) => solution({ ...input, id: _id })),
    delete: vi.fn(async () => {}),
    ...overrides,
  };
}

describe("错误类型与转换", () => {
  it("错误类 name 固定为类名，文案与契约一致", () => {
    const notFound = new RepositoryNotFoundError("vibe-coding");
    expect(notFound.name).toBe("RepositoryNotFoundError");
    expect(notFound.message).toBe("没有方案：vibe-coding");

    const rejectedWithStatus = new RepositoryRejectedError("id 已存在", 409);
    expect(rejectedWithStatus.name).toBe("RepositoryRejectedError");
    expect(rejectedWithStatus.status).toBe(409);
    expect(rejectedWithStatus.message).toBe("服务端回了 409：id 已存在");

    const rejected = new RepositoryRejectedError("字段不全");
    expect(rejected.message).toBe("服务端拒绝：字段不全");

    const unavailable = new RepositoryUnavailableError("超时");
    expect(unavailable.message).toBe("连不上服务端：超时");
  });

  it("toApplicationError 单向转换三种仓储错误", () => {
    const notFound = toApplicationError(new RepositoryNotFoundError("vibe-coding"));
    expect(notFound).toBeInstanceOf(NotFoundError);
    expect(notFound.name).toBe("NotFoundError");
    expect((notFound as NotFoundError).target).toBe("vibe-coding");

    const rejected = new RepositoryRejectedError("id 已存在", 409);
    const failure = toApplicationError(rejected);
    expect(failure).toBeInstanceOf(RepositoryFailure);
    expect(failure.name).toBe("RepositoryFailure");
    expect((failure as RepositoryFailure).repositoryError).toBe(rejected);
    expect(failure.message).toBe("服务端回了 409：id 已存在");

    const unavailable = new RepositoryUnavailableError("超时");
    const unavailableFailure = toApplicationError(unavailable);
    expect(unavailableFailure).toBeInstanceOf(RepositoryFailure);
    expect((unavailableFailure as RepositoryFailure).repositoryError).toBe(unavailable);
  });
});

describe("Target 与 parseTarget", () => {
  it("UUID 形状归 id，其余归 name", () => {
    expect(parseTarget(ID)).toEqual({ kind: "id", value: ID });
    expect(parseTarget("devops-engineering")).toEqual({
      kind: "name",
      value: "devops-engineering",
    });
    expect(parseTarget("")).toEqual({ kind: "name", value: "" });
  });
});

describe("resolve", () => {
  it("按 id 取到方案，get 返回 null 时 NotFound", async () => {
    const found = solution();
    const repo = repository({ get: vi.fn(async () => found) });
    await expect(resolve(repo, { kind: "id", value: ID })).resolves.toEqual(found);

    const missing = repository({ get: vi.fn(async () => null) });
    await expect(resolve(missing, { kind: "id", value: ID })).rejects.toMatchObject({
      name: "NotFoundError",
      target: ID,
      message: `没有方案：${ID}`,
    });
  });

  it("按 name 过滤：唯一成功，零条 NotFound，多条 Ambiguous", async () => {
    const one = solution();
    const unique = repository({ list: vi.fn(async () => [one]) });
    await expect(
      resolve(unique, { kind: "name", value: one.name }),
    ).resolves.toEqual(one);

    const none = repository({ list: vi.fn(async () => [solution({ name: "other" })]) });
    await expect(resolve(none, { kind: "name", value: one.name })).rejects.toBeInstanceOf(
      NotFoundError,
    );

    const many = repository({
      list: vi.fn(async () => [one, solution({ id: OTHER_ID })]),
    });
    await expect(resolve(many, { kind: "name", value: one.name })).rejects.toMatchObject({
      name: "AmbiguousError",
      solutionName: one.name,
      count: 2,
      message: `name「${one.name}」对上 2 条方案，改用 id`,
    });
  });

  it("仓储错误经 toApplicationError 透传，未知异常原样透传", async () => {
    const rejected = repository({
      get: vi.fn(async () => {
        throw new RepositoryRejectedError("坏了", 500);
      }),
    });
    const failure = await resolve(rejected, { kind: "id", value: ID }).catch((e) => e);
    expect(failure).toBeInstanceOf(RepositoryFailure);
    expect(failure).toBeInstanceOf(ApplicationError);

    const unknown = new Error("boom");
    const broken = repository({
      get: vi.fn(async () => {
        throw unknown;
      }),
    });
    const error = await resolve(broken, { kind: "id", value: ID }).catch((e) => e);
    expect(error).toBe(unknown);
    expect(error).not.toBeInstanceOf(ApplicationError);
  });
});

describe("create", () => {
  it("校验失败回 ValidationFailure 且不调仓储", async () => {
    const repo = repository();
    await expect(
      create(repo, {
        name: "vibe-coding",
        title: "",
        description: "",
        content: "## 处方\n",
      }),
    ).rejects.toMatchObject({
      name: "ValidationFailure",
      message: "方案不合规：title is required",
    });
    expect(repo.create).not.toHaveBeenCalled();
  });

  it("新建允许 id 缺省，返回仓储给出的完整方案", async () => {
    const created = solution({ name: "vibe-coding", title: "AI 编程" });
    const repo = repository({ create: vi.fn(async () => created) });
    const result = await create(repo, {
      name: "vibe-coding",
      title: "AI 编程",
      description: "",
      content: "## 处方\n",
    });
    expect(result).toEqual(created);
    expect(repo.create).toHaveBeenCalledWith({
      name: "vibe-coding",
      title: "AI 编程",
      description: "",
      content: "## 处方\n",
    });
  });

  it("仓储错误转成 ApplicationError", async () => {
    const repo = repository({
      create: vi.fn(async () => {
        throw new RepositoryRejectedError("id 已存在", 409);
      }),
    });
    await expect(
      create(repo, {
        name: "vibe-coding",
        title: "AI 编程",
        description: "",
        content: "## 处方\n",
      }),
    ).rejects.toBeInstanceOf(RepositoryFailure);
  });
});

describe("update", () => {
  it("以目标 id 覆盖入参 id，不修改调用方对象", async () => {
    const input = {
      id: "ignored-id",
      name: "devops-engineering",
      title: "工程交付",
      description: "",
      content: "## 处方\n",
    };
    const updated = solution();
    const repo = repository({ update: vi.fn(async () => updated) });

    const result = await update(repo, ID, input);
    expect(result).toEqual(updated);
    expect(input.id).toBe("ignored-id");
    expect(repo.update).toHaveBeenCalledWith(ID, { ...input, id: ID });
  });

  it("目标 id 不是 UUID 时回 ValidationFailure，不发请求", async () => {
    const repo = repository();
    await expect(
      update(repo, "not-a-uuid", {
        name: "devops-engineering",
        title: "工程交付",
        description: "",
        content: "## 处方\n",
      }),
    ).rejects.toMatchObject({
      name: "ValidationFailure",
      message: "方案不合规：id must be a UUID",
    });
    expect(repo.update).not.toHaveBeenCalled();
  });

  it("仓储拒绝转成 RepositoryFailure", async () => {
    const repo = repository({
      update: vi.fn(async () => {
        throw new RepositoryRejectedError("字段不全", 400);
      }),
    });
    await expect(
      update(repo, ID, {
        name: "devops-engineering",
        title: "工程交付",
        description: "",
        content: "## 处方\n",
      }),
    ).rejects.toBeInstanceOf(RepositoryFailure);
  });
});

describe("deleteSolution", () => {
  it("成功时 resolve undefined", async () => {
    const repo = repository();
    await expect(deleteSolution(repo, ID)).resolves.toBeUndefined();
    expect(repo.delete).toHaveBeenCalledWith(ID);
  });

  it("仓储 NotFound 转成 NotFoundError，未知道异常原样透传", async () => {
    const missing = repository({
      delete: vi.fn(async () => {
        throw new RepositoryNotFoundError(ID);
      }),
    });
    await expect(deleteSolution(missing, ID)).rejects.toMatchObject({
      name: "NotFoundError",
      target: ID,
    });

    const unknown = new Error("boom");
    const broken = repository({
      delete: vi.fn(async () => {
        throw unknown;
      }),
    });
    const error = await deleteSolution(broken, ID).catch((e) => e);
    expect(error).toBe(unknown);
  });
});
