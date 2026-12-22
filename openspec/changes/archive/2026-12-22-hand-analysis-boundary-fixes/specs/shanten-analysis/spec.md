# Shanten Analysis Delta

## MODIFIED Requirements

### Requirement: 向听结果包含进张数与改良

向听结果 MUST 提供进张集合、进张张数、好型进张集合与好型进张张数。
进张张数 MUST 按每种牌的剩余张数累加，已用满的牌 MUST 计为 0。
13 张形态 MUST 提供改良张集合，改良 MUST 指不降低向听数但能改善后续进张的牌。
`EfficiencyInfo.advance_count` MUST 表示只扣自家手牌与副露已用牌后的剩余张数上限。
它 MUST NOT 扣牌河、对手副露、宝牌指示牌或任何未给出的牌局状态。
字段文档与 CLI JSON MUST 明确标注 `advance_count_scope = "self_view"`。

#### Scenario: 进张张数

- **WHEN** 13 张手牌有 2 种进张，分别剩余 4 张与 3 张
- **THEN** 进张张数 MUST 为 `7`

#### Scenario: 好型进张

- **WHEN** 手牌已有雀头且进张可形成两面
- **THEN** 好型进张集合 MUST 包含该牌，且张数按剩余张数累加

#### Scenario: JSON 标注口径

- **WHEN** 执行 `mahjong hand-efficiency ... --json`
- **THEN** `data.advance_count_scope` MUST 为 `"self_view"`

#### Scenario: 不扣对手信息

- **WHEN** 同一手牌在未知牌河与对手副露的情况下分析
- **THEN** `advance_count` MUST 只按牌集张数减自家已用牌计算
