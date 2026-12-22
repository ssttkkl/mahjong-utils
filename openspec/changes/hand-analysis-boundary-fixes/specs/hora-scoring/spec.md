# Hora Scoring Delta

## ADDED Requirements

### Requirement: 和牌结果回显输入与条件

`WinningHand` MUST 增加 additive 的 `inputs` 与 `assumptions`：

- `inputs` MUST 回显 `bonus_tiles`、`seat_wind`、`round_wind`、`extra_patterns`、
  `mcr_context`、`lack_suit`。
- `assumptions.conditional` MUST 表示结论是否依赖未给出的输入。
- `assumptions.unresolved_inputs` MUST 列出 `seat_wind` / `round_wind`。
- `assumptions.notes` MAY 提供人类可读说明。

旧字段 `fan`、`points`、`patterns` 等 MUST 保持原名与语义。

#### Scenario: 输入回显

- **WHEN** 以 `seat_wind = Some(East)`、`bonus_tiles = 2` 分析日麻和牌
- **THEN** `WinningHand.inputs.seat_wind` MUST 为 East，`inputs.bonus_tiles` MUST 为 2

#### Scenario: 条件标记

- **WHEN** 手牌含风牌且未提供场风
- **THEN** `assumptions.conditional` MUST 为 `true`，
  `unresolved_inputs` MUST 含 `round_wind`

## MODIFIED Requirements

### Requirement: 无役和牌默认拒绝

`WinningHandOptions::allow_no_yaku` MUST 默认为 `false`。
没有任何 `fan > 0` 的役种时，便捷入口 MUST 返回 `NoYaku`。
但手牌含风牌且自风/场风未给出时，MUST NOT 返回 `NoYaku`；
MUST 返回当前候选结果并标记 `assumptions.conditional = true` 与对应 `unresolved_inputs`。

#### Scenario: 缺风不硬否定

- **WHEN** 分析 `111z234m567p789s22m`，和牌张 `2m`，未给出自风/场风
- **THEN** MUST 返回结果，MUST NOT 返回 `NoYaku`，且 MUST 标记风未定

#### Scenario: 风齐全仍拒绝无役

- **WHEN** 同一手牌给出自风/场风且仍无任何役种
- **THEN** MUST 返回 `NoYaku`
