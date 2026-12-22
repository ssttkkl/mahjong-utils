# Sichuan Config Delta

## MODIFIED Requirements

### Requirement: 川麻结构差异可配置

川麻结构默认 MUST 为：108 张、不可吃、必须定缺、七对允许四张同牌、0 番起和。
`structural.allows_chi`、`structural.requires_lack_suit`、`structural.min_fan`、
`structural.seven_pairs_allows_quad` MUST 可覆盖。
修改结构选项 MUST NOT 改变川麻牌集，也 MUST NOT 引入字牌或花牌。

`structural.requires_lack_suit = false` 时，库与 CLI MUST 允许不提供定缺花色；
`true` 时 MUST 要求定缺，并在和牌分析前校验。
该字段 MUST 来自最终生效的 `RuleConfig`，MUST NOT 只读取基础 `Variant::sichuan()`。

`structural.min_fan` MUST 只写入 `Variant::min_fan`：川麻计分结果按 `sichuan-scoring`
约定 `minimum_fan = None`、`minimum_fan_met = true`，该字段 MUST NOT 改变番型或总番。

#### Scenario: 允许吃

- **WHEN** 覆盖 `structural.allows_chi = true`
- **THEN** 川麻分析入口 MUST 允许吃牌形成的副露，但牌集仍 MUST 为 108 张

#### Scenario: 不强制定缺

- **WHEN** 覆盖 `structural.requires_lack_suit = false`
- **THEN** 分析和牌时 MUST 不因缺少定缺声明拒绝，牌集仍 MUST 为 108 张

#### Scenario: CLI 不强制定缺

- **WHEN** 使用 `requires_lack_suit = false` 的川麻配置执行 `winning-hand` 且未提供 `--lack-suit`
- **THEN** 退出码 MUST 为 `0`，MUST NOT 返回缺少定缺错误

### Requirement: 川麻默认单局结果不回归

默认 `SichuanConfig` MUST 复现现有 11 个番型、根、自摸、封顶和 `payment` / `kong_payment`
的数值。配置覆盖只影响被覆盖的字段。
高层川麻和牌入口 MUST 使用同一份 `SichuanConfig` 计算番型、总番和封顶结果，
并返回 `minipoints = None`、`points = None`；MUST NOT 返回支付矩阵或牌局结算。

#### Scenario: 默认对拍

- **WHEN** 比较默认 `SichuanConfig` 与现有 `SichuanRules` / `SichuanFans`
- **THEN** 每个字段 MUST 相等，既有川麻番型测试 MUST 保持通过

#### Scenario: 高层入口使用配置

- **WHEN** 使用覆盖 `sichuan.fans.qing_yi_se = 6` 的配置调用 `winning_hand_with_config`
- **THEN** 结果中的清一色番值 MUST 为 6，总番 MUST 使用该值

#### Scenario: 自摸加番

- **WHEN** 设置 `sichuan.self_draw_fan = 2` 并自摸平胡
- **THEN** 总番 MUST 为平胡番值加 2
