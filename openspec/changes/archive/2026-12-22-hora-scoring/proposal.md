# Proposal: hora-scoring

## Why

本 change 从 `multi-variant-support` 拆出。番种判断与和牌分析不属于基本建模阶段，但实现已存在：
日麻 44 役种与符点、国标 78 个形状番种与最大权和、川麻单局番型与支付。它们需要独立验收、独立校正，
不应阻塞建模范围。拆分前的完整动机与 Kotlin 硬编码问题见 `../multi-variant-support/proposal.md` 的 Why。

## What Changes

### 行为

- 和牌分析返回全部合法和牌形与全部分解及其计分结果，按引擎排序；便捷入口返回最优项，并列结果保留。
- 役种与番种改为稳定 id + 显示名 + 取值 + 互斥标识 + 判定函数；判定只依赖统一手牌视图。
- 计分改为可插拔引擎：日麻（番符点数）、国标（番种定值、8 番起和、最大权和）、川麻（翻倍、根、杠分）。
- 花牌只影响计分，不影响面子、雀头、听牌形与分解。
- 日麻提供高层 `hora` 入口：门清牌、副露、和牌张、自摸、宝牌、自风、场风、额外役种与规则选项，
  返回和牌形、役种、番、符与庄闲点数；`HoraOptions` 覆盖青天井、食断、连风雀头符、切上满贯、
  累计役满、多倍役满与复合役满。
- 额外役种（立直、一发、岭上、抢杠、海底、河底、双立直、天和、地和）由调用方传入，不参与手牌判定。
- 提供 `points_by_han_fu` 番符点数查询，以及副露文本解析与输出（`123m` / `111z` / `1111z` / `0550m`）。

### 实现

- `mahjong-core`：`decompose`（和牌形枚举与待ち解释）、`view`（判定用派生量）、`score`（引擎契约与排序）。
- `mahjong-variants`：`riichi`、`mcr`、`sichuan` 三套引擎与番种表。

## Capabilities

### New Capabilities

- 无新增能力；`rules-variant` 的计分引擎契约 requirement 由本 change 的 delta 增补。

### Modified Capabilities

- `hora-scoring`：全候选输出、番种数据化、可插拔计分引擎、花牌只影响计分。
- `rules-variant`：计分引擎以统一手牌视图接收输入。

## Impact

- 受影响文件：`rust/crates/mahjong-core/src/{decompose,view,score}.rs`、`rust/crates/mahjong-variants/src/*`。
- 已完成：日麻 6 番 30 符基线（庄 18000 / 闲 12000）逐项一致；国标 78 个形状番种与互斥最大权和；川麻单局番型与支付。
- 未完成：国标 `全不靠`、`七星不靠`、`组合龙`；川麻血战桌面结算；番种取值与互斥矩阵的权威校正（均已移出本 change）。
- 验证：195 个 Rust 测试通过，其中日麻对拍测试 112 个（`parity_hora` 37、`parity_points` 11、`parity_yaku` 27、
  `parity_shanten` 22、`parity_furo_chance` 6、`parity_tile` 5、`parity_meld` 9 等）。

## 非目标

- 基本牌张、牌集与规则建模：见 `../multi-variant-support/`。
- 绑定、入口与发布：见 `../binding-contract/`。
- 补花摸牌的对局流程；本库只处理“已确定手牌 + 花牌集合”的分析。
- 川麻桌面级结算（查花猪、查大叫、多家和牌）：需要牌局状态。
- 国标 `全不靠`、`七星不靠`、`组合龙`：需要“无将”分解形态。
- 国标番种取值与川麻地区口径的权威校正：需要外部权威来源与逐条核对。

## 后续

以下内容从本 change 移出，归档后按独立 change 推进：

1. 无将分解形态与 3 个国标番种（`全不靠`、`七星不靠`、`组合龙`）。
2. 国标番种表与互斥矩阵的权威校正，以及每条番种的回归牌例。
3. 川麻血战桌面结算（查花猪、查大叫、多家和牌）。

## 遗留问题

1. 国标番种表与互斥规则的权威来源，用于校正 78 个已实现番种与互斥矩阵。
2. 川麻地区口径（刮风下雨、加底、查叫赔付）；当前按成都血战通用规则实现并暴露为可配置项。

## 归档顺序

本 change 的 `rules-variant` delta 增补 `multi-variant-support` 建立的 `rules-variant` 主规格，
因此 MUST 先归档 `../multi-variant-support/`，再归档本 change；`binding-contract` 在两份主规格同步之后再归档。

