/**
 * quanttide-consult — 咨询管理工具箱（TypeScript 包）
 *
 * 咨询管理领域的共享能力；公共 API 分 Domain 与 Application 两块。
 */

/** 领域英文名。 */
export const DOMAIN = "consulting-management";

/** 包版本（与 package.json 保持一致）。 */
export const VERSION = "0.1.0-beta.1";

export {
  ValidationError,
  criteriaOf,
  isSolution,
  validate,
  validateForCreate,
  type Solution,
  type SolutionInput,
} from "./solution.js";

export {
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
  type SolutionRepository,
  type Target,
} from "./application.js";
