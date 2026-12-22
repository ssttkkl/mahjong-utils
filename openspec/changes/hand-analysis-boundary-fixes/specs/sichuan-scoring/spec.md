# Sichuan Scoring Delta

## ADDED Requirements

### Requirement: 低层川麻引擎拒绝不适用输入

`SichuanEngine::score` 在以下任一条件成立时 MUST 返回可识别错误：

- `ScoreContext.bonus_tiles > 0`
- `ScoreContext.seat_wind.is_some()`
- `ScoreContext.round_wind.is_some()`

错误信息 MUST 说明川麻不接受宝牌或风。MUST NOT 静默忽略这些输入。

#### Scenario: 拒绝宝牌

- **WHEN** 直接调用 `SichuanEngine::score` 且 `bonus_tiles = 1`
- **THEN** MUST 返回 `Unsupported`

#### Scenario: 拒绝风

- **WHEN** 直接调用 `SichuanEngine::score` 且 `seat_wind = Some(East)`
- **THEN** MUST 返回 `Unsupported`

## MODIFIED Requirements

### Requirement: 川麻单局支付结果

`WinPayment` MUST 同时给出：

- `total`：荣和全额；自摸时每家应付；
- `payer_count`：荣和 `1`，自摸 `3`；
- `total_received`：荣和等于 `total`，自摸等于 `total × payer_count`；
- `from_discarder`：荣和付款方金额；
- `from_each`：自摸每家金额。

`total_received` MUST 使用饱和乘法，MUST NOT 因溢出回绕。
旧字段 `total`、`from_discarder`、`from_each` MUST 保持原有数值语义。

#### Scenario: 荣和

- **WHEN** `payment(3, rules, false)`
- **THEN** `payer_count` MUST 为 1，`total_received` MUST 等于 `total`

#### Scenario: 自摸

- **WHEN** `payment(2, rules, true)`
- **THEN** `payer_count` MUST 为 3，`total_received` MUST 等于 `from_each × 3`
