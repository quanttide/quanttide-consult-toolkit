# quanttide-consult-toolkit

量潮咨询管理标准库：方案的数据模型，两种语言实现共用一份契约。

## 结构

- `packages/go` — Go 实现：`Solution`、`Direction`、`Status`
- `packages/typescript` — TypeScript 实现：同名字段与取值
- `tests/contract/solutions.json` — 契约向量，方向与状态的取值以它为准
- `scripts/contract.sh` — 两侧一起跑，任一侧不一致就不通过

## 跑

```bash
./scripts/contract.sh
```

## 边界

方法本体不在本库：方案只记定位、步骤与事实源入口，方法在领域手册与咨询档案里。

## 许可

[Apache 2.0](LICENSE)
