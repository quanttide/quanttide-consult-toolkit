# quanttide-consult Go 包

咨询管理标准库（Go 包）——咨询管理领域的共享能力。

## 安装

```bash
go get github.com/quanttide/quanttide-consult-toolkit/packages/go@v0.0.0
```

## 使用

```go
import quanttide_consult "github.com/quanttide/quanttide-consult-toolkit/packages/go/pkg"

solution := quanttide_consult.Solution{
	Name:        "devops-engineering-lifecycle-delivery",
	Parent:      "devops-engineering",
	Title:       "工程生命周期交付",
	Description: "把一个工程从规划到监控按阶段逐项交付。",
	Content:     "## 验收\n\n- [ ] 换人能只照手册跑通。\n",
}

if err := solution.Validate(); err != nil {
	log.Fatal(err)
}
solution.Criteria() // ["换人能只照手册跑通。"]
```

`Validate` 检查 `name`、`title`、`content` 非空，且子方案名以 `{parent}-` 开头；`Criteria` 从正文任务列表提取验收标准。

## 开发

```bash
go test ./...
go vet ./...
```

## 许可

[CC BY 4.0](../../LICENSE)
