package quanttide_consult_test

import (
	"testing"

	quanttide_consult "github.com/quanttide/quanttide-consult-toolkit/packages/go/pkg"
)

const id = "6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f"

func TestSolutionValidate(t *testing.T) {
	full := quanttide_consult.Solution{
		ID:          id,
		Name:        "devops-engineering-lifecycle-delivery",
		Parent:      "devops-engineering",
		Title:       "工程生命周期交付",
		Description: "把一个工程从规划到监控按阶段逐项交付。",
		Content:     "## 反馈\n",
	}
	if err := full.Validate(); err != nil {
		t.Fatalf("完整方案不应报错：%v", err)
	}

	cases := map[string]quanttide_consult.Solution{
		"id is required":      {Name: "方案", Title: "标题", Content: "正文"},
		"id must be a UUID":   {ID: "not-a-uuid", Name: "方案", Title: "标题", Content: "正文"},
		"name is required":    {ID: id, Title: "标题", Content: "正文"},
		"title is required":   {ID: id, Name: "缺标题", Content: "正文"},
		"content is required": {ID: id, Name: "缺正文", Title: "标题"},
		`name must start with parent + "-"`: {
			ID:      id,
			Name:    "lifecycle-delivery",
			Parent:  "devops-engineering",
			Title:   "标题",
			Content: "正文",
		},
	}
	for want, solution := range cases {
		if err := solution.Validate(); err == nil || err.Error() != want {
			t.Fatalf("期望 %q，实际 %v", want, err)
		}
	}
}

func TestSolutionTopLevelWithoutParent(t *testing.T) {
	solution := quanttide_consult.Solution{
		ID:      id,
		Name:    "devops-engineering",
		Title:   "工程交付",
		Content: "## 方案\n",
	}
	if err := solution.Validate(); err != nil {
		t.Fatalf("顶层方案不应报错：%v", err)
	}
}

func TestSolutionCriteria(t *testing.T) {
	content := "## 反馈\n\n- [ ] 读得到有权限的仓库。\n- [x] 改动落在本人分支。\n  - [ ] 换人能跑通。\n- 普通列表项不算标准。\n"
	solution := quanttide_consult.Solution{ID: id, Name: "lifecycle-delivery", Title: "标题", Content: content}

	got := solution.Criteria()
	want := []string{"读得到有权限的仓库。", "改动落在本人分支。", "换人能跑通。"}
	if len(got) != len(want) {
		t.Fatalf("验收标准数量不符：%v", got)
	}
	for i := range want {
		if got[i] != want[i] {
			t.Fatalf("第 %d 条不符：%q", i, got[i])
		}
	}
}

func TestSolutionCriteriaScopedToFeedbackSection(t *testing.T) {
	content := "## 困境\n\n- [ ] 不算。\n\n## 反馈\n\n- [ ] 算。\n\n### 指标\n\n- [ ] 子标题里的也算。\n\n## 处方\n\n- [ ] 不算。\n"
	solution := quanttide_consult.Solution{ID: id, Name: "lifecycle-delivery", Title: "标题", Content: content}

	got := solution.Criteria()
	want := []string{"算。", "子标题里的也算。"}
	if len(got) != len(want) {
		t.Fatalf("反馈段验收标准数量不符：%v", got)
	}
	for i := range want {
		if got[i] != want[i] {
			t.Fatalf("第 %d 条不符：%q", i, got[i])
		}
	}
}

func TestSolutionCriteriaIgnoresNonFeedbackHeadings(t *testing.T) {
	content := "### 反馈\n\n- [ ] 不算。\n\n# 反馈\n\n- [ ] 也不算。\n"
	solution := quanttide_consult.Solution{ID: id, Name: "lifecycle-delivery", Title: "标题", Content: content}

	if got := solution.Criteria(); len(got) != 0 {
		t.Fatalf("非二级反馈标题不应提取：%v", got)
	}
}
