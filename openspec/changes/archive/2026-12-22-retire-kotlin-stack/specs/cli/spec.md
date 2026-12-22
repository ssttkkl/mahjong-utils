## MODIFIED Requirements

### Requirement: 日麻文本输出字段完整

同一日麻牌例下，文本输出 MUST 覆盖以下字段：向听数、听牌/和牌状态、进张种类与张数、
逐张进张后的最佳弃牌、好型进张、改良张、副露机会的 Pass/吃/碰/明杠、役种、番、符、庄闲支付。
允许空白、换行与排序差异，MUST NOT 缺少字段或给出不同数值；牌张记法 MUST 保持一致。

#### Scenario: 向听输出

- **WHEN** 执行 `mahjong hand-efficiency 34568m235p68s --lang zh`
- **THEN** stdout MUST 含 `2向听`、进张张数与进张牌，且牌张使用 `m/p/s/z` 记法

#### Scenario: 和牌输出

- **WHEN** 执行 `mahjong winning-hand 123m456p789s1122z --winning-tile 2z --self-draw --lang zh`
- **THEN** stdout MUST 含役种列表、番数、符数与亲家/子家自摸点数
