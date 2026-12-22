# 规则描述

## Purpose

定义“一种麻将规则”的可组合描述，包括牌集、和牌约束、番种表与计分引擎，并规定未实现规则的失败方式，
使新规则可以作为数据接入，而不必修改向听、分解和计分的通用算法。
## Requirements
### Requirement: 规则描述由牌集、约束与计分三部分组成

一种规则 MUST 由三部分独立声明：在局牌种与张数的牌集描述、手牌与副露的约束描述、以及计分引擎与番种表。
通用算法 MUST 只通过这三部分获取规则信息，不得读取日麻专用常量。
约束描述 MUST 同时声明启用的和牌形态集合、是否支持组合龙特殊顺子、以及起和番数。

#### Scenario: 川麻规则

- **WHEN** 注册川麻规则
- **THEN** 牌集 MUST 声明 108 张、无字牌无花牌，约束 MUST 声明不可吃、必须定缺、和牌形态只含标准形与七对，
  且 MUST NOT 支持组合龙，计分引擎 MUST 使用翻倍制

#### Scenario: 国标规则

- **WHEN** 注册国标规则
- **THEN** 牌集 MUST 声明 144 张、含 8 张花牌，约束 MUST 声明 8 番起和、和牌形态含标准形、七对、十三幺与无将，
  且 MUST 支持组合龙，计分引擎 MUST 使用番种定值制

### Requirement: 牌集描述在局牌种与张数

牌集 MUST 声明合法牌种集合、每种牌的张数、是否包含花牌，以及各花色的长度。
不在局的牌种 MUST NOT 出现在进张、校验、面子构造或和牌分解中。
牌集的合法牌种集合与张数 MUST 是分类派生（幺九牌、三元牌、风牌）的唯一来源。

#### Scenario: 缺字牌集

- **WHEN** 使用川麻牌集分析一手不含字牌的手牌
- **THEN** 进张集合 MUST NOT 包含任何字牌，且校验 MUST NOT 因“字牌超过 4 张”误报

#### Scenario: 花牌牌集

- **WHEN** 使用国标牌集
- **THEN** 牌集 MUST 声明 8 种花牌，且每种花牌张数 MUST 为 1

### Requirement: 未实现的规则模式明确失败

请求尚未注册规则或尚未实现计分引擎的模式时，系统 MUST 返回可识别的错误，说明缺失的规则或引擎。
系统 MUST NOT 回退到日麻语义、返回空结果或静默返回零分。

#### Scenario: 请求未实现的模式

- **WHEN** 请求尚未实现的规则模式
- **THEN** MUST 返回参数错误，错误信息 MUST 指出该模式未实现

### Requirement: 计分引擎以统一契约接收手牌视图

计分引擎 MUST 接收一个与具体和牌形实现解耦的手牌视图，包含：面子（含副露、杠标记与组合龙顺子标记）、
雀头（无将形态为空）、和牌张、门清状态、自摸状态、自风、场风、花牌数量、牌种计数与花色计数。
引擎 MUST 返回候选计分结果列表，每个结果包含番种或役种集合、主计值（番或点）、计入起和的计值、
起和线与起和判定，以及展示所需数据。

#### Scenario: 日麻引擎

- **WHEN** 日麻引擎接收一个标准形和牌视图
- **THEN** 结果 MUST 包含役种集合、番数、符数和庄闲点数，且计入起和的番 MUST 等于总番

#### Scenario: 国标引擎

- **WHEN** 国标引擎接收同一手牌的视图
- **THEN** 结果 MUST 包含番种集合、总番、计入起和的番、起和线与起和判定，且 MUST NOT 产出符数

### Requirement: 七对四张同牌口径由规则声明

`Variant` MUST 声明 `seven_pairs_allows_quad`，用于决定七对中四张同种牌是否可按两个对子计算。
`Variant::riichi()` MUST 为 `false`；`Variant::sichuan()` 与 `Variant::mcr()` MUST 为 `true`。
和牌分解与七对向听 MUST 读取同一字段，MUST NOT 按规则名称分支。
该字段只影响七对形态，MUST NOT 改变标准形、国士、牌集或副露约束。

#### Scenario: 日麻规则声明

- **WHEN** 读取 `Variant::riichi().seven_pairs_allows_quad`
- **THEN** MUST 为 `false`

#### Scenario: 川麻与国标规则声明

- **WHEN** 读取 `Variant::sichuan().seven_pairs_allows_quad` 与 `Variant::mcr().seven_pairs_allows_quad`
- **THEN** 两者 MUST 为 `true`

#### Scenario: 同一字段驱动分解与向听

- **WHEN** 某规则的 `seven_pairs_allows_quad = false`
- **THEN** 该规则的七对和牌分解与七对向听 MUST 都不把四张同牌计为两个对子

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

### Requirement: 无将和型与组合龙由规则能力声明

规则 MUST 以和牌形态声明无将和型，并以独立能力标记声明标准形中的组合龙三副特殊顺子。
未声明无将和型的规则 MUST NOT 产出无将和牌形；未声明组合龙能力的规则 MUST NOT 产出组合龙顺子分解。
组合龙能力 MUST NOT 允许把 `147` / `258` / `369` 作为可声明副露；它只影响和牌分解与计分。

#### Scenario: 国标声明两种能力

- **WHEN** 查询国标规则
- **THEN** 其和牌形态 MUST 含无将，组合龙能力 MUST 为真

#### Scenario: 日麻拒绝无将

- **WHEN** 用日麻规则分析一个只可能按无将成立的 14 张牌
- **THEN** MUST NOT 产出无将和牌形，且 MUST NOT 把组合龙顺子加入标准形分解

#### Scenario: 组合龙不是副露

- **WHEN** 尝试把 `147m` 解析为副露
- **THEN** MUST 返回副露错误，不得构造组合龙顺子副露

### Requirement: 起和番按不含花牌的番数判定

`Variant::min_fan` MUST 与计分结果中的“计入起和番”比较，该值 MUST 排除花牌加分。
总番 MUST 为计入起和番与花牌加分之和；花牌 MUST NOT 单独帮助手牌达到起和线。
起和线为 `0` 时 MUST 视为无起和限制。

#### Scenario: 花牌不计起和

- **WHEN** 国标手牌有 2 张花牌和 2 番非花牌番种
- **THEN** 总番 MUST 为 `4`，计入起和的番 MUST 为 `2`，起和判定 MUST 为未达到 8 番

#### Scenario: 无番和加花牌

- **WHEN** 国标手牌除花牌外没有任何番种，且附带 1 张花牌
- **THEN** MUST 计入无番和 `8` 番与花牌 `1` 番，总番 `9`、计入起和 `8`，起和判定 MUST 为已达到
