/**
 * 方案模型（Solution）——咨询管理领域的一等对象。
 *
 * 一个文件夹是一份方案，文件夹里的条目是它的子方案。`id` 是全局唯一标识（UUID），
 * `name` 是方案名：顶层用目录名，子方案用 `{parent}-{child}`；`parent` 指回父方案。
 * 正文是 Markdown，按 困境 → 原因 → 处方 → 反馈 四段组织。
 */
import { isUuid } from "./uuid.js";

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
  /** 正文：Markdown，按困境、原因、处方、反馈四段组织 */
  content: string;
}

/** 新建与替换的输入：除 id 外同 Solution；id 可省 */
export type SolutionInput = Omit<Solution, "id"> & { id?: string };

/** 领域校验失败：原因文案与校验规则一一对应。 */
export class ValidationError extends Error {
  constructor(message: string) {
    super(message);
    this.name = "ValidationError";
  }
}

// 正文里的任务列表条目：一条一个验收标准，判定记录按原文落 key
const TASK_ITEM = /^\s*[-*+]\s+\[[ xX]\]\s+(.+?)[ \t]*$/;

function parseHeading(line: string): { level: number; title: string } | null {
  const trimmed = line.trimStart();
  if (!trimmed.startsWith("#")) return null;
  let level = 0;
  while (level < trimmed.length && trimmed[level] === "#") level++;
  if (level > 6) return null;
  const rest = trimmed.slice(level);
  if (rest !== "" && rest[0] !== " " && rest[0] !== "\t") return null;
  return { level, title: rest.trim() };
}

/**
 * 从正文“反馈”段（二级标题 `## 反馈` 所属章节）取出验收标准原文，顺序与正文一致。
 *
 * 章节到下一个同级或更高级标题（`#` 或 `##`）为止，`###` 等更深标题及其条目仍属于反馈段；
 * 没有反馈章节时返回空数组。
 * 验收标准不单独存字段——所以标准改了原文，按旧原文落下的判定不再计数。
 */
export function criteriaOf(content: string): string[] {
  const out: string[] = [];
  let inFeedback = false;
  for (const rawLine of content.split("\n")) {
    const line = rawLine.endsWith("\r") ? rawLine.slice(0, -1) : rawLine;
    const heading = parseHeading(line);
    if (heading) {
      if (heading.level <= 2) {
        inFeedback = heading.level === 2 && heading.title === "反馈";
      }
      continue;
    }
    if (!inFeedback) continue;
    const match = TASK_ITEM.exec(line);
    if (match) out.push(match[1]);
  }
  return out;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function validateFields(row: Record<string, unknown>): ValidationError | null {
  if (typeof row.name !== "string" || row.name === "") {
    return new ValidationError("name is required");
  }
  if (typeof row.title !== "string" || row.title === "") {
    return new ValidationError("title is required");
  }
  if (typeof row.description !== "string") {
    return new ValidationError("description is required");
  }
  if (typeof row.content !== "string" || row.content === "") {
    return new ValidationError("content is required");
  }
  if (row.parent !== undefined) {
    if (typeof row.parent !== "string") {
      return new ValidationError('name must start with parent + "-"');
    }
    if (row.parent !== "" && !row.name.startsWith(`${row.parent}-`)) {
      return new ValidationError('name must start with parent + "-"');
    }
  }
  return null;
}

/** 校验已存在的方案；通过返回 null，失败返回第一条违规规则的 ValidationError。 */
export function validate(value: unknown): ValidationError | null {
  if (!isRecord(value)) return new ValidationError("id is required");
  if (typeof value.id !== "string" || value.id === "") {
    return new ValidationError("id is required");
  }
  if (!isUuid(value.id)) return new ValidationError("id must be a UUID");
  return validateFields(value);
}

/** 校验新建输入：id 缺省、undefined 或空串视为合法（交给存储端生成），非空时必须是 UUID。 */
export function validateForCreate(value: unknown): ValidationError | null {
  if (!isRecord(value)) return new ValidationError("name is required");
  if (
    value.id !== undefined &&
    value.id !== "" &&
    (typeof value.id !== "string" || !isUuid(value.id))
  ) {
    return new ValidationError("id must be a UUID");
  }
  return validateFields(value);
}

/** 必填字段与领域规则是否齐备，等价于 `validate(value) === null`。 */
export function isSolution(value: unknown): value is Solution {
  return validate(value) === null;
}
