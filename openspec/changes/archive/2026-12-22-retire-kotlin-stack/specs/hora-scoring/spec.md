## MODIFIED Requirements

### Requirement: 和牌输入校验

和牌分析 MUST 接受 13 或 14 张的规范化手牌（`门清张数 + 副露组数 × 3`），并拒绝空手牌、副露多于 4 组、
任一种牌超过 4 张、以及 `14` 张时和牌张不在手牌中。Rust 入口只接受 `tiles` 形态；
手牌加和牌张仍不构成和牌形时 MUST 返回错误。

#### Scenario: 和牌张不在手牌

- **WHEN** 传入 14 张手牌，但 `agari` 不在其中
- **THEN** MUST 返回 `agariNotInTiles` 错误

#### Scenario: 手牌不构成和牌形

- **WHEN** 传入 13 张手牌与和牌张，二者相加仍无法组成 4 面子 1 将或七对、国士
- **THEN** MUST 返回和牌形错误，且 MUST NOT 返回空结果
