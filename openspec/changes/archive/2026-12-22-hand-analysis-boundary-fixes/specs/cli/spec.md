# CLI Delta

## ADDED Requirements

### Requirement: 和牌 JSON 回显输入与局限

成功 `winning-hand` JSON MUST 在 `data` 中 additive 增加：

- `inputs`：`bonus_tiles`、`seat_wind`、`round_wind`、`extra_patterns`、
  `mcr_context`、`lack_suit`；
- `limitations`：数组，每项含 `input`（`seat_wind` / `round_wind`）与 `effect`。

失败 JSON MUST 在 `error` 中 additive 增加同名 `limitations`；`error.kind` 与退出码 MUST 不变。
旧字段 MUST 保持原名与语义。未提供风时 `inputs.seat_wind` / `inputs.round_wind` MUST 为 `null`。
文本输出 MUST 在末尾追加「局限」段；失败文本 MUST 在错误信息后追加同样说明。

#### Scenario: 缺风无役 JSON

- **WHEN** 执行 `mahjong winning-hand 111z234m567p789s22m --winning-tile 2m --json`
- **THEN** `ok` MUST 为 `false`、`error.kind` MUST 为 `usage`、退出码 MUST 为 `2`，
  `error.limitations` MUST 含 `seat_wind`、`round_wind`

#### Scenario: 缺风国标 JSON

- **WHEN** 执行 `mahjong winning-hand 111z222z345m678p99s --winning-tile 9s --variant mcr --json`
- **THEN** `data.counted_fan` MUST 为 `7`、`data.minimum_fan_met` MUST 为 `false`，
  `data.limitations` MUST 含 `seat_wind`、`round_wind`

#### Scenario: 旧字段不变

- **WHEN** 解析任一成功 `winning-hand` JSON
- **THEN** `data.fan`、`data.points`、`data.patterns` MUST 保持原有字段名

### Requirement: 和牌文本说明局限

`winning-hand` 文本输出在 `limitations` 非空时 MUST 增加可读的「局限」段，列出缺失项与影响方向。
缺风无役时 MUST 同时输出无役结论与缺失项说明，MUST NOT 只输出否定结论。

#### Scenario: 缺风无役文本

- **WHEN** 执行 `mahjong winning-hand 111z234m567p789s22m --winning-tile 2m --lang zh`
- **THEN** stderr MUST 含无役结论与「未提供自风」「未提供场风」的说明

#### Scenario: 缺风国标文本

- **WHEN** 执行 `mahjong winning-hand 111z222z345m678p99s --winning-tile 9s --variant mcr --lang zh`
- **THEN** stdout MUST 含 7 番、未达起和与圈风刻/门风刻可能少计的说明

### Requirement: 不适用输入在 CLI 明确拒绝

`--variant sichuan` 下的 `--seat-wind` / `--round-wind` MUST 以退出码 `2` 拒绝，
错误信息 MUST 指明川麻不使用风牌。`--variant mcr` / `sichuan` 下的 `--bonus-tiles`
MUST 按既有口径拒绝。MUST NOT 静默忽略这些输入。

#### Scenario: 川麻拒绝风

- **WHEN** 执行 `mahjong winning-hand … --variant sichuan --lack-suit s --seat-wind E`
- **THEN** 退出码 MUST 为 `2`，错误信息 MUST 含「川麻」与 `--seat-wind`

### Requirement: 进张 JSON 标注口径

`hand-efficiency` / `meld-efficiency` 的 JSON MUST 增加
`data.advance_count_scope = "self_view"`。旧字段 MUST 保持不变。

#### Scenario: 进张口径字段

- **WHEN** 执行 `mahjong hand-efficiency ... --json`
- **THEN** `data.advance_count_scope` MUST 为 `"self_view"`
