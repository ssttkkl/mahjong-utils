## ADDED Requirements

### Requirement: 七对向听遵循规则的七对口径

七对向听 MUST 读取当前规则的 `seven_pairs_allows_quad`。
该字段为 `false` 时，四张同种牌 MUST 只计一个对子，其余两张 MUST 作为浮牌。
该字段为 `true` 时，四张同种牌 MUST 计两个对子；13 张形态的对子数 MUST 为每种牌
`count / 2` 的和，向听数 MUST 为 `6 - 对子数`；14 张形态 MUST 允许 `-1` 和牌。
进张 MUST 为尚未用满 4 张的奇数张牌种；严格模式同样 MUST 排除已用满 4 张的牌种。

#### Scenario: 日麻龙七对形状仍是二向听

- **WHEN** 使用 `Variant::riichi()` 分析 `"1111m22334455p6m"`，无副露
- **THEN** 七对向听 MUST 为 `2`，MUST NOT 判定为听牌

#### Scenario: 川麻龙七对听牌

- **WHEN** 使用 `Variant::sichuan()` 分析 `"1111m22334455p6m"`，无副露且定缺索
- **THEN** 七对向听 MUST 为 `0`，进张 MUST 包含 `6m`

#### Scenario: 四张同牌按七对形分解

- **WHEN** 使用 `Variant::mcr()` 分析 `"1111m22334455p66s"`，和牌张 `6s`
- **THEN** MUST 产出七对和牌形，且四张 `1m` MUST 计为两个对子
