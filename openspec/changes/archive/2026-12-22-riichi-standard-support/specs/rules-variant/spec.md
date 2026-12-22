## ADDED Requirements

### Requirement: 七对四张同牌口径由规则声明

`Variant` MUST 声明 `seven_pairs_allows_quad`，用于决定七对中四张同种牌是否可按两个对子计算。
`Variant::riichi()` MUST 为 `false`；`Variant::sichuan()` 与 `Variant::mcr()` MUST 为 `true`。
和牌分解与七对向听 MUST 读取同一字段，MUST NOT 按规则名称分支。
该字段只影响七对形态，MUST NOT 改变标准形、国士、牌集或副露约束。

#### Scenario: 日麻规则声明

- **WHEN** 读取 `Variant::riichi().seven_pairs_allows_quad`
- **THEN** MUST 为 `false`

#### Scenario: 川麻与国标规则声明

- **WHEN** 读取 `Variant::sichuan().seven_pairs_allows_quad` 与 `Variant::mcr().seven_pairs_allows_quad`
- **THEN** 两者 MUST 为 `true`

#### Scenario: 同一字段驱动分解与向听

- **WHEN** 某规则的 `seven_pairs_allows_quad = false`
- **THEN** 该规则的七对和牌分解与七对向听 MUST 都不把四张同牌计为两个对子
