# AGENTS（quanttide-consult-toolkit）

## 本仓是什么

咨询管理的标准库：把方案的数据模型固定成一份契约，两种语言各自实现。

## 纪律

- 取值只改 `tests/contract/solutions.json`，两侧实现跟着改；任一侧先改都会让 `scripts/contract.sh` 报不一致。
- 版本号两侧同步，`package.json` 与 `Cargo`/`go.mod` 不同步就先改同步再发版。
- 不把方法本体搬进来：方案只记定位、步骤与事实源入口。
