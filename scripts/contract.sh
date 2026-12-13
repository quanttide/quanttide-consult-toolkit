#!/usr/bin/env bash
# 契约一致性：同一份向量，两条语言实现都要过。
#
# 只跑测试，不改代码；任一侧失败就以非零退出，CI 与本地共用这一条。

set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

echo "== Go"
(cd "$root/packages/go" && go test ./...)

echo "== TypeScript"
(cd "$root/packages/typescript" && npm test --silent)

echo "== 两侧一致"
