# quanttide-consult Rust 库

咨询管理领域 Rust 语言工具包，也是 Solution Management SDK：Domain 管模型与校验（`serde` feature 提供报文序列化），Application 管存取 Port 与定位，CLI integration（feature `cli`）管命令与终端行为，HTTP 仓储（feature `http`）提供 `HttpSolutionRepository`。契约与设计文档在仓库 `docs/` 下的 API 参考与开发指南。

## 安装

在 `Cargo.toml` 中添加：

```toml
[dependencies]
quanttide-consult = { version = "0.1.3", features = ["serde", "cli"] }
```

## 使用

领域模型：

```rust
use quanttide_consult::{criteria, Solution};

let solution = Solution::new(
    "6f1c2a9e-3b4d-4c8a-9e2f-7a5b1d3c6e8f",
    "devops-engineering-lifecycle-delivery",
    "工程生命周期交付",
    "把一个工程从规划到监控按阶段逐项交付。",
    "## 反馈\n\n- [ ] 换人能只照手册跑通。\n",
)
.with_parent("devops-engineering");

solution.validate().unwrap();
criteria(&solution.content); // ["换人能只照手册跑通。"]
```

`validate` 检查 `id` 为 UUID，`name`、`title`、`content` 非空，且子方案名以 `{parent}-` 开头；新建输入用 `validate_for_create`（`id` 可为空，由存储端生成）；`criteria` 从正文“反馈”段（`## 反馈` 章节）的任务列表提取验收标准。

应用层——实现存取 Port，定位交给 SDK：

```rust
use quanttide_consult::{resolve, SolutionRepository, Target};

impl SolutionRepository for ProviderSolutions {
    fn list(&self, parent: Option<&str>) -> Result<Vec<Solution>, RepositoryError> { /* GET /solutions?parent= */ }
    fn get(&self, id: &str) -> Result<Option<Solution>, RepositoryError> { /* 404 回 Ok(None) */ }
    // create / update / delete 同构
}

let solution = resolve(&repo, &Target::parse("devops-engineering"))?;
```

`Target` 只分类（UUID 形状按 id，其余按 name），`resolve` 查仓储：查不到回 `NotFound`，撞名回 `Ambiguous`，查到返回方案。

CLI integration（feature `cli`）：应用挂上 `SolutionCommand`，把仓储造好，调用 `execute(&cmd, &repo, source)` 即获得五动词的命令行行为、排版与退出码。

HTTP 仓储（feature `http`）：`HttpSolutionRepository::new(base, token)` 就是 `SolutionRepository` 的 HTTP 实现（读公开、写带 Bearer）；provider 基址与默认值属于应用，标准库不带默认地址。

```rust
use quanttide_consult::http::HttpSolutionRepository;
use quanttide_consult::{SolutionRepository, cli::{execute, SolutionCommand}};

let repository = HttpSolutionRepository::new("https://api.example.com/provider", token);
execute(&command, &repository, "https://api.example.com/provider")
```

## 测试

```bash
cargo test
```

## 许可

CC-BY-4.0
