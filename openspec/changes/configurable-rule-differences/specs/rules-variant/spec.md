# Rules Variant

## ADDED Requirements

### Requirement: Variant 只描述结构，RuleConfig 描述可调差异

`Variant` MUST 继续只描述牌集、手牌张数、副露上限、和牌形态、花牌和定缺支持。
番值、支付、杠分、封顶和计分开关 MUST 放在 `RuleConfig` 的 `EngineConfig` 中。
`RuleConfig` MUST 引用一个 `Variant`，并 MUST 校验两者匹配。
同一 `Variant` 搭配不同 `EngineConfig` 时，牌集、手牌张数和和牌形态 MUST 完全相同。

#### Scenario: 同一结构不同配置

- **WHEN** 在同一 `Variant::sichuan()` 上分别使用两个封顶不同的 `SichuanConfig`
- **THEN** 两者 MUST 都能分析同一手牌，只有总番和支付按封顶变化，牌集 MUST 保持 108 张

#### Scenario: 配置不能新增形态

- **WHEN** 尝试通过 `RuleConfig` 为川麻增加十三幺形态
- **THEN** MUST 返回配置错误，`Variant::sichuan().forms` MUST 保持不变

### Requirement: 结构覆盖有明确白名单

`RuleConfig` MAY 覆盖 `structural.min_fan`、`structural.allows_chi`、
`structural.requires_lack_suit`、`structural.seven_pairs_allows_quad`。
其它结构字段 MUST 只读；尤其牌集、手牌张数、和牌形态和副露上限 MUST NOT 被配置修改。

#### Scenario: 覆盖可吃

- **WHEN** 对川麻配置设置 `structural.allows_chi = true`
- **THEN** `Variant.allows_chi` MUST 为 true，牌集与和牌形态 MUST 不变

#### Scenario: 修改牌集被拒绝

- **WHEN** 配置包含 `structural.catalog`
- **THEN** MUST 返回 `UnknownKey`，不得构造新牌集

### Requirement: 规则差异不改变算法分支

通用算法 MUST 只读取 `Variant` 的结构字段和 `RuleConfig` 的配置值。
MUST NOT 通过 `if variant.name == "riichi"` 之类的名称分支选择计分逻辑；
变种分支只允许出现在 preset/engine 工厂和统一的计分引擎注册处。

#### Scenario: 配置切换

- **WHEN** 使用两个不同川麻配置分析同一手牌
- **THEN** 和牌分解、番型命中顺序 MUST 使用同一算法路径，仅配置值和支付结果不同
