## MODIFIED Requirements

### Requirement: 进张排除已被自己用满的牌

进张集合 MUST 排除那些在自己手牌与副露中已经出现 4 张的牌。
`structural_distance` MUST 保留纯结构向听数，不受四张上限影响；`distance` MUST 使用排除后的有效值。

#### Scenario: 四张用满导致的结构差

- **WHEN** 分析 `"111z222z333z4444z"`
- **THEN** `structural_distance` MUST 为 `0`，`distance` MUST 为 `1`

### Requirement: 好型进张与改良只在适用向听计算

好型进张 MUST 仅在向听数为 1 时计算，其余情况为 `null`。
改良 MUST 仅在听牌（向听数 0）时计算，包含能让进张数增加的牌及其对应弃牌。

#### Scenario: 一向听的好型进张

- **WHEN** 一向听手牌的进张中存在使听牌张数大于 4 的牌
- **THEN** 该牌 MUST 出现在 `good_shape_advance` 中，且 `good_shape_advance_count` MUST 大于 4

#### Scenario: 非听牌不算改良

- **WHEN** 分析两向听手牌
- **THEN** `improvement` MUST 为 `null`
