// Package consult 是咨询方案的数据模型：方向、状态与一份方案的字段。
//
// 取值以 `tests/contract/solutions.json` 为准，两条语言实现各自断言。
// 方法本体不在本包：方案只记定位、步骤与事实源入口。
package consult

// Direction 是方案的归属方向。五个取值对齐四领域手册与平台选型类方案。
type Direction string

const (
	DevopsEngineering   Direction = "devops-engineering"
	BusinessDevelopment Direction = "business-development"
	HumanResources      Direction = "human-resources"
	ProductDevelopment  Direction = "product-development"
	VibeWorking         Direction = "vibe-working"
)

// Status 是方案的研发状态：wip 步骤已分解，draft 方案已形成、步骤随实施补充。
type Status string

const (
	WIP   Status = "wip"
	Draft Status = "draft"
)

// Solution 是一份方案。Steps 是步骤清单，Source 是方法本体的事实源入口。
type Solution struct {
	Name      string    `json:"name"`
	Direction Direction `json:"direction"`
	Status    Status    `json:"status"`
	Summary   string    `json:"summary"`
	Steps     []string  `json:"steps"`
	Source    string    `json:"source,omitempty"`
}

// Directions 按契约顺序给出全部方向。
func Directions() []Direction {
	return []Direction{DevopsEngineering, BusinessDevelopment, HumanResources, ProductDevelopment, VibeWorking}
}

// Statuses 按契约顺序给出全部状态。
func Statuses() []Status {
	return []Status{WIP, Draft}
}
