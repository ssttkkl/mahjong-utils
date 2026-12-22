# Tasks: sichuan-lack-suit-enumeration

> 口径以 `8632006` / `db131e9` 的 `docs/README.md`「分析边界 / 缺参处理」与 `docs/sichuan.md` 为准：
> 川麻定缺三门全部枚举，不选默认值、不按张数推断。`a13c648` 的「最少的一门」实现需要替换。

## 1. 思考

- [x] 1.1 阅读 `db131e9` 的 `docs/README.md`、`docs/sichuan.md` 与 `sichuan-config` / `sichuan-scoring` / `cli` 主规格
- [x] 1.2 复现现状：三个川麻入口缺 `--lack-suit` 退出码 2；库 `winning_hand` 返回 `LackSuitRequired`
- [x] 1.3 记录 `requires_lack_suit` 的读取点：`validate_with`、CLI `resolve_lack`、`sichuan-config` 规格
- [x] 1.4 确认和牌候选只需计数筛选：候选花色都不在手牌里，和牌结果同值
- [x] 1.5 确认向听需要三次分析并记录实测耗时；不作为门禁

## 2. 计划

- [x] 2.1 写 `Hand::suit_counts`，删除 `Hand::infer_lack_suit`
- [x] 2.2 写 `LackSuitSource`（`explicit` / `enumerated`）与 `LackSuitChoice`
- [x] 2.3 定义和牌候选：张数为 0 的花色；单候选/多候选/无解
- [x] 2.4 定义无解错误 `NoLackSuitSolution` 与三门张数文案
- [x] 2.5 定义向听排序：距离小 → 进张数大 → 结构向听小 → `m` < `p` < `s`
- [x] 2.6 定义 CLI 文本与 JSON 字段：`lack_suit` / `lack_suit_source` / `lack_suit_candidates`
- [x] 2.7 确认 `requires_lack_suit` 保留为元数据、不新增枚举开关
- [x] 2.8 检查每个 requirement 都有可执行场景与测试

## 3. 构建：计数与候选

- [x] 3.1.1 先写失败测试：`suit_counts` 按 m/p/s 统计手牌与副露
- [x] 3.1.2 先写失败测试：字牌与花牌不计数
- [x] 3.1.3 删除 `infer_lack_suit` 与其测试
- [x] 3.1.4 实现 `Hand::suit_counts`
- [x] 3.1.5 跑 `mahjong-core` 受影响测试

## 4. 构建：和牌枚举

- [x] 4.1.1 先写失败测试：无索子手牌缺省时用 `s`，来源 `enumerated`，候选 `["s"]`
- [x] 4.1.2 先写失败测试：单门手牌 `p`/`s` 都满足，只返回一份，候选含两者
- [x] 4.1.3 先写失败测试：三门齐全返回 `NoLackSuitSolution`，信息含三门张数
- [x] 4.1.4 先写失败测试：显式定缺优先，来源 `explicit`，候选为空
- [x] 4.1.5 先写失败测试：枚举到 `s` 与显式 `s` 逐字段一致
- [x] 4.1.6 增加 `LackSuitSource`、`LackSuitChoice`、`WinningHandInputs` 新字段
- [x] 4.1.7 实现候选筛选与无解错误
- [x] 4.1.8 `validate_with` 不再因缺定缺返回 `LackSuitRequired`
- [x] 4.1.9 跑 `mahjong-variants` 受影响测试

## 5. 构建：向听枚举

- [x] 5.1.1 先写失败测试：缺省结果等于分别显式 `m`/`p`/`s` 的最优
- [x] 5.1.2 先写失败测试：显式结果与单门分析逐字段一致
- [x] 5.1.3 先写失败测试：并列时按 `m` < `p` < `s`
- [x] 5.1.4 实现 `hand_efficiency_with_lack_enumeration`
- [x] 5.1.5 实现 `meld_efficiency_with_lack_enumeration`
- [x] 5.1.6 跑 `mahjong-variants` 受影响测试

## 6. 构建：CLI 三入口

- [x] 6.1.1 先写失败测试：`winning-hand` 省略 `--lack-suit` 退出码 0 并回显枚举
- [x] 6.1.2 先写失败测试：`hand-efficiency` 省略时等于三者最优
- [x] 6.1.3 先写失败测试：`meld-efficiency` 省略时回显来源
- [x] 6.1.4 先写失败测试：三门齐全返回无解错误，退出码 2
- [x] 6.1.5 先写失败测试：显式优先、非川麻拒绝 `--lack-suit`
- [x] 6.1.6 `resolve_lack` 去掉必填错误
- [x] 6.1.7 两个向听命令调用枚举包装并回显
- [x] 6.1.8 `winning-hand` 渲染 `inputs` 来源与候选
- [x] 6.1.9 三语文案：`定缺` / 「枚举三门」
- [x] 6.1.10 旧显式牌例与退出码回归

## 7. 构建：元数据化与既有测试迁移

- [x] 7.1.1 `Variant::requires_lack_suit` 文档改为牌局层元数据
- [x] 7.1.2 既有「缺定缺报错」测试改为枚举断言，记录旧值/新值
- [x] 7.1.3 `requires_lack_suit = true/false` 不再影响分析，补对照测试
- [x] 7.1.4 `Error::LackSuitRequired` 保留并标注分析路径不再产生
- [x] 7.1.5 跑全工作区回归

## 8. 规格与文档

- [x] 8.1 更新 `sichuan-config` delta：`requires_lack_suit` 元数据化
- [x] 8.2 更新 `sichuan-scoring` delta：三门枚举、候选、无解错误
- [x] 8.3 更新 `cli` delta：`--lack-suit` 可选、来源回显、无解退出码
- [x] 8.4 更新 `rust/README.md` 状态与已知限制
- [x] 8.5 更新根 `README.md` / `README-zh.md` 的川麻命令说明
- [x] 8.6 不修改 `docs/README.md`、`docs/riichi.md`、`docs/sichuan.md`、`docs/mcr.md`
- [x] 8.7 记录三倍牌效工作量的 release 实测数字

## 9. 审查、测试与归档

- [x] 9.1 规则复核：候选筛选、去重前提、排序、无解文案
- [x] 9.2 工程复核：公共 API、JSON additive、错误信息、配置键
- [x] 9.3 契约复核：显式牌例、旧退出码、非川麻 `--lack-suit` 拒绝
- [x] 9.4 `cargo test --workspace`
- [x] 9.5 `cargo fmt --all --check`
- [x] 9.6 `cargo clippy --all-targets -- -D warnings`
- [x] 9.7 `openspec validate --all --strict`
- [x] 9.8 `openspec doctor`
- [x] 9.9 `git diff --check`
- [x] 9.10 记录 `HEAD`、命令、结果、残余风险
- [ ] 9.11 全部完成后 `openspec archive sichuan-lack-suit-enumeration --yes`
- [ ] 9.12 归档后提交并推送

## 10. 实施记录

### 测试迁移（7.1.2）

- `sichuan_fans.rs` 幺九牌例改为不含字牌的两门手牌，避免川麻牌集外的牌；
- `sichuan_hora.rs`、`winning_hand_boundary.rs` 从「缺定缺报错」改为「枚举得到来源与候选」。
- 旧值：`--lack-suit` 缺省 → `Error::LackSuitRequired` / 退出码 2；
  新值：缺省 → 枚举，和牌返回 `lack_suit_source = "enumerated"`，向听取三门最优。

### 性能实测（8.7）

release、`aarch64-apple-darwin`、库内 500 次/项、三轮：

| 定缺 | 单次耗时 |
| --- | --- |
| `m` | 0.002 ms |
| `p` | 0.005 ms |
| `s` | 0.038–0.039 ms |
| 省略（枚举） | 0.046–0.047 ms |

枚举 ≈ 三次单门之和（1.00–1.02），相对最重单门约 1.19–1.21 倍。不作为门禁。

### QA 证据（9.10）

- 基线 `HEAD`：`4eb338f`（本记录提交前）。
- `cargo test --workspace`：474 passed，0 failed。
- `cargo fmt --all --check`：通过。
- `cargo clippy --all-targets -- -D warnings`：通过（把 `Option::is_none_or` 改成 `match`，满足 MSRV 1.75）。
- `openspec validate --all --strict`：12 passed。
- `openspec doctor`：正常。
- `git diff --check`：干净。

验收命令（debug 二进制）：

```text
winning-hand 123m456m789m123p11p --winning-tile 1p --variant sichuan --self-draw --lang zh
→ 定缺: s（枚举三门）；平胡 + 自摸；2 番；exit 0
winning-hand 123m234m456m789m11m --winning-tile 1m --variant sichuan --lang zh
→ 定缺: p（枚举三门，候选 p/s）；清一色；4 番；exit 0
winning-hand 123m456m456p789s55p --winning-tile 5p --variant sichuan --lang zh
→ exit 2；缺一门无解：m 6 张、p 5 张、s 3 张，逐门列出不成立原因
hand-efficiency 123m456m789p11s22p --variant sichuan --lang zh
→ 定缺: s（枚举三门）；2 向听；进张 1 种 2 张；与显式 --lack-suit s 逐字段一致
```

逐字段一致性：`explicit_hand_efficiency_matches_single_run` 比对 `EfficiencyInfo` 全字段与选择；
`enumerated_winning_matches_explicit` 比对番数、符数、点数、番型与输入回显。

残余风险：

- `NoLackSuitSolution` 使 `Error` 新增变体；`Error` 未 `#[non_exhaustive]`，下游穷举 `match` 需补分支（proposal 已声明）。
- 和牌只算一次并取 `m` < `p` < `s` 的第一个候选；候选都不在手牌里，当前规则下同值，若未来定缺影响番型需改为逐候选计算。
- 枚举把川麻向听最坏工作量提高到三次；相对最重单门约 1.2 倍，但相对最轻单门可高一个数量级，性能仍不作为门禁。
