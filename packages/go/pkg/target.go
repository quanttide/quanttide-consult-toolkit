package quanttide_consult

// TargetKind 目标标识的分类。
type TargetKind int

const (
	TargetID TargetKind = iota
	TargetName
)

// Target 应用层的对象定位值对象：表达“用户想通过什么标识找方案”。
type Target struct {
	Kind  TargetKind
	Value string
}

// ParseTarget 只负责分类：UUID 形状归 TargetID，其余归 TargetName；不查询、不判断存在性。
func ParseTarget(value string) Target {
	if isUUID(value) {
		return Target{Kind: TargetID, Value: value}
	}
	return Target{Kind: TargetName, Value: value}
}
