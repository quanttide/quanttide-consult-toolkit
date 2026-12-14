package quanttide_consult_test

import (
	"os"
	"strings"
	"testing"

	quanttide_consult "github.com/quanttide/quanttide-consult-toolkit/packages/go/pkg"
)

func TestContractMatchesScript(t *testing.T) {
	raw, err := os.ReadFile("../../../scripts/contract.sh")
	if err != nil {
		t.Fatalf("契约脚本读取失败：%v", err)
	}

	expected := ""
	for _, line := range strings.Split(string(raw), "\n") {
		if strings.HasPrefix(line, "contract_domain=") {
			expected = strings.Trim(strings.TrimPrefix(line, "contract_domain="), "\" \t\r")
			break
		}
	}
	if expected == "" {
		t.Fatal("contract.sh 应声明 contract_domain")
	}

	if quanttide_consult.Domain != expected {
		t.Fatalf("领域名与契约不一致：%s / %s", quanttide_consult.Domain, expected)
	}
}
