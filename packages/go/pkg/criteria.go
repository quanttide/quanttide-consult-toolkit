package quanttide_consult

import (
	"regexp"
	"strings"
)

// taskItem 匹配正文里的任务列表条目：一条一个验收标准，判定记录按原文落 key。
var taskItem = regexp.MustCompile(`^\s*[-*+]\s+\[[ xX]\]\s+(.+?)[ \t]*$`)

// Criteria 返回本方案的验收标准原文。
func (s Solution) Criteria() []string { return Criteria(s.Content) }

// Criteria 从正文“反馈”段的任务列表条目里取出验收标准原文，顺序与正文一致。
//
// 只认二级标题 ## 反馈 所属章节；章节到下一个同级或更高级标题（# 或 ##）为止，
// ### 等更深标题及其条目仍属于反馈段。没有反馈章节时返回空切片。
// 验收标准不单独存字段——它住在正文“反馈”段的任务列表条目里（- [ ] 原文），
// 所以标准改了原文，按旧原文落下的判定不再计数。
func Criteria(content string) []string {
	out := []string{}
	inFeedback := false
	for _, line := range strings.Split(content, "\n") {
		line = strings.TrimSuffix(line, "\r")
		if level, title, ok := parseHeading(line); ok {
			if level <= 2 {
				inFeedback = level == 2 && title == "反馈"
			}
			continue
		}
		if !inFeedback {
			continue
		}
		if match := taskItem.FindStringSubmatch(line); match != nil {
			out = append(out, match[1])
		}
	}
	return out
}

// parseHeading 识别 ATX 标题：行首 1-6 个 #，标题文本前必须有空白。
func parseHeading(line string) (level int, title string, ok bool) {
	trimmed := strings.TrimLeft(line, " \t")
	if !strings.HasPrefix(trimmed, "#") {
		return 0, "", false
	}
	for level < len(trimmed) && trimmed[level] == '#' {
		level++
	}
	if level > 6 {
		return 0, "", false
	}
	rest := trimmed[level:]
	if rest != "" && rest[0] != ' ' && rest[0] != '\t' {
		return 0, "", false
	}
	return level, strings.TrimSpace(rest), true
}
