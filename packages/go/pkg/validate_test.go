package quanttide_consult_test

import (
	"errors"
	"testing"

	quanttide_consult "github.com/quanttide/quanttide-consult-toolkit/packages/go/pkg"
)

const validID = "6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f"

func TestValidateReturnsTypedError(t *testing.T) {
	solution := quanttide_consult.Solution{Name: "vibe-coding", Title: "AI 编程", Content: "## 方案\n"}

	err := solution.Validate()
	if err == nil {
		t.Fatal("缺 id 应当校验失败")
	}
	var validationErr *quanttide_consult.ValidationError
	if !errors.As(err, &validationErr) {
		t.Fatalf("应当返回 *ValidationError，实际 %T", err)
	}
	if validationErr.Message != "id is required" {
		t.Fatalf("文案不符：%q", validationErr.Message)
	}
}

func TestValidateForCreate(t *testing.T) {
	validWithoutID := quanttide_consult.Solution{Name: "vibe-coding", Title: "AI 编程", Content: "## 方案\n"}
	if err := validWithoutID.ValidateForCreate(); err != nil {
		t.Fatalf("新建允许缺 id：%v", err)
	}

	withID := validWithoutID
	withID.ID = validID
	if err := withID.ValidateForCreate(); err != nil {
		t.Fatalf("新建带合法 id 应通过：%v", err)
	}

	badID := validWithoutID
	badID.ID = "not-a-uuid"
	if err := badID.ValidateForCreate(); err == nil || err.Error() != "id must be a UUID" {
		t.Fatalf("非 UUID 的 id 应被拒：%v", err)
	}

	missingTitle := validWithoutID
	missingTitle.Title = ""
	if err := missingTitle.ValidateForCreate(); err == nil || err.Error() != "title is required" {
		t.Fatalf("其余字段仍须校验：%v", err)
	}
}
