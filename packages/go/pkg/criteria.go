package quanttide_consult

import (
	"regexp"
	"strings"
)

// taskItem 匹配正文里的任务列表条目：一条一个验收标准，判定记录按原文落 key。
var taskItem = regexp.MustCompile(`^\s*[-*+]\s+\[[ xX]\]\s+(.+?)[ \t]*$`)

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
