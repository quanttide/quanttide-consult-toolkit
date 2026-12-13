package quanttide_consult

import (
	"fmt"
	"regexp"
	"strings"
)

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

// taskItem 匹配正文里的任务列表条目：一条一个验收标准，判定记录按原文落 key。
var taskItem = regexp.MustCompile(`^\s*[-*+]\s+\[[ xX]\]\s+(.+?)[ \t]*$`)

// uuidPattern 匹配 UUID 形状：8-4-4-4-12 位十六进制。
var uuidPattern = regexp.MustCompile(`^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$`)

// Validate 检查必填字段、id 格式与子方案命名前缀。
func (s Solution) Validate() error {
	if s.ID == "" {
		return fmt.Errorf("id is required")
	}
	if !uuidPattern.MatchString(s.ID) {
		return fmt.Errorf("id must be a UUID")
	}
	if s.Name == "" {
		return fmt.Errorf("name is required")
	}
	if s.Title == "" {
		return fmt.Errorf("title is required")
	}
	if s.Content == "" {
		return fmt.Errorf("content is required")
	}
	if s.Parent != "" && !strings.HasPrefix(s.Name, s.Parent+"-") {
		return fmt.Errorf(`name must start with parent + "-"`)
	}
	return nil
}

// Criteria 返回本方案的验收标准原文。
func (s Solution) Criteria() []string { return Criteria(s.Content) }

// Criteria 从正文里取出验收标准原文，顺序与正文一致。
//
// 验收标准不单独存字段——它住在正文“验收”段的任务列表条目里（- [ ] 原文），
// 所以标准改了原文，按旧原文落下的判定不再计数。
func Criteria(content string) []string {
	out := []string{}
	for _, line := range strings.Split(content, "\n") {
		if match := taskItem.FindStringSubmatch(line); match != nil {
			out = append(out, match[1])
		}
	}
	return out
}
