# Hora Scoring Delta

## MODIFIED Requirements

### Requirement: 符数按固定构成计算

标准形符数 MUST 从 20 符起算，加上听牌形（单骑、边张、嵌张各 2 符）、面子（明刻 2/4 符、暗刻 4/8 符、
明杠 8/16 符、暗杠 16/32 符，幺九牌取高值）、役牌雀头（2 符）、门清荣和 10 符、非平和自摸 2 符。
对碰荣和完成的那副刻子 MUST 按 `WinningHandOptions::ron_winning_pung_open` 决定明暗：
默认 `true` 时按明刻计符且不计入暗刻，`false` 时按暗刻计符并计入暗刻。
符数与三暗刻/四暗刻计数 MUST 读取同一个开关，MUST NOT 出现符按明刻、暗刻数按暗刻的分叉。
非门清手牌 MUST 至少 30 符。最终符数 MUST 向上取整到 10。
七对 MUST 固定 25 符，国士 MUST 固定 30 符。

#### Scenario: 门清荣和

- **WHEN** 门清手牌荣和，且不含副露、无役牌雀头、非平和自摸
- **THEN** 符数 MUST 至少包含 20 底符与 10 符门清荣和

#### Scenario: 七对符数

- **WHEN** 七对和牌
- **THEN** 符数 MUST 为 `25`

#### Scenario: 荣和完成刻子默认按明刻

- **WHEN** 使用默认 `riichi.ron_winning_pung_open = true` 分析对碰荣和
- **THEN** 和牌张完成的刻子 MUST 按明刻计符，且 MUST NOT 计入暗刻

#### Scenario: 荣和完成刻子配置为暗刻

- **WHEN** 设置 `riichi.ron_winning_pung_open = false` 分析同一手牌
- **THEN** 该刻子 MUST 按暗刻计符，符数构成的增加量 MUST 与暗刻数增加保持一致

### Requirement: 番符点数查询

计分 MUST 提供按番数与符数查询点数的公开入口，返回庄家荣和、庄家自摸每家、闲家荣和、闲家自摸庄家支付与
闲家自摸闲家支付五个档位。
非法番数或非法符档 MUST 返回可识别错误，MUST NOT 返回零分或静默取默认值。
查询入口 MUST 允许调用方显式声明该番数来自真实役满；启用后 MUST 忽略累计役满开关，
并按真实役满基础点计算。
真实役满查询的番数小于 `13` 时 MUST 返回可识别错误，MUST NOT 返回零分。

#### Scenario: 合法番符

- **WHEN** 查询 `2` 番 `30` 符
- **THEN** 庄家荣和 MUST 为 `2900`，闲家自摸时闲家支付 MUST 为 `500`

#### Scenario: 非法符数

- **WHEN** 查询任意番数配 `34` 符
- **THEN** MUST 返回符数非法错误

#### Scenario: 真实役满不被累计役满开关降档

- **WHEN** 查询 `13` 番 `30` 符，显式声明真实役满，并关闭累计役满
- **THEN** 点数 MUST 按真实役满计算，MUST NOT 按三倍满计算

#### Scenario: 真实役满番数不足

- **WHEN** 查询 `8` 番 `30` 符并显式声明真实役满
- **THEN** MUST 返回番数非法错误，MUST NOT 返回零分
