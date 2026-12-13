# quanttide-consult Go 包

咨询管理标准库（Go 包）——咨询管理领域的共享能力。

## 安装

```bash
go get github.com/quanttide/quanttide-consult-toolkit/packages/go@v0.0.0
```

## 使用

```go
import quanttide_consult "github.com/quanttide/quanttide-consult-toolkit/packages/go/pkg"

fmt.Println(quanttide_consult.Domain, quanttide_consult.Version)
```

## 开发

```bash
go test ./...
go vet ./...
```

## 许可

[CC BY 4.0](../../LICENSE)
