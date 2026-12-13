/**
 * quanttide-consult — 咨询管理工具箱（TypeScript 包）
 *
 * 咨询管理领域的共享能力；领域模型就绪后在此按子领域分文件导出。
 */

/** 领域英文名。 */
export const DOMAIN = "consulting-management";

/** 包版本（与 package.json 保持一致）。 */
export const VERSION = "0.1.0-alpha.4";

export { criteriaOf, isSolution, type Solution } from "./solution.js";
