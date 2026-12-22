# Riichi Config

## Purpose

定义日麻规则配置的选项表：riichi.* 八项开关与默认值，以及默认 preset 必须逐项复现现有日麻行为。
## Requirements
### Requirement: 日麻计分选项完整暴露

`RiichiConfig` MUST 暴露以下选项，默认值 MUST 与现有 `WinningHandOptions::DEFAULT` 相等：

| key | 类型 | 默认 |
| --- | --- | --- |
| `riichi.unlimited_points` | Bool | `false` |
| `riichi.allow_open_all_simples` | Bool | `true` |
| `riichi.double_wind_pair_four_fu` | Bool | `true` |
| `riichi.round_up_mangan` | Bool | `false` |
| `riichi.counted_limit` | Bool | `true` |
| `riichi.multiple_limits` | Bool | `true` |
| `riichi.compound_limits` | Bool | `true` |
| `riichi.allow_no_yaku` | Bool | `false` |
| `riichi.ron_winning_pung_open` | Bool | `true` |

选项 MUST 只影响其声明的判定或计值环节。
配置 MUST NOT 把日麻选项应用到川麻或国标。

#### Scenario: 关闭食断

- **WHEN** 对日麻配置设置 `riichi.allow_open_all_simples = false`，分析有副露的断幺手牌
- **THEN** 断幺 MUST NOT 计入番数

#### Scenario: 切上满贯

- **WHEN** 设置 `riichi.round_up_mangan = true`，分析 3 番 60 符
- **THEN** 支付 MUST 为满贯

#### Scenario: 无役默认拒绝

- **WHEN** 使用默认日麻 preset 分析无役手牌
- **THEN** 高层入口 MUST 返回 `NoYaku`；设置 `riichi.allow_no_yaku = true` 后才允许返回 0 番

### Requirement: 日麻结构差异仍由 Variant 控制

日麻的 `structural.min_fan`、`structural.allows_chi`、`structural.requires_lack_suit`、
`structural.seven_pairs_allows_quad` MUST 可覆盖。
默认日麻 MUST 为 0 番起和、可吃、不要求定缺、七对不允许四张同牌。
结构覆盖 MUST NOT 引入字牌、花牌或十三幺以外的形态。

#### Scenario: 严格七对

- **WHEN** 使用默认日麻结构配置分析 `1111m22334455p66m`
- **THEN** 七对 MUST NOT 成立

#### Scenario: 七对四张同牌

- **WHEN** 覆盖 `structural.seven_pairs_allows_quad = true`
- **THEN** 同一手牌 MUST 可分解为七对，且 `effective()` MUST 标明该覆盖

### Requirement: 日麻默认行为不回归

`RiichiConfig::default()` 转换回 `WinningHandOptions` MUST 与旧默认逐字段相等；
`ron_winning_pung_open` MUST 默认为 `true`，使旧牌例的番、符、点数保持不变。
未给出 `--rules` / `--rule-preset` 时，CLI 日麻牌例的番、符、点数 MUST 与 change 前完全一致。

#### Scenario: 默认对拍

- **WHEN** 比较 `RiichiConfig::default().to_options()` 与 `WinningHandOptions::DEFAULT`
- **THEN** 全部字段 MUST 相等，且 `ron_winning_pung_open` MUST 为 `true`

#### Scenario: CLI 默认

- **WHEN** 执行既有日麻 `winning-hand` 命令且不提供规则配置
- **THEN** 输出番符点数 MUST 与 change 前的回归值相同

### Requirement: 荣和完成刻子的明暗可配置

`RiichiConfig` MUST 增加 `ron_winning_pung_open`，对应配置 key
`riichi.ron_winning_pung_open`，类型 `Bool`，默认 `true`，`available = true`。

语义：

- `true`：`Wait::DoublePair` 荣和时，和牌张完成的那副刻子 MUST 按明刻计符，
  且 MUST NOT 计入暗刻数量。
- `false`：该刻子 MUST 按暗刻计符，且 MUST 计入暗刻数量。
- 该开关 MUST 只影响荣和完成的那一副刻子，MUST NOT 改变其它明刻、暗刻、杠或副露。

符数、三暗刻、四暗刻 MUST 读取同一个开关，MUST NOT 出现符按明刻、暗刻数按暗刻的分叉。

#### Scenario: 默认按明刻

- **WHEN** 使用默认 `riichi.ron_winning_pung_open = true` 分析对碰荣和
- **THEN** 和牌张完成的刻子 MUST 按明刻计符，且 MUST NOT 计入暗刻

#### Scenario: 配置为暗刻

- **WHEN** 设置 `riichi.ron_winning_pung_open = false` 分析同一手牌
- **THEN** 该刻子 MUST 按暗刻计符，三暗刻/四暗刻计数 MUST 相应增加

#### Scenario: schema 可见

- **WHEN** 执行 `mahjong rules --variant riichi --json`
- **THEN** `data.options` MUST 含 `riichi.ron_winning_pung_open`，默认 `true`，`available: true`
