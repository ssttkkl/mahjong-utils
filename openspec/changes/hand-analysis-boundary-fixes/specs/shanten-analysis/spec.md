# Shanten Analysis Delta

## MODIFIED Requirements

### Requirement: 进张张数为自家视角上限

`EfficiencyInfo.advance_count` MUST 表示只扣自家手牌与副露已用牌后的剩余张数上限。
它 MUST NOT 扣牌河、对手副露、宝牌指示牌或任何未给出的牌局状态。
字段文档与 CLI JSON MUST 明确标注 `advance_count_scope = "self_view"`。

#### Scenario: JSON 标注口径

- **WHEN** 执行 `mahjong hand-efficiency ... --json`
- **THEN** `data.advance_count_scope` MUST 为 `"self_view"`

#### Scenario: 不扣对手信息

- **WHEN** 同一手牌在未知牌河与对手副露的情况下分析
- **THEN** `advance_count` MUST 只按牌集张数减自家已用牌计算
