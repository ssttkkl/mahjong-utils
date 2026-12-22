# Hora Scoring Delta

## MODIFIED Requirements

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
