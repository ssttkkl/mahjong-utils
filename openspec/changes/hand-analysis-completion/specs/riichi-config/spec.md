# Riichi Config Delta

## ADDED Requirements

### Requirement: 荣和完成刻子的明暗可配置

`RiichiConfig` MUST 增加 `ron_winning_pung_open`，对应配置 key
`riichi.ron_winning_pung_open`，类型 `Bool`，默认 `true`，`available = true`。

语义：

- `true`：`Wait::DoublePair` 荣和时，和牌张完成的那副刻子 MUST 按明刻计符，
  且 MUST NOT 计入暗刻数量。
- `false`：该刻子 MUST 按暗刻计符，且 MUST 计入暗刻数量。
- 该开关 MUST 只影响荣和完成的那一副刻子，MUST NOT 改变其它明刻、暗刻、杠或副露。

符数、三暗刻、四暗刻 MUST 读取同一个开关，MUST NOT 出现符按明刻、暗刻数按暗刻的分叉。

#### Scenario: 默认按明刻

- **WHEN** 使用默认 `riichi.ron_winning_pung_open = true` 分析对碰荣和
- **THEN** 和牌张完成的刻子 MUST 按明刻计符，且 MUST NOT 计入暗刻

#### Scenario: 配置为暗刻

- **WHEN** 设置 `riichi.ron_winning_pung_open = false` 分析同一手牌
- **THEN** 该刻子 MUST 按暗刻计符，三暗刻/四暗刻计数 MUST 相应增加

#### Scenario: schema 可见

- **WHEN** 执行 `mahjong rules --variant riichi --json`
- **THEN** `data.options` MUST 含 `riichi.ron_winning_pung_open`，默认 `true`，`available: true`
