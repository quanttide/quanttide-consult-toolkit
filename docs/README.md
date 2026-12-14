# 标准库文档

`quanttide-consult` 的文档源文件，用 MyST Markdown 编写，按介绍、用户指南、开发指南、API 参考四路组织。

## 目录

- `intro/` — 第一次接触标准库的人：定位、三种复用与五语言能力。
- `user-guide/` — 接入方：应用角色、依赖边界、五步接入、错误模型、上游案例与数据迁移。
- `dev-guide/` — 维护者：Rust 包设计结论与目标定位。
- `api-references/` — 查签名的人：五合一 API 参考与五语言分册。

## 导航

站点按 `myst.yml` 的 `toc` 渲染，顺序固定为介绍、用户指南、开发指南、API 参考。新增或改名文档时，同批更新 `myst.yml` 的 `toc` 与本文目录。

## 本地预览

```bash
cd docs
myst start
```

## 发布

推 `main` 分支触发 [deploy-docs.yml](../.github/workflows/deploy-docs.yml)：MyST 构建 HTML 后发布到 GitHub Pages。
