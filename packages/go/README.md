# quanttide-consult Go 包

咨询管理标准库（Go 包）——咨询管理领域的共享能力。

## 安装

```bash
go get github.com/quanttide/quanttide-consult-toolkit/packages/go@v0.1.1
```

## 使用

```go
import quanttide_consult "github.com/quanttide/quanttide-consult-toolkit/packages/go/pkg"

solution := quanttide_consult.Solution{
	ID:          "6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f",
	Name:        "devops-engineering-lifecycle-delivery",
	Parent:      "devops-engineering",
	Title:       "工程生命周期交付",
	Description: "把一个工程从规划到监控按阶段逐项交付。",
	Content:     "## 反馈\n\n- [ ] 换人能只照手册跑通。\n",
}

if err := solution.Validate(); err != nil {
	log.Fatal(err)
}
solution.Criteria() // ["换人能只照手册跑通。"]
```

`Validate` 检查 `id` 为 UUID，`name`、`title`、`content` 非空，且子方案名以 `{parent}-` 开头；`Criteria` 从正文“反馈”段（`## 反馈` 章节）的任务列表提取验收标准。

## Application 层

应用实现 `SolutionRepository` Port 后，用共享操作完成定位、校验与写入：

```go
solution, err := quanttide_consult.Create(ctx, repo, quanttide_consult.Solution{
	Name:    "vibe-coding",
	Title:   "AI 编程",
	Content: "## 处方\n",
})
```

契约见 [API 参考](../../docs/api-references/go.md)。

## 开发

```bash
go test ./...
go vet ./...
```

## 许可

[CC BY 4.0](../../LICENSE)
