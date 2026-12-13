/**
 * 咨询方案的数据模型：方向、状态与一份方案的字段。
 *
 * 取值以 `tests/contract/solutions.json` 为准，两条语言实现各自断言。
 * 方法本体不在本包：方案只记定位、步骤与事实源入口。
 */

/** 方案的归属方向。五个取值对齐四领域手册与平台选型类方案。 */
export type Direction =
  | 'devops-engineering'
  | 'business-development'
  | 'human-resources'
  | 'product-development'
  | 'vibe-working'

/** 方案的研发状态：wip 步骤已分解，draft 方案已形成、步骤随实施补充。 */
export type Status = 'wip' | 'draft'

export interface Solution {
  name: string
  direction: Direction
  status: Status
  summary: string
  steps: string[]
  /** 方法本体的事实源入口 */
  source?: string
}

export const directions: Direction[] = [
  'devops-engineering',
  'business-development',
  'human-resources',
  'product-development',
  'vibe-working',
]

export const statuses: Status[] = ['wip', 'draft']
