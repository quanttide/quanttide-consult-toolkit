package quanttide_consult

// Solution 方案模型：一个可独立交付的咨询方法单元。
//
// 一个文件夹是一份方案，文件夹里的条目是它的子方案。ID 是全局唯一标识（UUID），
// Name 是方案名：顶层用目录名，子方案用 {parent}-{child}；Parent 指回父方案。
// Content 是 Markdown，按需求、意图、方案、验收四段组织。
type Solution struct {
	// ID 全局唯一标识，UUID。
	ID string `json:"id"`
	// Name 本方案唯一标识：顶层用目录名，子方案用 {parent}-{child}。
	Name string `json:"name"`
	// Parent 父方案；顶层方案为空。
	Parent string `json:"parent,omitempty"`
	// Title 方案标题。
	Title string `json:"title"`
	// Description 一句话摘要。
	Description string `json:"description"`
	// Content Markdown 正文：需求、意图、方案、验收四段。
	Content string `json:"content"`
}
