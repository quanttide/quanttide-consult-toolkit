package consult

import (
	"encoding/json"
	"os"
	"testing"
)

// contract 是两侧共用的向量：方向取值、状态取值与一份样例方案。
type contract struct {
	Directions []Direction `json:"directions"`
	Statuses   []Status    `json:"statuses"`
	Sample     Solution    `json:"sample"`
}

func loadContract(t *testing.T) contract {
	t.Helper()
	raw, err := os.ReadFile("../../tests/contract/solutions.json")
	if err != nil {
		t.Fatalf("读不到契约向量：%v", err)
	}
	var c contract
	if err := json.Unmarshal(raw, &c); err != nil {
		t.Fatalf("契约向量不是合法 JSON：%v", err)
	}
	return c
}

func TestDirectionsMatchContract(t *testing.T) {
	c := loadContract(t)
	got := Directions()
	if len(got) != len(c.Directions) {
		t.Fatalf("方向个数不一致：实现 %d，契约 %d", len(got), len(c.Directions))
	}
	for i := range got {
		if got[i] != c.Directions[i] {
			t.Fatalf("第 %d 个方向不一致：实现 %q，契约 %q", i, got[i], c.Directions[i])
		}
	}
}

func TestStatusesMatchContract(t *testing.T) {
	c := loadContract(t)
	got := Statuses()
	if len(got) != len(c.Statuses) {
		t.Fatalf("状态个数不一致：实现 %d，契约 %d", len(got), len(c.Statuses))
	}
	for i := range got {
		if got[i] != c.Statuses[i] {
			t.Fatalf("第 %d 个状态不一致：实现 %q，契约 %q", i, got[i], c.Statuses[i])
		}
	}
}

func TestSampleHasKnownDirectionAndStatus(t *testing.T) {
	c := loadContract(t)
	if !containsDirection(c.Sample.Direction) {
		t.Fatalf("样例方案的方向 %q 不在取值表里", c.Sample.Direction)
	}
	if c.Sample.Status != WIP && c.Sample.Status != Draft {
		t.Fatalf("样例方案的状态 %q 不在取值表里", c.Sample.Status)
	}
	if c.Sample.Name == "" || len(c.Sample.Steps) == 0 {
		t.Fatal("样例方案缺名称或步骤")
	}
}

func containsDirection(d Direction) bool {
	for _, one := range Directions() {
		if one == d {
			return true
		}
	}
	return false
}
