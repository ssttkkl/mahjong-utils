# MCR Scoring Delta

## ADDED Requirements

### Requirement: 国标缺风时不硬判起和

国标 `winning_hand` 在 `counted_fan < minimum_fan` 且手牌含风牌、自风/场风未给出时，
MUST NOT 返回 `BelowMinimumFan`。
MUST 返回当前候选结果，`minimum_fan_met = false`，并设置
`assumptions.conditional = true` 与对应 `unresolved_inputs`。
风齐全时 MUST 保持原有起和错误语义。

#### Scenario: 缺风保留 7 番

- **WHEN** 分析 `111z222z345m678p99s`，和牌张 `9s`，未给出自风/场风
- **THEN** `counted_fan` MUST 为 7，`minimum_fan_met` MUST 为 `false`，
  `assumptions.conditional` MUST 为 `true`，MUST NOT 返回 `BelowMinimumFan`

#### Scenario: 风齐全仍按 8 番判定

- **WHEN** 同一手牌给出自风 East、场风 South
- **THEN** `counted_fan` MUST 为 9，`minimum_fan_met` MUST 为 `true`

### Requirement: 低层国标引擎拒绝宝牌输入

`McrEngine::score` 在 `ScoreContext.bonus_tiles > 0` 时 MUST 返回可识别错误，
MUST NOT 静默忽略宝牌数。

#### Scenario: 低层拒绝宝牌

- **WHEN** 直接调用 `McrEngine::score` 且 `bonus_tiles = 1`
- **THEN** MUST 返回 `Unsupported`，错误信息 MUST 说明国标不接受宝牌
