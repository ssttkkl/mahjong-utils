# MCR Config

## Purpose

定义国标规则配置的契约：structural.min_fan 接入现有 McrEngine，其余选项标记不可用并以 UnsupportedOption 拒绝覆盖。

## Requirements

### Requirement: 国标配置契约与现有引擎对齐

`McrConfig` MUST 至少定义以下选项，并标明当前可用性：

| key | 类型 | 默认 | 当前可用 |
| --- | --- | --- | --- |
| `structural.min_fan` | Int 0..=u16::MAX | 8 | 是 |
| `mcr.flower_value` | Int 0..=u16::MAX | 1 | 否 |
| `mcr.no_fan_hand_value` | Int 0..=u16::MAX | 8 | 否 |
| `mcr.one_open_one_concealed_kong_five_fan` | Bool | `false` | 否 |

`structural.min_fan` MUST 与 `McrEngine::minimum_fan` 使用同一来源。
`mcr.flower_value` MUST 只影响花牌番值，MUST NOT 让花牌进入和牌形、向听或分解。
`mcr.no_fan_hand_value` MUST 只用于无番和兜底。
`mcr.one_open_one_concealed_kong_five_fan` 默认关闭；开启时只影响对应杠番组合。

#### Scenario: 修改起和番

- **WHEN** 设置 `structural.min_fan = 6`
- **THEN** `McrEngine::minimum_fan` MUST 为 6，低于 6 番的结果 MUST 标记未达起和

#### Scenario: 未接线的花牌分值

- **WHEN** 设置 `mcr.flower_value = 2`
- **THEN** MUST 返回 `UnsupportedOption`，MUST NOT 返回修改后的番数

#### Scenario: 未接线的可选杠番

- **WHEN** 开启 `mcr.one_open_one_concealed_kong_five_fan`
- **THEN** MUST 返回 `UnsupportedOption`，MUST NOT 伪造该地方口径的番值

### Requirement: 未实现选项不伪造结果

MCR 计分引擎尚未读取的配置项 MUST 在 `rules` schema 中标记为不可用。
覆盖不可用选项 MUST 返回 `UnsupportedOption`，MUST NOT 静默忽略或返回零分。
分析命令 MUST NOT 因配置层而放宽 `mcr-complete-support` 定义的 MCR 支持矩阵。
MCR 引擎补齐花牌、无番和与可选杠番后，对应选项 MUST 改为可用，并与
`mcr-complete-support` 的正式默认值对拍。

#### Scenario: schema 可见

- **WHEN** 执行 `mahjong rules --variant mcr --json`
- **THEN** 输出 MUST 列出 MCR 选项，并标明 `structural.min_fan` 可用、其余三项不可用

#### Scenario: 分析命令保持原有支持矩阵

- **WHEN** 执行 `mahjong winning-hand ... --variant mcr`
- **THEN** 行为 MUST 与未引入配置层时一致，由 `mcr-complete-support` 决定是否支持
