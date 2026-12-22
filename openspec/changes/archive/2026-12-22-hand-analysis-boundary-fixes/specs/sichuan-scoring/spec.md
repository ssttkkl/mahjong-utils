# Sichuan Scoring Delta

## ADDED Requirements

### Requirement: 低层川麻引擎拒绝不适用输入

`SichuanEngine::score` 在以下任一条件成立时 MUST 返回可识别错误：

- `ScoreContext.bonus_tiles > 0`
- `ScoreContext.seat_wind.is_some()`
- `ScoreContext.round_wind.is_some()`

错误信息 MUST 说明川麻不接受宝牌或风。MUST NOT 静默忽略这些输入。
高层入口传入风时 MUST 走同一拒绝路径，不得静默丢弃。

#### Scenario: 拒绝宝牌

- **WHEN** 直接调用 `SichuanEngine::score` 且 `bonus_tiles = 1`
- **THEN** MUST 返回 `Unsupported`，错误信息 MUST 说明川麻不接受宝牌

#### Scenario: 拒绝风

- **WHEN** 直接调用 `SichuanEngine::score` 且 `seat_wind = Some(East)`
- **THEN** MUST 返回 `Unsupported`，错误信息 MUST 说明川麻不接受风

### Requirement: 川麻定缺仍是规则必填项

川麻定缺 MUST NOT 按「可忽略的缺失参数」处理。`structural.requires_lack_suit = true` 且未提供定缺时
MUST 返回 `LackSuitRequired`；为 `false` 时 MUST 允许缺省。

#### Scenario: 默认配置缺定缺

- **WHEN** 使用默认 `sichuan-chengdu` 配置分析和牌且未提供定缺
- **THEN** MUST 返回 `LackSuitRequired`，MUST NOT 当作可忽略项继续分析

### Requirement: 川麻单局支付结果

`WinPayment` MUST 同时给出：

- `total`：荣和全额；自摸时每家应付；
- `payer_count`：荣和 `1`，自摸 `3`；
- `total_received`：荣和等于 `total`，自摸等于 `total × payer_count`；
- `from_discarder`：荣和付款方金额；
- `from_each`：自摸每家金额。

`total_received` MUST 使用饱和乘法，MUST NOT 因溢出回绕。
旧字段 `total`、`from_discarder`、`from_each` MUST 保持原有数值语义。
`payment()` 是独立的支付辅助函数，MUST NOT 进入 `SichuanEngine::score` 的返回结果；
计分结果仍不返回支付矩阵。

#### Scenario: 荣和

- **WHEN** `payment(3, rules, false)`
- **THEN** `payer_count` MUST 为 1，`total_received` MUST 等于 `total`

#### Scenario: 自摸

- **WHEN** `payment(2, rules, true)`
- **THEN** `payer_count` MUST 为 3，`total_received` MUST 等于 `from_each × 3`

#### Scenario: 饱和乘法

- **WHEN** `total` 极大且自摸
- **THEN** `total_received` MUST 饱和到 `u64::MAX`，MUST NOT 回绕
