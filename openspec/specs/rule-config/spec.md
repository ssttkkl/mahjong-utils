# Rule Config

## Purpose

定义统一规则配置的契约：RuleConfig 组合 Variant 与变种计分配置，选项 schema、覆盖、preset、错误与确定性，使同一变种内的细微规则差异可以用数据表达。

## Requirements

### Requirement: RuleConfig 组合 Variant 与变种计分配置

`RuleConfig` MUST 由一个 `Variant` 和一个与之匹配的 `EngineConfig` 组成。
`Variant` MUST 继续负责牌集、手牌张数、和牌形态、副露与定缺约束；
`EngineConfig` MUST 负责变种内的番值、支付、杠分和计分开关。
`RuleConfig::validate` MUST 拒绝 `variant` 与计分配置族不匹配、缺少必填项或非法组合。

#### Scenario: 日麻默认配置

- **WHEN** 读取 `RuleConfig::by_preset("riichi-standard")`
- **THEN** `variant.name` MUST 为 `riichi`，`engine` MUST 为 `RiichiConfig`，且 `effective()` MUST 与现有日麻默认值逐项相等

#### Scenario: 变种不匹配

- **WHEN** 构造 `RuleConfig`，`variant` 为 `sichuan` 而 `engine` 为 `RiichiConfig`
- **THEN** `validate` MUST 返回 `IncompatibleVariant`，MUST NOT 静默选择任一引擎

#### Scenario: 未知 preset

- **WHEN** 调用 `RuleConfig::by_preset("unknown-local-rule")`
- **THEN** MUST 返回 `UnknownPreset`，错误信息 MUST 包含该名称

### Requirement: 可配置项有稳定 schema

每个可配置项 MUST 提供稳定点分 key、值类型、默认值、取值范围或枚举列表、说明，以及当前是否可用。
key 命名 MUST 使用 `structural.*`、`riichi.*`、`sichuan.*`、`mcr.*` 前缀。
同一变种内 key MUST 唯一；不同变种共享 `structural.*` 时 MUST 使用同一语义。
`RuleConfig::specs()` MUST 只返回当前变种适用的选项，顺序 MUST 稳定。

#### Scenario: 查询日麻选项

- **WHEN** 对 `riichi-standard` 调用 `specs()`
- **THEN** 结果 MUST 含 `riichi.round_up_mangan`，且其类型 MUST 为 `Bool`、默认值 MUST 为 `false`

#### Scenario: 查询川麻选项

- **WHEN** 对 `sichuan-chengdu` 调用 `specs()`
- **THEN** 结果 MUST 含 `sichuan.cap` 与 `sichuan.kong.direct`，且 MUST NOT 含 `riichi.*`

### Requirement: 覆盖只修改声明字段

`RuleConfigPatch` MUST 包含可选 preset 和按 key 的覆盖集合。
应用 patch 时 MUST 先加载 preset，再逐项覆盖；未给出的 key MUST 保持 preset 值。
未知 key、类型不匹配、越界、枚举非法 MUST 返回带 key 的 `ConfigError`。
覆盖 MUST NOT 改变牌集、和牌形态集合或番型集合。

#### Scenario: 覆盖封顶

- **WHEN** 在 `sichuan-chengdu` 上应用 `{"sichuan.cap": 4}`
- **THEN** `effective()["sichuan.cap"]` MUST 为 4，其它 key MUST 与 preset 相同

#### Scenario: 未知 key

- **WHEN** 应用 `{"sichuan.unknown": true}`
- **THEN** MUST 返回 `UnknownKey`，错误 MUST 包含 `sichuan.unknown`，配置 MUST NOT 被部分应用

#### Scenario: 越界番值

- **WHEN** 对 `sichuan.fans.qing_yi_se` 应用超出 `u8` 范围的值
- **THEN** MUST 返回 `OutOfRange`，有效配置 MUST 保持不变

### Requirement: 结构选项由 Variant 校验

`structural.*` 覆盖 MUST 只允许 `min_fan`、`allows_chi`、`requires_lack_suit`、
`seven_pairs_allows_quad` 四项。
覆盖后 MUST 重新校验 `Variant` 的内部一致性；MUST NOT 修改牌集、手牌张数、和牌形态或副露上限。

#### Scenario: 关闭定缺

- **WHEN** 对川麻配置应用 `structural.requires_lack_suit = false`
- **THEN** `validate` MUST 通过，分析入口不再强制要求定缺，但牌集仍为 108 张

#### Scenario: 试图修改牌集

- **WHEN** 应用 `structural.catalog` 或 `structural.forms`
- **THEN** MUST 返回 `UnknownKey`，MUST NOT 改变 `Variant`

### Requirement: Preset 与未实现选项

内置 preset MUST 至少包含 `riichi-standard`、`sichuan-chengdu` 和 `mcr-official`。
preset 名 MUST 大小写不敏感；`RuleConfig::id` MUST 为规范 preset 名或 `custom`。
`RuleOptionSpec` MUST 标明选项当前是否可用。
覆盖不可用选项 MUST 返回 `UnsupportedOption`，MUST NOT 接受后静默忽略。
未实现选项 MUST NOT 影响分析结果。

#### Scenario: 加载未完全接线的国标 preset

- **WHEN** 调用 `RuleConfig::by_preset("mcr-official")`
- **THEN** MUST 成功返回配置，`structural.min_fan` MUST 为 8；`mcr.flower_value` 等未接线选项 MUST 标记不可用

#### Scenario: 覆盖未实现选项

- **WHEN** 对 MCR 配置应用 `mcr.flower_value = 2`
- **THEN** MUST 返回 `UnsupportedOption`，有效配置 MUST 保持不变

### Requirement: 有效配置确定且可比较

`effective()` MUST 按 key 排序返回当前有效值。
相同 preset、相同 patch 和相同版本 MUST 产生相同的 key 集合与值。
`effective()` 的值 MUST 能完整重建当前计分配置，不得隐藏未声明的隐式默认值。

#### Scenario: 确定性

- **WHEN** 对同一配置连续调用两次 `effective()`
- **THEN** 两次结果的 key 顺序和值 MUST 完全相同

#### Scenario: 导出重建

- **WHEN** 用 `effective()` 构造同变种的 patch 并重新应用
- **THEN** 新配置的 `effective()` MUST 与原配置逐项相等
