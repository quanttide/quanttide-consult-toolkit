/**
 * 方案模型。
 *
 * 与 lite 清单（apps/qtcloud-consult/src/lite）同一口径：一个方向键下挂多条方案，
 * 正文用 Markdown。方法本体留在咨询档案，这里只承载清单需要的最小字段。
 */
export interface Solution {
  /** 方向键：同一方向的方案共用一个值 */
  name: string;
  /** 方案标题 */
  title: string;
  /** 一句话摘要 */
  description: string;
  /** 正文：Markdown */
  content: string;
}
