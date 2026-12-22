## MODIFIED Requirements

### Requirement: 规则选项影响判定与计值

`WinningHandOptions` MUST 支持：无限点数（青天井）、食断、连风雀头 2 符或 4 符、切上满贯、累计役满、多倍役满、复合役满。
对应字段 MUST 为 `unlimited_points`、`allow_open_all_simples`、`double_wind_pair_four_fu`、
`round_up_mangan`、`counted_limit`、`multiple_limits`、`compound_limits`。
任一选项 MUST 只影响其声明的判定或计值环节，不得隐式改变其他规则。

#### Scenario: 禁止食断

- **WHEN** 启用 `allow_open_all_simples = false`，手牌有副露且仅满足断幺条件
- **THEN** 断幺 MUST 视为门清限定，副露时不计入番数
