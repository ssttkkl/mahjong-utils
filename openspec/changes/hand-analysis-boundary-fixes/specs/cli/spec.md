# CLI Delta

## ADDED Requirements

### Requirement: 和牌 JSON 回显输入与条件

成功 `winning-hand` JSON MUST 在 `data` 中 additive 增加：

- `inputs`：`bonus_tiles`、`seat_wind`、`round_wind`、`extra_patterns`、
  `mcr_context`、`lack_suit`；
- `assumptions`：`conditional`、`unresolved_inputs`、`notes`。

旧字段 MUST 保持原名与语义。未提供风时 `inputs.seat_wind` / `inputs.round_wind` MUST 为 `null`。
条件结果 MUST 在文本输出末尾追加可读提示。

#### Scenario: 缺风 JSON

- **WHEN** 执行 `mahjong winning-hand 111z234m567p789s22m --winning-tile 2m --json`
- **THEN** `data.assumptions.conditional` MUST 为 `true`，
  `data.assumptions.unresolved_inputs` MUST 含 `seat_wind`、`round_wind`，
  且 `data.inputs` MUST 存在

#### Scenario: 旧字段不变

- **WHEN** 解析同一 JSON
- **THEN** `data.fan`、`data.points`、`data.patterns` MUST 保持原有字段名

### Requirement: 进张 JSON 标注口径

`hand-efficiency` / `meld-efficiency` 的 JSON MUST 增加
`data.advance_count_scope = "self_view"`。旧字段 MUST 保持不变。

#### Scenario: 进张口径字段

- **WHEN** 执行 `mahjong hand-efficiency ... --json`
- **THEN** `data.advance_count_scope` MUST 为 `"self_view"`
