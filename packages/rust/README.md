# quanttide-consult Rust 库

咨询管理领域 Rust 语言工具包。

## 安装

在 `Cargo.toml` 中添加：

```toml
[dependencies]
quanttide-consult = "0.0.0"
```

## 使用

```rust
use quanttide_consult::{criteria, Solution};

let solution = Solution::new(
    "6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f",
    "devops-engineering-lifecycle-delivery",
    "工程生命周期交付",
    "把一个工程从规划到监控按阶段逐项交付。",
    "## 验收\n\n- [ ] 换人能只照手册跑通。\n",
)
.with_parent("devops-engineering");

solution.validate().unwrap();
criteria(&solution.content); // ["换人能只照手册跑通。"]
```

`validate` 检查 `id` 为 UUID，`name`、`title`、`content` 非空，且子方案名以 `{parent}-` 开头；`criteria` 从正文任务列表提取验收标准。

## 测试

```bash
cargo test
```

## 许可

CC-BY-4.0
