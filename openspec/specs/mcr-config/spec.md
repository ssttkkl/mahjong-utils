# MCR Config

## Purpose

定义国标规则配置的契约：`structural.min_fan`、`mcr.flower_value`、`mcr.no_fan_hand_value` 与
`mcr.one_open_one_concealed_kong_five_fan` 全部接入 `McrEngine`，覆盖即生效；
尚未实现的选项标记不可用并以 `UnsupportedOption` 拒绝覆盖。

## Requirements

### Requirement: 国标配置契约与现有引擎对齐

`McrConfig` MUST 至少定义以下选项，并标明当前可用性：

| key | 类型 | 默认 | 当前可用 |
| --- | --- | --- | --- |
| `structural.min_fan` | Int 0..=u16::MAX | 8 | 是 |
| `mcr.flower_value` | Int 0..=u16::MAX | 1 | 是 |
| `mcr.no_fan_hand_value` | Int 0..=u16::MAX | 8 | 是 |
| `mcr.one_open_one_concealed_kong_five_fan` | Bool | `false` | 是 |

`structural.min_fan` MUST 与 `McrEngine::minimum_fan` 使用同一来源。
`mcr.flower_value` MUST 只影响花牌番值，MUST NOT 让花牌进入和牌形、向听或分解，
且 MUST NOT 计入起和番。
`mcr.no_fan_hand_value` MUST 只用于无番和兜底（除花牌外没有任何番种时计该番）。
`mcr.one_open_one_concealed_kong_five_fan` 默认关闭；开启时一明一暗杠按 5 番计，
默认关闭时明杠与暗杠分开计。

#### Scenario: 修改起和番

- **WHEN** 设置 `structural.min_fan = 6`
- **THEN** `McrEngine::minimum_fan` MUST 为 6，低于 6 番的结果 MUST 标记未达起和

#### Scenario: 花牌分值覆盖生效

- **WHEN** 设置 `mcr.flower_value = 2` 并分析带 2 张花牌的国标和牌
- **THEN** 花牌番种 MUST 为 2 番 × 2 = 4 番，计入总番但 MUST NOT 计入起和番

#### Scenario: 无番和兜底值覆盖生效

- **WHEN** 设置 `mcr.no_fan_hand_value = 6`，且除花牌外没有任何番种
- **THEN** 无番和 MUST 计 6 番并计入起和番

#### Scenario: 一明一暗杠五番覆盖生效

- **WHEN** 开启 `mcr.one_open_one_concealed_kong_five_fan`，手牌含一明杠一暗杠
- **THEN** MUST 以「一明一暗杠」5 番单位代替分开的明杠与暗杠番

### Requirement: 未实现选项不伪造结果

MCR 计分引擎尚未读取的配置项 MUST 在 `rules` schema 中标记为不可用。
覆盖不可用选项 MUST 返回 `UnsupportedOption`，MUST NOT 静默忽略或返回零分。
分析命令 MUST NOT 因配置层而放宽 MCR 支持矩阵。

#### Scenario: schema 可见

- **WHEN** 执行 `mahjong rules --variant mcr --json`
- **THEN** 输出 MUST 列出全部 MCR 选项，且已接线的四项均标明 `available: true`

#### Scenario: 分析命令保持支持矩阵

- **WHEN** 执行 `mahjong winning-hand ... --variant mcr`
- **THEN** 行为 MUST 与未引入配置层时一致，由 `mcr-complete-support` 决定是否支持
