import { readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'

import { directions, statuses, type Direction, type Solution, type Status } from './index'

interface Contract {
  directions: Direction[]
  statuses: Status[]
  sample: Solution
}

const contract: Contract = JSON.parse(
  readFileSync(new URL('../../../tests/contract/solutions.json', import.meta.url), 'utf8'),
)

describe('契约向量', () => {
  it('方向取值与契约一致', () => {
    expect(directions).toEqual(contract.directions)
  })

  it('状态取值与契约一致', () => {
    expect(statuses).toEqual(contract.statuses)
  })

  it('样例方案的字段都落在取值表里', () => {
    expect(contract.directions).toContain(contract.sample.direction)
    expect(contract.statuses).toContain(contract.sample.status)
    expect(contract.sample.name).not.toBe('')
    expect(contract.sample.steps.length).toBeGreaterThan(0)
  })
})
