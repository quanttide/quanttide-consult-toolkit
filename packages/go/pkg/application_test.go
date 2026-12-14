package quanttide_consult_test

import (
	"context"
	"encoding/json"
	"errors"
	"strings"
	"testing"

	quanttide_consult "github.com/quanttide/quanttide-consult-toolkit/packages/go/pkg"
)

const (
	otherID     = "857b440a-6949-40b3-955c-c9ded90be30c"
	generatedID = "3d1f8c7a-5b2e-4a9d-8c6f-1e2b3c4d5e6f"
)

type memoryRepository struct {
	solutions []quanttide_consult.Solution
	failWith  quanttide_consult.RepositoryError

	created []quanttide_consult.Solution
	updated []struct {
		id       string
		solution quanttide_consult.Solution
	}
	deleted []string
}

func (m *memoryRepository) List(_ context.Context, parent string) ([]quanttide_consult.Solution, quanttide_consult.RepositoryError) {
	if m.failWith != nil {
		return nil, m.failWith
	}
	out := make([]quanttide_consult.Solution, 0, len(m.solutions))
	for _, solution := range m.solutions {
		if parent != "" && solution.Parent != parent {
			continue
		}
		out = append(out, solution)
	}
	return out, nil
}

func (m *memoryRepository) Get(_ context.Context, id string) (*quanttide_consult.Solution, quanttide_consult.RepositoryError) {
	if m.failWith != nil {
		return nil, m.failWith
	}
	for _, solution := range m.solutions {
		if solution.ID == id {
			found := solution
			return &found, nil
		}
	}
	return nil, nil
}

func (m *memoryRepository) Create(_ context.Context, solution quanttide_consult.Solution) (quanttide_consult.Solution, quanttide_consult.RepositoryError) {
	if m.failWith != nil {
		return quanttide_consult.Solution{}, m.failWith
	}
	m.created = append(m.created, solution)
	created := solution
	if created.ID == "" {
		created.ID = generatedID
	}
	if created.Description == "" {
		created.Description = "服务端补齐的摘要"
	}
	m.solutions = append(m.solutions, created)
	return created, nil
}

func (m *memoryRepository) Update(_ context.Context, id string, solution quanttide_consult.Solution) (quanttide_consult.Solution, quanttide_consult.RepositoryError) {
	if m.failWith != nil {
		return quanttide_consult.Solution{}, m.failWith
	}
	m.updated = append(m.updated, struct {
		id       string
		solution quanttide_consult.Solution
	}{id: id, solution: solution})
	for i := range m.solutions {
		if m.solutions[i].ID == id {
			m.solutions[i] = solution
			return solution, nil
		}
	}
	return quanttide_consult.Solution{}, &quanttide_consult.RepositoryNotFoundError{ID: id}
}

func (m *memoryRepository) Delete(_ context.Context, id string) quanttide_consult.RepositoryError {
	if m.failWith != nil {
		return m.failWith
	}
	for i := range m.solutions {
		if m.solutions[i].ID == id {
			m.solutions = append(m.solutions[:i], m.solutions[i+1:]...)
			m.deleted = append(m.deleted, id)
			return nil
		}
	}
	return &quanttide_consult.RepositoryNotFoundError{ID: id}
}

func sampleSolution(id, name string) quanttide_consult.Solution {
	return quanttide_consult.Solution{
		ID:          id,
		Name:        name,
		Title:       "标题",
		Description: "摘要",
		Content:     "## 方案\n",
	}
}

func TestSolutionJSONShape(t *testing.T) {
	raw, err := json.Marshal(quanttide_consult.Solution{
		ID:      validID,
		Name:    "vibe-coding",
		Title:   "AI 编程",
		Content: "## 方案\n",
	})
	if err != nil {
		t.Fatalf("序列化失败：%v", err)
	}
	if strings.Contains(string(raw), `"parent"`) {
		t.Fatalf("未设 parent 时应当省略：%s", raw)
	}

	var parsed quanttide_consult.Solution
	if err := json.Unmarshal([]byte(`{"name":"vibe-coding","parent":""}`), &parsed); err != nil {
		t.Fatalf("反序列化失败：%v", err)
	}
	if parsed.ID != "" || parsed.Name != "vibe-coding" || parsed.Parent != "" || parsed.Title != "" {
		t.Fatalf("缺字段应按零值处理：%+v", parsed)
	}

	withParent := quanttide_consult.Solution{
		ID:      validID,
		Name:    "software-engineering-collect",
		Parent:  "software-engineering",
		Title:   "需求收集",
		Content: "## 方案\n",
	}
	raw, err = json.Marshal(withParent)
	if err != nil {
		t.Fatalf("序列化失败：%v", err)
	}
	var roundTrip quanttide_consult.Solution
	if err := json.Unmarshal(raw, &roundTrip); err != nil {
		t.Fatalf("反序列化失败：%v", err)
	}
	if roundTrip.Parent != withParent.Parent || roundTrip.Name != withParent.Name {
		t.Fatalf("往返不一致：%+v", roundTrip)
	}
}

func TestParseTarget(t *testing.T) {
	idTarget := quanttide_consult.ParseTarget(validID)
	if idTarget.Kind != quanttide_consult.TargetID || idTarget.Value != validID {
		t.Fatalf("UUID 应归 TargetID：%+v", idTarget)
	}

	nameTarget := quanttide_consult.ParseTarget("devops-engineering")
	if nameTarget.Kind != quanttide_consult.TargetName || nameTarget.Value != "devops-engineering" {
		t.Fatalf("非 UUID 应归 TargetName：%+v", nameTarget)
	}

	emptyTarget := quanttide_consult.ParseTarget("")
	if emptyTarget.Kind != quanttide_consult.TargetName {
		t.Fatalf("空串应归 TargetName：%+v", emptyTarget)
	}
}

func TestResolve(t *testing.T) {
	ctx := context.Background()
	repo := &memoryRepository{solutions: []quanttide_consult.Solution{
		sampleSolution(validID, "devops-engineering"),
		sampleSolution(otherID, "vibe-coding"),
	}}

	found, err := quanttide_consult.Resolve(ctx, repo, quanttide_consult.ParseTarget(validID))
	if err != nil || found.Name != "devops-engineering" {
		t.Fatalf("按 id 应命中：%+v %v", found, err)
	}

	_, err = quanttide_consult.Resolve(ctx, repo, quanttide_consult.ParseTarget(generatedID))
	var notFound *quanttide_consult.NotFoundError
	if !errors.As(err, &notFound) || notFound.Target != generatedID {
		t.Fatalf("id 不存在应回 NotFoundError：%v", err)
	}

	byName, err := quanttide_consult.Resolve(ctx, repo, quanttide_consult.ParseTarget("vibe-coding"))
	if err != nil || byName.ID != otherID {
		t.Fatalf("按 name 应命中唯一一条：%+v %v", byName, err)
	}

	_, err = quanttide_consult.Resolve(ctx, repo, quanttide_consult.ParseTarget("no-such-solution"))
	if !errors.As(err, &notFound) || notFound.Target != "no-such-solution" {
		t.Fatalf("name 不存在应回 NotFoundError：%v", err)
	}

	ambiguousRepo := &memoryRepository{solutions: []quanttide_consult.Solution{
		sampleSolution(validID, "vibe-coding"),
		sampleSolution(otherID, "vibe-coding"),
	}}
	_, err = quanttide_consult.Resolve(ctx, ambiguousRepo, quanttide_consult.ParseTarget("vibe-coding"))
	var ambiguous *quanttide_consult.AmbiguousError
	if !errors.As(err, &ambiguous) || ambiguous.Count != 2 || ambiguous.Name != "vibe-coding" {
		t.Fatalf("重名应回 AmbiguousError：%v", err)
	}

	failing := &memoryRepository{failWith: &quanttide_consult.RepositoryUnavailableError{Message: "超时"}}
	_, err = quanttide_consult.Resolve(ctx, failing, quanttide_consult.ParseTarget("vibe-coding"))
	var failure *quanttide_consult.RepositoryFailure
	if !errors.As(err, &failure) {
		t.Fatalf("仓储错误应包进 RepositoryFailure：%v", err)
	}
}

func TestCreate(t *testing.T) {
	ctx := context.Background()
	repo := &memoryRepository{}

	input := quanttide_consult.Solution{Name: "vibe-coding", Title: "AI 编程", Content: "## 方案\n"}
	created, err := quanttide_consult.Create(ctx, repo, input)
	if err != nil {
		t.Fatalf("新建应成功：%v", err)
	}
	if created.ID != generatedID || created.Description != "服务端补齐的摘要" {
		t.Fatalf("应返回服务端生成的完整对象：%+v", created)
	}
	if len(repo.created) != 1 || repo.created[0].ID != "" {
		t.Fatalf("提交仓储的输入应保持原 id 为空：%+v", repo.created)
	}

	invalid := quanttide_consult.Solution{Name: "vibe-coding", Content: "正文"}
	_, err = quanttide_consult.Create(ctx, repo, invalid)
	var validationFailure *quanttide_consult.ValidationFailure
	if !errors.As(err, &validationFailure) {
		t.Fatalf("校验失败应回 ValidationFailure：%v", err)
	}
	var validationErr *quanttide_consult.ValidationError
	if !errors.As(err, &validationErr) || validationErr.Message != "title is required" {
		t.Fatalf("应能 unwrap 到 ValidationError：%v", err)
	}
	if len(repo.created) != 1 {
		t.Fatalf("校验失败不应调用仓储")
	}

	rejected := &memoryRepository{failWith: &quanttide_consult.RepositoryRejectedError{Status: 409, Message: "id 已存在"}}
	_, err = quanttide_consult.Create(ctx, rejected, input)
	var failure *quanttide_consult.RepositoryFailure
	if !errors.As(err, &failure) {
		t.Fatalf("仓储拒绝应回 RepositoryFailure：%v", err)
	}
	var rejectedBack *quanttide_consult.RepositoryRejectedError
	if !errors.As(err, &rejectedBack) || rejectedBack.Status != 409 {
		t.Fatalf("应能 unwrap 到 RepositoryRejectedError：%v", err)
	}
}

func TestUpdate(t *testing.T) {
	ctx := context.Background()
	repo := &memoryRepository{solutions: []quanttide_consult.Solution{sampleSolution(validID, "vibe-coding")}}

	input := quanttide_consult.Solution{
		ID:      otherID,
		Name:    "vibe-coding",
		Title:   "AI 编程",
		Content: "## 方案\n",
	}
	updated, err := quanttide_consult.Update(ctx, repo, validID, input)
	if err != nil {
		t.Fatalf("更新应成功：%v", err)
	}
	if updated.ID != validID {
		t.Fatalf("目标 id 应覆盖入参 id：%+v", updated)
	}
	if len(repo.updated) != 1 || repo.updated[0].id != validID || repo.updated[0].solution.ID != validID {
		t.Fatalf("仓储应按目标 id 收到完整替换对象：%+v", repo.updated)
	}

	invalid := quanttide_consult.Solution{Name: "vibe-coding", Content: "正文"}
	_, err = quanttide_consult.Update(ctx, repo, validID, invalid)
	var validationFailure *quanttide_consult.ValidationFailure
	if !errors.As(err, &validationFailure) || validationFailure.Err.Message != "title is required" {
		t.Fatalf("校验失败应回 ValidationFailure：%v", err)
	}
	if len(repo.updated) != 1 {
		t.Fatalf("校验失败不应调用仓储")
	}

	_, err = quanttide_consult.Update(ctx, repo, otherID, input)
	var notFound *quanttide_consult.NotFoundError
	if !errors.As(err, &notFound) || notFound.Target != otherID {
		t.Fatalf("仓储 NotFound 应转成 NotFoundError：%v", err)
	}
}

func TestDelete(t *testing.T) {
	ctx := context.Background()
	repo := &memoryRepository{solutions: []quanttide_consult.Solution{sampleSolution(validID, "vibe-coding")}}

	if err := quanttide_consult.Delete(ctx, repo, validID); err != nil {
		t.Fatalf("删除应成功：%v", err)
	}
	if len(repo.deleted) != 1 || repo.deleted[0] != validID {
		t.Fatalf("应删除目标 id：%+v", repo.deleted)
	}

	err := quanttide_consult.Delete(ctx, repo, validID)
	var notFound *quanttide_consult.NotFoundError
	if !errors.As(err, &notFound) || notFound.Target != validID {
		t.Fatalf("删除不存在应回 NotFoundError：%v", err)
	}

	unavailable := &memoryRepository{failWith: &quanttide_consult.RepositoryUnavailableError{Message: "超时"}}
	err = quanttide_consult.Delete(ctx, unavailable, validID)
	var failure *quanttide_consult.RepositoryFailure
	if !errors.As(err, &failure) {
		t.Fatalf("仓储错误应包进 RepositoryFailure：%v", err)
	}
}

func TestErrorMessagesAndConversion(t *testing.T) {
	if quanttide_consult.ConvertRepositoryError(nil) != nil {
		t.Fatal("nil 转换应回 nil")
	}

	converted := quanttide_consult.ConvertRepositoryError(&quanttide_consult.RepositoryNotFoundError{ID: "vibe-coding"})
	var notFound *quanttide_consult.NotFoundError
	if !errors.As(converted, &notFound) || notFound.Target != "vibe-coding" || converted.Error() != "没有方案：vibe-coding" {
		t.Fatalf("NotFound 转换不符：%v", converted)
	}

	rejected := &quanttide_consult.RepositoryRejectedError{Status: 409, Message: "id 已存在"}
	if rejected.Error() != "服务端回了 409：id 已存在" {
		t.Fatalf("拒绝文案不符：%q", rejected.Error())
	}
	if (&quanttide_consult.RepositoryRejectedError{Message: "禁止"}).Error() != "服务端拒绝：禁止" {
		t.Fatal("无 status 时文案不符")
	}

	unavailable := &quanttide_consult.RepositoryUnavailableError{Message: "超时"}
	if unavailable.Error() != "连不上服务端：超时" {
		t.Fatalf("不可用文案不符：%q", unavailable.Error())
	}

	converted = quanttide_consult.ConvertRepositoryError(rejected)
	var failure *quanttide_consult.RepositoryFailure
	if !errors.As(converted, &failure) || converted.Error() != rejected.Error() {
		t.Fatalf("Rejected 应包进 RepositoryFailure：%v", converted)
	}
	var rejectedBack *quanttide_consult.RepositoryRejectedError
	if !errors.As(converted, &rejectedBack) || rejectedBack != rejected {
		t.Fatalf("RepositoryFailure 应可 unwrap 到底层错误：%v", converted)
	}

	ambiguous := &quanttide_consult.AmbiguousError{Name: "devops-engineering", Count: 3}
	if ambiguous.Error() != "name「devops-engineering」对上 3 条方案，改用 id" {
		t.Fatalf("歧义文案不符：%q", ambiguous.Error())
	}

	validationFailure := &quanttide_consult.ValidationFailure{Err: &quanttide_consult.ValidationError{Message: "title is required"}}
	if validationFailure.Error() != "方案不合规：title is required" {
		t.Fatalf("校验失败文案不符：%q", validationFailure.Error())
	}
}
