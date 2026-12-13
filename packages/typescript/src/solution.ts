/**
 * 方案模型（Solution）——咨询管理领域的一等对象。
 *
 * 一个文件夹是一份方案，文件夹里的条目是它的子方案。`id` 是全局唯一标识（UUID），
 * `name` 是方案名：顶层用目录名，子方案用 `{parent}-{child}`；`parent` 指回父方案。
 * 正文是 Markdown，按 需求 → 意图 → 方案 → 验收 四段组织。
 */
export interface Solution {
  /** 全局唯一标识，UUID */
  id: string;
  /** 本方案唯一标识：顶层用目录名，子方案用 `{parent}-{child}`，如 devops-engineering-lifecycle-delivery */
  name: string;
  /** 父方案，如 devops-engineering；顶层方案为空 */
  parent?: string;
  /** 方案标题 */
  title: string;
  /** 一句话摘要 */
  description: string;
  /** 正文：Markdown */
  content: string;
}

const UUID_PATTERN =
  /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

// 正文里的任务列表条目：一条一个验收标准，判定记录按原文落 key
const TASK_ITEM = /^\s*[-*+]\s+\[[ xX]\]\s+(.+?)[ \t]*$/;

/**
 * 从正文里取出验收标准原文，顺序与正文一致。
 *
 * 验收标准不单独存字段——它住在正文“验收”段的任务列表条目里（`- [ ] 原文`），
 * 所以标准改了原文，按旧原文落下的判定不再计数。
 */
export function criteriaOf(content: string): string[] {
  const out: string[] = [];
  for (const line of content.split("\n")) {
    const match = TASK_ITEM.exec(line);
    if (match) out.push(match[1]);
  }
  return out;
}

/**
 * 必填字段是否齐备：id / name / title / description / content。
 * `id` 必须是 UUID；子方案的 name 必须以 `{parent}-` 开头。
 */
export function isSolution(value: unknown): value is Solution {
  if (typeof value !== "object" || value === null) return false;
  const row = value as Record<string, unknown>;
  if (typeof row.id !== "string" || !UUID_PATTERN.test(row.id)) return false;
  if (typeof row.name !== "string" || row.name === "") return false;
  if (typeof row.title !== "string" || row.title === "") return false;
  if (typeof row.description !== "string") return false;
  if (typeof row.content !== "string" || row.content === "") return false;
  if (row.parent !== undefined) {
    if (typeof row.parent !== "string") return false;
    if (row.parent !== "" && !row.name.startsWith(`${row.parent}-`)) return false;
  }
  return true;
}
