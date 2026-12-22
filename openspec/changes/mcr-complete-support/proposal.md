# Proposal: mcr-complete-support

## Why

国标当前是“能跑通部分牌例”，不是“完整玩法”。代码审计结果：

- `mahjong-variants/src/mcr.rs` 有 77 个 `fan(...)` 条目（含无番和），对照权威 81 番种缺 4 个：
  花牌、全不靠、组合龙、七星不靠。
- 番种判定是布尔检测：`Fan` 只有 `id/name/value`，`select_max_weight` 还按 `id` 去重。
  一般高、喜相逢、连六、老少副、幺九刻、四归一、双同刻等“可复计”番种全部被压成 1 次。
- 互斥表 `CONFLICTS` 只有 66 条，且至少 18 条与规则冲突，例如：
  清一色与平和、清一色与碰碰和、门前清与平和、碰碰和与门前清都被错误禁止。
  同时缺少大量“不计”关系和按副露来源排除的幺九刻关系。
- 和牌分解只有 `Standard`、`SevenPairs`、`ThirteenOrphans`；没有无将形态，
  `pair()` 对无将形态不可表达；`MeldKind` 也没有组合龙三副特殊顺子的位置。
- `McrEngine.minimum_fan = 8` 只存着不用，`ScoreResult` 没有起和判定；
  花牌已建模但没有进入计分上下文，MCR 花牌 1 番/张无法计算。
- 高层入口 `mahjong_variants::winning_hand` 硬编码 `RiichiEngine`；
  CLI 的 `winning-hand` 明确拒绝 `--variant mcr`。
- `hand-efficiency` 不识别无将形态；MCR 的全不靠/七星不靠听牌会被按普通形误算。

用户要求把“完整接入国标”作为一个 change，不拆成多个。该 change 因此同时覆盖
和牌分解、番种计数、互斥选择、起和、花牌、高层入口、CLI 与无将向听。

## What Changes

- 核心分解模型：
  - 新增 `MeldSlotKind::KnittedChow`，与可声明副露 `MeldKind` 分离；
    `KnittedChow` 只由和牌分解产生，表示 `147` / `258` / `369` 特殊顺子。
  - 新增 `Decomposition::NoPair { tiles }`，表示 14 张互不重复的无将和型。
  - 新增 `Wait::NoWait`；`WinningShape::pair()` 改为 `Option<Tile>`，
    无将形态不再 panic。
  - 新增 `KnittedStraight` 检测器，负责三花色与 147/258/369 的唯一映射。
- 国标番种：
  - 建立 81 项单一来源番表，补齐花牌、全不靠、组合龙、七星不靠。
  - 番种改为“可复计单位”：每项带单位番值、次数、受影响的副露/牌组；
    `PatternHit` 增加 `count`，`fan` 表示该条目的总番值。
  - 用最大权和独立集选择番种组合，替换当前“按 id 去重 + 贪心兜底”；
    互斥关系同时支持全局“不计”和按副露来源的“这副刻子不计幺九刻”。
  - 修正已知判定错误：平和不再要求两面；推不倒筒子集合去掉 6p/7p；
    三色三步高只允许递增 1；全双刻排除字牌；全带五只认序数牌 5；
    全求人要求 4 组副露；诸刻/诸杠系列最多同时计 1 项。
- 起和与花牌：
  - `ScoreContext` 增加花牌数量；每张花牌 1 番，但不计入 8 番起和。
  - `ScoreResult` 增加 `counted_fan`、`minimum_fan`、`minimum_fan_met`；
    无番和只在“除花牌外没有任何番种”时计 8 番。
- 高层入口：
  - 新增 `winning_hand_with_variant(variant, args)`；
    `winning_hand(args)` 保持日麻便捷入口。
  - `WinningHand` 统一承载 `engine`、`fan`、`counted_fan`、`minimum_fan`、
    `minimum_fan_met`、`minipoints: Option<u8>`、`points: Option<Points>`、花牌。
  - 分析接口保留低于起和的候选；便捷入口对低于起和的国标手牌返回
    `Error::BelowMinimumFan`。
- 向听：
  - `Form::NoPair` 进入 MCR 规则声明；
  - `hand_efficiency` 增加无将距离、进张、14 张弃牌表和结构距离；
    无将听牌不再被普通形距离掩盖。
- CLI：
  - `winning-hand --variant mcr` 可用；输出番种、次数、总番、计入起和番、
    起和线与花牌，不输出符/点数。
  - `score` 仍是日麻番符点数查询，继续拒绝 MCR。
  - `--bonus-tiles` 在 MCR 下拒绝；花牌直接写在 `<tiles>` 中。
  - 低于 8 番的 MCR 手牌仍成功输出分析结果，`minimum_fan_met = false`，
    JSON 不丢失番种明细。

## Capabilities

### Added Capabilities

- `mcr-scoring`：国标 81 番种、可复计、互斥选择、无将/组合龙、8 番起和与花牌。

### Modified Capabilities

- `rules-variant`：`Form::NoPair`、组合龙能力开关、起和番口径。
- `hora-scoring`：无将分解、组合龙面子、花牌计分上下文、统一高层入口。
- `shanten-analysis`：无将形态的距离、进张与弃牌表。
- `cli`：MCR `winning-hand` 支持矩阵、文本与 JSON 字段、起和失败语义。
- `tile-model`：明确组合龙顺子只存在于和牌视图，不是可声明副露。

## Impact

- 破坏性 API 变更（crate 未发布，不提供旧名别名）：
  - `MeldSlot.kind` 从 `MeldKind` 改为 `MeldSlotKind`；
  - `Decomposition` 新增 `NoPair`；
  - `Wait` 新增 `NoWait`；
  - `WinningShape::pair()` / `pair_kind()` 返回 `Option`；
  - `PatternHit` 新增 `count`；
  - `ScoreResult` / `WinningHand` 新增起和字段，`minipoints` / `points` 改为 `Option`；
  - `McrContext.self_draw` 删除，自摸只由 `WinningShape.self_draw` 提供。
- 受影响代码约 25 个 Rust 文件、6 处规格 delta 与 2 个文档；预计新增 400+ 条断言
  （81 番种牌例、分解完备性、互斥矩阵、起和/花牌、CLI、无将向听）。
- 现有 223 个测试必须继续通过；因 `WinningHand` 字段改为 `Option`，
  日麻测试会有机械迁移，数值不得变化。
- 不涉及 crates.io、GitHub Release、tag 或任何外部写入。
- 性能只记录，不设门禁；番种选择改为精确分支定界后记录最坏候选数。

## 非目标

- 不做国标牌局流程：补花摸牌、轮转、包牌、一炮多响、罚符、比赛编排。
- 不做川麻 `winning-hand` 或川麻血战流程。
- 不改变日麻与川麻的规则数值；只做无将/花牌带来的类型迁移。
- 不新增 crates.io 发布、容器或其他分发渠道。
- 不实现 2006 世标或地方规则差异；默认以 98 国标为基线，
  对“组合龙基本形、平和可带边张/坎张/单钓、推不倒集合”等采用通行修正并在
  `design.md` 记录口径。
- 不实现“一明一暗杠 = 5 番”的赛事惯例；按 98 规则计明杠 1 + 暗杠 2。
  如后续需要，另开规则选项。

## 验收

- 番表 81 项，`id` 唯一，番值与权威表一致；81 个牌例至少覆盖每个番种一次。
- 可复计番种按次数输出；同一手牌的 `patterns[].fan` 之和等于 `ScoreResult.fan`。
- `清一色 + 平和`、`清一色 + 碰碰和`、`门前清 + 平和` 不再被错误互斥。
- `大三元` 的三副箭刻不计幺九刻，但第 4 副幺九刻仍可计。
- 全不靠、七星不靠、组合龙、花牌各至少 3 个正例与 2 个反例；
  全不靠 + 组合龙为 24 番，七星不靠不再叠加全不靠。
- 组合龙基本形可叠加平和、不求人/门前清；和牌张在组合龙 9 张内时不计
  边张/坎张/单钓将。
- 8 番起和按“不含花牌”的番数判定；花牌 2 张 + 2 番手牌总番 4、
  计入起和 2，`minimum_fan_met = false`。
- `winning-hand --variant mcr` 文本与 JSON 均给出番种、总番、起和判定与花牌；
  `score --variant mcr` 退出码 2。
- `hand-efficiency --variant mcr` 对 13 张不同全不靠牌给出距离 0；
  对 14 张全不靠牌给出 -1；日麻/川麻不产出无将结果。
- `cargo test --workspace`、`cargo fmt --all --check`、
  `cargo clippy --all-targets --all-features -D warnings`、
  `git diff --check`、`openspec validate --all --strict`、`openspec doctor` 通过。
