# 目标定位（Target）

`Target` 是定位一个方案的值对象：Application 层的定位参数，描述用户想用什么标识找方案——UUID 形状按 id，其余按 name。查询本身交给 `resolve`，两者分工不同。契约见[API 参考](../api-references/rust.md)的 Target 与 resolve 条目，设计总纲见[开发指南](rust.md)。

## 类型与解析

```rust
pub enum Target {
    Id(String),
    Name(String),
}

impl Target {
    pub fn parse(value: &str) -> Self;
}
```

`parse` 只负责分类：UUID 形状归 `Id`，其余归 `Name`；不查询、不判断存在性。UUID 形状规则来自领域规范（8-4-4-4-12 位十六进制），与 `validate` 共用同一份 `is_uuid` 实现，不引入 uuid 依赖。

## 与 resolve 的分工

| **名称** | **职责** |
|:--|:--|
| `Target` | 描述用户想通过什么标识找到方案 |
| `resolve` | 根据 Target 查询仓储，找到实际的 Solution |

`resolve` 的内部规则：`Id` 调 `repository.get()`，查不到回 `NotFound`；`Name` 调 `repository.list()` 按名称过滤，零条回 `NotFound`、多条回 `Ambiguous`（带条数）、一条返回 `Solution`。

```rust
let target = Target::parse("devops-engineering");
let solution = resolve(&repository, &target)?;
```

## 为什么不直接用 String

`String` 只表达数据，不表达语义。用 `Target` 后，Application API 明确表达“按什么找”，调用者不必关心定位规则，两个命令行工具也不必各自实现一遍。

`Target` 是值对象，不是领域实体：它属于 Application 层，是应用交互时的定位参数。领域规范不认识“定位”这件事，`Solution` 也不携带定位语义——定位是应用拿工具找数据的方式，不是数据自身的属性。

## 解析发生在哪

CLI 输入适配层拿到原始目标字符串，调 `Target::parse` 转成值对象，再传给 `resolve`；Application 层只消费 `Target`，不再碰原始字符串。
