# 规则描述

## Purpose

定义“一种麻将规则”的可组合描述，包括牌集、和牌约束、番种表与计分引擎，并规定未实现规则的失败方式，
使新规则可以作为数据接入，而不必修改向听、分解和计分的通用算法。
## Requirements
### Requirement: 规则描述由牌集、约束与计分三部分组成

一种规则 MUST 由三部分独立声明：在局牌种与张数的牌集描述、手牌与副露的约束描述、以及计分引擎与番种表。
通用算法 MUST 只通过这三部分获取规则信息，不得读取日麻专用常量。

#### Scenario: 川麻规则

- **WHEN** 注册川麻规则
- **THEN** 牌集 MUST 声明 108 张、无字牌无花牌，约束 MUST 声明不可吃、必须定缺，计分引擎 MUST 使用翻倍制

#### Scenario: 国标规则

- **WHEN** 注册国标规则
- **THEN** 牌集 MUST 声明 144 张、含 8 张花牌，约束 MUST 声明 8 番起和，计分引擎 MUST 使用番种定值制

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

计分引擎 MUST 接收一个与具体和牌形实现解耦的手牌视图，包含：面子（含副露与杠标记）、雀头、和牌张、
门清状态、自摸状态、自风、场风、花牌集合、牌种计数与花色计数。
引擎 MUST 返回候选计分结果列表，每个结果包含番种或役种集合、主计值（番或点）和展示所需数据。

#### Scenario: 日麻引擎

- **WHEN** 日麻引擎接收一个标准形和牌视图
- **THEN** 结果 MUST 包含役种集合、番数、符数和庄闲点数

#### Scenario: 国标引擎

- **WHEN** 国标引擎接收同一手牌的视图
- **THEN** 结果 MUST 包含番种集合、总番数与起和判定，且 MUST NOT 产出符数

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

