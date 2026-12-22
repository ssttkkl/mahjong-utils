# MCR Scoring Delta

## ADDED Requirements

### Requirement: 国标缺风时保留起和判定并说明

国标和牌分析在自风/场风未给出时 MUST 按「不匹配」计算圈风刻、门风刻，
`counted_fan`、`minimum_fan_met` 与起和判定 MUST 与旧实现一致：便捷入口仍 MUST 返回
`BelowMinimumFan`，分析接口与 CLI 仍 MUST 保留明细。MUST NOT 因缺风阻断分析，
MUST NOT 推断缺失的风。

手牌含风牌且风未给出时，结果 MUST 带 `limitations`，列出缺失项并说明
圈风刻/门风刻可能少计、结论可能翻转。风齐全时 `limitations` MUST 为空。

#### Scenario: 缺风保留 7 番与说明

- **WHEN** 分析 `111z222z345m678p99s`，和牌张 `9s`，未给出自风/场风
- **THEN** 分析结果 `counted_fan` MUST 为 7、`minimum_fan_met` MUST 为 `false`，
  `limitations` MUST 含 `seat_wind`、`round_wind`，且便捷入口 MUST 返回 `BelowMinimumFan`

#### Scenario: 风齐全仍按 8 番判定

- **WHEN** 同一手牌给出自风 East、场风 South
- **THEN** `counted_fan` MUST 为 9，`minimum_fan_met` MUST 为 `true`，`limitations` MUST 为空

### Requirement: 低层国标引擎拒绝宝牌输入

`McrEngine::score` 在 `ScoreContext.bonus_tiles > 0` 时 MUST 返回可识别错误，
MUST NOT 静默忽略宝牌数。

#### Scenario: 低层拒绝宝牌

- **WHEN** 直接调用 `McrEngine::score` 且 `bonus_tiles = 1`
- **THEN** MUST 返回 `Unsupported`，错误信息 MUST 说明国标不接受宝牌
