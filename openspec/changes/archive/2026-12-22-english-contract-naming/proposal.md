# Proposal: english-contract-naming

## Why

CLI 命令与库入口沿用日麻罗马音：`shanten`、`furo-chance`、`hora`、`tsumo`、`ron`。
库已支持国标与川麻，这套命名对非日麻变体和英文使用者不友好，也让 CLI 与库的契约面
无法用同一套描述性英文表达。

用户决议：先梳理一版契约名词，再按表改名。改名只动标识符与契约字段，不改规则语义。

## What Changes

- CLI 命令改为描述性英文：`hand-efficiency`、`meld-efficiency`、`winning-hand`、`score`。
- CLI 选项去掉罗马音：`--melds`、`--winning-tile`、`--self-draw` / `--discard-win`、`--no-chow`、
  `--bonus-tiles`、`--seat-wind`、`--dealer`。
- 隐藏兼容别名：`shanten`、`--tsumo`、`--ron`、`--dora`；范围只取 `mahjong-utils-app` 英文界面出现的词。
- 库入口改为 `hand_efficiency()`、`meld_efficiency()`、`winning_hand()`，对应类型改为
  `EfficiencyInfo`、`MeldEfficiency`、`WinningHand`、`WinningShape`。
- 结构枚举改为英文麻将通用词：`MeldKind::{Chow,Pung,Kong,ConcealedKong}`、
  `MeldSource::Melded`、`Wait::{Pair,DoublePair,TwoSided,Inside,Edge}`、
  `Suit::{Characters,Dots,Bamboo}`。
- 计分 API 去掉 `yaku` / `han` / `fu` 罗马音：`PatternHit`、`ExtraPatterns`、
  `PointOptions`；`Fan` / `Minipoints` 作为字段名。
- JSON 字段与 Rust 字段同名，旧字段不保留别名。

## Capabilities

### Modified Capabilities

- `cli`：命令、选项、JSON 字段与输出标签。
- `shanten-analysis`：结果字段改为 `distance` / `structural_distance` / `good_shape_advance_count`。
- `hora-scoring`：和牌、番种与计分 API。

## Impact

- 破坏性改名；crate 未发布，不提供兼容别名。
- 测试、规格、`DOMAIN_GLOSSARY.md` 与 README 需同步。
- 行为、数值与规则判定不变；迁移后用现有测试做回归；当前全仓 223 个测试。

## 非目标

- 不改变任何规则语义、牌张编码或序列化取值。
- 不重命名国标/川麻的专有名词与番种显示名。
- 不把 `riichi` / `mcr` / `sichuan` 改成其他名字。
- 不引入旧库类型别名；CLI 只保留 app 英文界面可见的隐藏别名。
- 不处理 `binding-contract` 主规格的退役；Kotlin entry / Python / JS 绑定的移除另案跟进。
