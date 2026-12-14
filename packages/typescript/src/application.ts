/**
 * 应用层：方案存取 Port、应用错误与目标定位。
 *
 * 纯逻辑不碰 HTTP、不碰存储；访问数据面的操作返回 Promise。
 */
import {
  ValidationError,
  validate,
  validateForCreate,
  type Solution,
  type SolutionInput,
} from "./solution.js";
import { isUuid } from "./uuid.js";

/** 仓储 Port 的错误类型：实现方用它报告存取失败，SDK 负责转成 ApplicationError。 */
export abstract class RepositoryError extends Error {
  protected constructor(message: string) {
    super(message);
    this.name = "RepositoryError";
  }
}

export class RepositoryNotFoundError extends RepositoryError {
  readonly id: string;

  constructor(id: string) {
    super(`没有方案：${id}`);
    this.name = "RepositoryNotFoundError";
    this.id = id;
  }
}

export class RepositoryRejectedError extends RepositoryError {
  readonly status?: number;

  constructor(message: string, status?: number) {
    super(
      status !== undefined
        ? `服务端回了 ${status}：${message}`
        : `服务端拒绝：${message}`,
    );
    this.name = "RepositoryRejectedError";
    this.status = status;
  }
}

export class RepositoryUnavailableError extends RepositoryError {
  constructor(message: string) {
    super(`连不上服务端：${message}`);
    this.name = "RepositoryUnavailableError";
  }
}

/** 方案存取的 Port：库定义、应用实现、库调用，只做存取、不掺业务规则。 */
export interface SolutionRepository {
  list(parent?: string): Promise<Solution[]>;
  get(id: string): Promise<Solution | null>;
  create(solution: SolutionInput): Promise<Solution>;
  update(id: string, solution: SolutionInput): Promise<Solution>;
  delete(id: string): Promise<void>;
}

/** Application 层唯一的错误类型：定位失败、名称撞车、仓储透传与领域校验。 */
export abstract class ApplicationError extends Error {
  protected constructor(message: string) {
    super(message);
    this.name = "ApplicationError";
  }
}

export class NotFoundError extends ApplicationError {
  readonly target: string;

  constructor(target: string) {
    super(`没有方案：${target}`);
    this.name = "NotFoundError";
    this.target = target;
  }
}

export class AmbiguousError extends ApplicationError {
  readonly solutionName: string;
  readonly count: number;

  constructor(solutionName: string, count: number) {
    super(`name「${solutionName}」对上 ${count} 条方案，改用 id`);
    this.name = "AmbiguousError";
    this.solutionName = solutionName;
    this.count = count;
  }
}

export class RepositoryFailure extends ApplicationError {
  readonly repositoryError: RepositoryError;

  constructor(repositoryError: RepositoryError) {
    super(repositoryError.message);
    this.name = "RepositoryFailure";
    this.repositoryError = repositoryError;
  }
}

export class ValidationFailure extends ApplicationError {
  readonly validationError: ValidationError;

  constructor(validationError: ValidationError) {
    super(`方案不合规：${validationError.message}`);
    this.name = "ValidationFailure";
    this.validationError = validationError;
  }
}

/** RepositoryError 到 ApplicationError 的单向转换。 */
export function toApplicationError(error: RepositoryError): ApplicationError {
  if (error instanceof RepositoryNotFoundError) {
    return new NotFoundError(error.id);
  }
  return new RepositoryFailure(error);
}

/** 对象定位值对象：表达“用户想通过什么标识找方案”，只做分类、不做查询。 */
export type Target =
  | { kind: "id"; value: string }
  | { kind: "name"; value: string };

/** 只负责分类：UUID 形状归 "id"，其余归 "name"；不查询、不判断存在性。 */
export function parseTarget(value: string): Target {
  return isUuid(value) ? { kind: "id", value } : { kind: "name", value };
}

async function throughRepository<T>(call: () => Promise<T>): Promise<T> {
  try {
    return await call();
  } catch (error) {
    if (error instanceof RepositoryError) {
      throw toApplicationError(error);
    }
    throw error;
  }
}

/** 按 Target 查仓储，找到唯一一条方案或 reject 分类错误。 */
export async function resolve(
  repository: SolutionRepository,
  target: Target,
): Promise<Solution> {
  if (target.kind === "id") {
    const solution = await throughRepository(() => repository.get(target.value));
    if (solution === null) throw new NotFoundError(target.value);
    return solution;
  }

  const solutions = await throughRepository(() => repository.list());
  const matches = solutions.filter((solution) => solution.name === target.value);
  if (matches.length === 0) throw new NotFoundError(target.value);
  if (matches.length > 1) throw new AmbiguousError(target.value, matches.length);
  return matches[0];
}

/** 校验新建输入后经仓储写入，resolve 服务端生成的完整方案。 */
export async function create(
  repository: SolutionRepository,
  solution: SolutionInput,
): Promise<Solution> {
  const invalid = validateForCreate(solution);
  if (invalid) throw new ValidationFailure(invalid);
  return throughRepository(() => repository.create(solution));
}

/** 以目标 id 覆盖入参 id 后完整校验，再经仓储整条替换。 */
export async function update(
  repository: SolutionRepository,
  id: string,
  solution: SolutionInput,
): Promise<Solution> {
  const filled: Solution = { ...solution, id };
  const invalid = validate(filled);
  if (invalid) throw new ValidationFailure(invalid);
  return throughRepository(() => repository.update(id, filled));
}

/** 按已解析出的方案 id 删除这一条。 */
export async function deleteSolution(
  repository: SolutionRepository,
  id: string,
): Promise<void> {
  await throughRepository(() => repository.delete(id));
}
