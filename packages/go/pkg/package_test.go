package quanttide_consult_test

import (
	"testing"

	quanttide_consult "github.com/quanttide/quanttide-consult-toolkit/packages/go/pkg"
)

func TestDomain(t *testing.T) {
	if quanttide_consult.Domain != "consulting-management" {
		t.Fatalf("领域英文名不符：%s", quanttide_consult.Domain)
	}
}

func TestVersion(t *testing.T) {
	if quanttide_consult.Version != "0.1.0-alpha.3" {
		t.Fatalf("包版本不符：%s", quanttide_consult.Version)
	}
}
