# Sichuan Config Delta

## MODIFIED Requirements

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
