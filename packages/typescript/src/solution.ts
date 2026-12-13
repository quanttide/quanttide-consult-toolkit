/**
 * 方案模型。
 *
 * 与咨询档案的目录结构一致：一个文件夹是一份方案，文件夹里的条目是它的子方案。
 * `name` 是本方案的唯一标识（目录/文件名），`parent` 指回父方案；顶层方案没有 parent。
 * 正文用 Markdown。
 */
export interface Solution {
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
