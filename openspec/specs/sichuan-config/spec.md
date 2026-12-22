# Sichuan Config

## Purpose

定义川麻规则配置的选项表：底分、封顶、自摸、根、11 番值、杠分与结构选项，只覆盖单局计分，不实现血战结算。
## Requirements
### Requirement: 川麻计分与杠分选项完整暴露

`SichuanConfig` MUST 暴露以下选项，默认值 MUST 与现有 `SichuanRules` / `SichuanFans` 相等：

| key | 类型 | 默认 |
| --- | --- | --- |
| `sichuan.base` | Int 1..=u32::MAX | 1 |
| `sichuan.cap` | Int 0..=u8::MAX | 0 |
| `sichuan.self_draw_fan` | Int 0..=u8::MAX | 1 |
| `sichuan.gen_fan` | Int 0..=u8::MAX | 1 |
| `sichuan.fans.ping_hu` | Int 0..=u8::MAX | 1 |
| `sichuan.fans.dui_dui_hu` | Int | 1 |
| `sichuan.fans.qing_yi_se` | Int | 4 |
| `sichuan.fans.qi_dui` | Int | 4 |
| `sichuan.fans.long_qi_dui` | Int | 8 |
| `sichuan.fans.qing_dui` | Int | 8 |
| `sichuan.fans.jiang_dui` | Int | 8 |
| `sichuan.fans.yao_jiu` | Int | 8 |
| `sichuan.fans.dai_yao_jiu` | Int | 4 |
| `sichuan.fans.jin_gou_diao` | Int | 4 |
| `sichuan.fans.shi_ba_luo_han` | Int | 16 |
| `sichuan.kong.direct` | Int 0..=u32::MAX | 3 |
| `sichuan.kong.added` | Int | 2 |
| `sichuan.kong.concealed` | Int | 2 |
| `sichuan.kong.enabled` | Bool | `true` |

`sichuan.cap = 0` MUST 表示不封顶。
设置番值为 0 MUST 表示关闭该番型，MUST NOT 导致其它番型被自动启用。
`kong.enabled = false` 时 MUST 返回零杠分，MUST NOT 改变牌局手牌。

#### Scenario: 修改番值

- **WHEN** 设置 `sichuan.fans.qing_yi_se = 6` 并分析清一色手牌
- **THEN** 清一色 MUST 贡献 6 番，其它番型 MUST 按各自配置计算

#### Scenario: 封顶

- **WHEN** 设置 `sichuan.cap = 4`，原始总番为 6
- **THEN** 有效总番 MUST 为 4，支付 MUST 按 4 番计算

#### Scenario: 关闭杠分

- **WHEN** 设置 `sichuan.kong.enabled = false`
- **THEN** 直杠、补杠、暗杠的支付 MUST 都为 0

### Requirement: 川麻结构差异可配置

川麻结构默认 MUST 为：108 张、不可吃、七对允许四张同牌、0 番起和。
`structural.allows_chi`、`structural.requires_lack_suit`、`structural.min_fan`、
`structural.seven_pairs_allows_quad` MUST 可覆盖。
修改结构选项 MUST NOT 改变川麻牌集，也 MUST NOT 引入字牌或花牌。

`structural.requires_lack_suit` MUST 只作为牌局层元数据保留在 `Variant::requires_lack_suit`，
表示开局是否必须声明定缺。分析侧 MUST NOT 读取该字段；川麻分析入口在未给定缺时
MUST 枚举 `m`、`p`、`s` 三种定缺（见 `sichuan-scoring`）。
该字段 MUST 来自最终生效的 `RuleConfig`，MUST NOT 只读取基础 `Variant::sichuan()`。
MUST NOT 新增 `structural.infer_lack_suit` / `structural.enumerate_lack_suit` 之类的开关。

`structural.min_fan` MUST 只写入 `Variant::min_fan`：川麻计分结果按 `sichuan-scoring`
约定 `minimum_fan = None`、`minimum_fan_met = true`，该字段 MUST NOT 改变番型或总番。

#### Scenario: 允许吃

- **WHEN** 覆盖 `structural.allows_chi = true`
- **THEN** 川麻分析入口 MUST 允许吃牌形成的副露，但牌集仍 MUST 为 108 张

#### Scenario: 不强制定缺

- **WHEN** 覆盖 `structural.requires_lack_suit = false`，分析同一手牌且不给定缺
- **THEN** 分析 MUST 成功枚举三门，结果 MUST 与 `true` 时逐字段一致，牌集仍 MUST 为 108 张；
  MUST NOT 因缺省返回 `LackSuitRequired`

#### Scenario: CLI 不强制定缺

- **WHEN** 使用 `requires_lack_suit = false` 的川麻配置执行 `winning-hand` 且未提供 `--lack-suit`
- **THEN** 退出码 MUST 为 `0`（除非三门齐全无解），输出 MUST 回显枚举花色与来源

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
