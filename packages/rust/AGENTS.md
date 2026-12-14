# AGENTS.md - quanttide-consult Rust 库

## 项目结构

```
packages/rust/
├── AGENTS.md        # 本文件
├── CHANGELOG.md     # 版本变更记录
├── Cargo.toml       # Rust 包配置
├── README.md        # 项目说明
├── ROADMAP.md       # 路线图
├── src/
│   ├── lib.rs       # 库入口与根路径再导出
│   ├── domain/      # 领域层：solution、validate、criteria
│   └── application/ # 应用层：repository、error、target、resolve
└── tests/
    ├── package.rs     # 包清单契约测试
    ├── contract.rs    # 五语言契约向量测试
    └── application.rs # 仓储与定位契约测试（内存仓储）
```

## 事实源

领域模型与规格以 `quanttide-consult/docs/specification` 为准；本库只做表达，不定义领域。

## 提交约定

Conventional Commits（`feat:` / `fix:` / `docs:` / `chore:`）；破坏性变更标 `!` 并在 body 说明迁移方式。

## 测试

```bash
cargo test
```
