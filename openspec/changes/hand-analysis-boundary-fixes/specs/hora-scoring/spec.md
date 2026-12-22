# Hora Scoring Delta

## ADDED Requirements

### Requirement: 和牌结果回显输入与局限

`WinningHand` MUST additive 增加 `inputs` 与 `limitations`：

- `inputs` MUST 回显 `bonus_tiles`、`seat_wind`、`round_wind`、`extra_patterns`、
  `mcr_context`、`lack_suit`。
- `limitations` MUST 列出缺失输入及其影响；每项含 `input`（`seat_wind` / `round_wind`）
  与可读 `effect`。
- 旧字段 `fan`、`points`、`patterns` 等 MUST 保持原名与语义。

#### Scenario: 输入回显

- **WHEN** 以 `seat_wind = Some(East)`、`bonus_tiles = 2` 分析日麻和牌
- **THEN** `WinningHand.inputs.seat_wind` MUST 为 East，`inputs.bonus_tiles` MUST 为 2

#### Scenario: 缺风列局限

- **WHEN** 手牌含风牌且未提供场风
- **THEN** `limitations` MUST 含 `input = round_wind` 的条目，且 `effect` MUST 说明场风未计

#### Scenario: 无风手牌无局限

- **WHEN** 手牌不含任何风牌
- **THEN** `limitations` MUST 为空

### Requirement: 缺失风按不匹配计算并说明

日麻和牌分析在自风/场风未给出时 MUST 按「不匹配」计算风牌役与连风雀头符，
番数、符数与点数 MUST 与旧实现一致。MUST NOT 推断缺失的风，MUST NOT 因缺风阻断分析，
MUST NOT 新增风枚举入口。

缺失项 MUST 与结果同时给出：结果对象带 `limitations`，CLI 输出带同样说明。
风牌扫描 MUST 只看和牌形里实际出现的风牌。

#### Scenario: 缺风数值不变

- **WHEN** 分析 `111z234m567p789s22m`，和牌张 `2m`，未给出自风/场风
- **THEN** 役种与番数 MUST 与「按不匹配计算」一致（0 番），且 `limitations` MUST 列出 `seat_wind`、`round_wind`

#### Scenario: 风齐全时计风牌役

- **WHEN** 同一手牌给出自风 East、场风 East
- **THEN** `自风` 与 `场风` MUST 各计 1 番，`limitations` MUST 为空

### Requirement: 宝牌数上限

`WinningHandArgs::validate_with` MUST 在 `bonus_tiles > MAX_BONUS_TILES` 时返回
`TooManyBonusTiles { count, max }`；`MAX_BONUS_TILES` MUST 为 `64`。
该上限只用于拒绝明显错误的输入，MUST NOT 解释为规则上限。
`bonus_tiles` MUST 是调用方加总后的总数；赤五 MUST NOT 自动换算。

#### Scenario: 上限边界

- **WHEN** `bonus_tiles` 为 `0` 或 `64`
- **THEN** 参数校验 MUST 通过

#### Scenario: 超过上限

- **WHEN** `bonus_tiles` 为 `65`
- **THEN** MUST 返回 `TooManyBonusTiles { count: 65, max: 64 }`

## MODIFIED Requirements

### Requirement: 无役和牌默认拒绝

`WinningHandOptions::allow_no_yaku` MUST 默认为 `false`。
高层 `winning_hand` 在最优计分结果没有任何 `fan > 0` 的役种命中且未启用该选项时 MUST 返回 `NoYaku` 错误。
宝牌或青天井只能增加总番，MUST NOT 让没有役种命中的手牌通过默认门禁。
启用 `allow_no_yaku = true` 时 MUST 返回结果；没有宝牌或青天井加成时番数与点数 MUST 为 0。
低层 `RiichiEngine::score` 与分析接口 MUST 继续返回 0 番结果，供手牌分析使用。

手牌含风牌且自风/场风未给出时，`NoYaku` MUST 与缺失项说明同时出现：
调用方 MUST 能取得 `seat_wind` / `round_wind` 的缺失项与影响，CLI 失败输出 MUST 带同样说明。
错误类型、`error.kind` 与退出码 MUST 不变；MUST NOT 为了缺风取消 `NoYaku`。

#### Scenario: 默认拒绝无役和牌

- **WHEN** 使用默认选项分析一手只由顺子和字牌雀头组成、没有任何役种的手牌
- **THEN** `winning_hand` MUST 返回 `NoYaku` 错误，MUST NOT 返回 0 番成功结果

#### Scenario: 缺风时结论与说明同时出现

- **WHEN** 分析 `111z234m567p789s22m`，和牌张 `2m`，未给出自风/场风
- **THEN** 便捷入口 MUST 返回 `NoYaku`，且缺失项说明 MUST 列出 `seat_wind`、`round_wind`；
  CLI 文本与 JSON MUST 同时给出该说明

#### Scenario: 宝牌与青天井不改变无役

- **WHEN** 对无役手牌设置 `bonus_tiles = 3` 并启用 `unlimited_points`，未启用 `allow_no_yaku`
- **THEN** `winning_hand` MUST 返回 `NoYaku` 错误，MUST NOT 因总番大于 0 而返回成功结果

#### Scenario: 显式允许无役分析

- **WHEN** 使用 `allow_no_yaku = true` 分析同一手牌
- **THEN** 高层入口 MUST 返回 0 番、0 点结果

#### Scenario: 低层分析保留零番

- **WHEN** 直接使用 `RiichiEngine` 分析同一手牌
- **THEN** 计分结果 MUST 包含 0 番，且 MUST NOT 返回 `NoYaku` 错误
