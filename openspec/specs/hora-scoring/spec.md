# 和牌与计值

## Purpose

定义和牌输入校验、和牌形分解、役种判定、番符计算和最终点数，覆盖门清与副露差异、役满优先规则、
规则选项语义和单一最优解的选择方式，作为和牌分析的完整行为契约。
## Requirements
### Requirement: 和牌输入校验

和牌分析 MUST 接受 13 或 14 张的规范化手牌（`门清张数 + 副露组数 × 3`），并拒绝空手牌、副露多于 4 组、
任一种牌超过 4 张、以及 `14` 张时和牌张不在手牌中。Rust 入口只接受 `tiles` 形态；
手牌加和牌张仍不构成和牌形时 MUST 返回错误。

#### Scenario: 和牌张不在手牌

- **WHEN** 传入 14 张手牌，但 `agari` 不在其中
- **THEN** MUST 返回 `agariNotInTiles` 错误

#### Scenario: 手牌不构成和牌形

- **WHEN** 传入 13 张手牌与和牌张，二者相加仍无法组成 4 面子 1 将或七对、国士
- **THEN** MUST 返回和牌形错误，且 MUST NOT 返回空结果

### Requirement: 和牌形分解覆盖标准形、七对与国士

标准形 MUST 分解为 4 组面子和 1 个雀头，面子包含门清面子与副露。
七对 MUST 无副露；规则声明 `seven_pairs_allows_quad = false` 时，七对 MUST 为 7 个不同牌种的对子；
规则声明 `seven_pairs_allows_quad = true` 时，四张同种牌 MAY 计为两个对子。
国士 MUST 为 13 种幺九牌齐全加 1 张重复。

#### Scenario: 标准形分解

- **WHEN** 分析门清 `"123m234m66m111z"` 加副露 `789p`，和牌张 `1z`
- **THEN** MUST 得到 1 组标准形和牌手牌，面子为 `123m`、`234m`、`111z`、`789p`，雀头为 `6m`

#### Scenario: 七对分解

- **WHEN** 分析 7 个对子组成的 14 张手牌
- **THEN** MUST 得到七对和牌手牌，且不得同时产出标准形结果

#### Scenario: 日麻七对拒绝四张同牌

- **WHEN** 使用 `Variant::riichi()` 分析 `"1111m22334455p66s"`，和牌张 `6s`
- **THEN** MUST NOT 产出七对和牌形；高层 `winning_hand` MUST 返回和牌形错误

#### Scenario: 川麻龙七对接受四张同牌

- **WHEN** 使用 `Variant::sichuan()` 分析 `"1111m22334455p66s"`，和牌张 `6s`
- **THEN** MUST 产出七对和牌形，且四张 `1m` MUST 计为两个对子

### Requirement: 役种判定遵循役满优先与门清限制

役种判定 MUST 先判定役满役种；非青天井规则下，存在役满时 MUST NOT 再判定普通役种。
门清限定的役种 MUST 仅在门清成立；非门清时 MUST NOT 计入。

#### Scenario: 门清限定役种

- **WHEN** 手牌含吃副露且满足自摸条件
- **THEN** `Tsumo` MUST NOT 计入役种集合

### Requirement: 番数按门清与副露差异累加

门清时番数 MUST 为各役种番数之和；副露时每项 MUST 使用 `番数 − 副露减少番数`。
存在役满且未启用复合役满时，番数 MUST 取单个役满的最大值而不是累加。
宝牌 MUST 仅在没有役满且已有番数时计入；青天井规则下 MUST 始终计入。

#### Scenario: 副露后役种失效

- **WHEN** 手牌有副露，且某役种的副露减少番数等于其番数
- **THEN** 该役种 MUST 视为门清限定，不出现在副露结果中

### Requirement: 符数按固定构成计算

标准形符数 MUST 从 20 符起算，加上听牌形（单骑、边张、嵌张各 2 符）、面子（明刻 2/4 符、暗刻 4/8 符、
明杠 8/16 符、暗杠 16/32 符，幺九牌取高值）、役牌雀头（2 符）、门清荣和 10 符、非平和自摸 2 符。
对碰荣和的刻子 MUST 按明刻计算。非门清手牌 MUST 至少 30 符。最终符数 MUST 向上取整到 10。
七对 MUST 固定 25 符，国士 MUST 固定 30 符。

#### Scenario: 门清荣和

- **WHEN** 门清手牌荣和，且不含副露、无役牌雀头、非平和自摸
- **THEN** 符数 MUST 至少包含 20 底符与 10 符门清荣和

#### Scenario: 七对符数

- **WHEN** 七对和牌
- **THEN** 符数 MUST 为 `25`

### Requirement: 点数按番符与规则选项计算

点数 MUST 按庄家与闲家分别给出荣和、自摸金额。
5 番以上 MUST 使用满贯、跳满、倍满、三倍满、累计役满的固定档位；4 番 40 符以上或 3 番 70 符以上 MUST 为满贯。
启用切上满贯时，4 番 30 符与 3 番 60 符 MUST 为满贯。
基础点 MUST 为 `符 × 2^(番 + 2)`，非青天井时 MUST 封顶 2000。
支付金额 MUST 向上取整到 100。
真实役满 MUST 按单倍役满基础点计值；`counted_limit = false` MUST 只限制累计役满，MUST NOT 降低真实役满。
多倍役满与复合役满开关 MUST 仍按既有规则改变役满倍数与合并方式。

#### Scenario: 跳满

- **WHEN** 计算 6 番 30 符的庄家荣和
- **THEN** 点数 MUST 为 `18000`

#### Scenario: 闲家跳满

- **WHEN** 计算 6 番 30 符的闲家荣和
- **THEN** 点数 MUST 为 `12000`

#### Scenario: 真实役满不受累计役满开关影响

- **WHEN** 以 `counted_limit = false` 分析国士无双 13 番，庄家荣和
- **THEN** 庄家荣和 MUST 为 `48000`，闲家荣和 MUST 为 `32000`

#### Scenario: 切上满贯 3 番 60 符

- **WHEN** 以 `round_up_mangan = true` 查询 3 番 60 符
- **THEN** 庄家荣和 MUST 为 `12000`，闲家荣和 MUST 为 `8000`

### Requirement: 返回单一最优和牌形

和牌分析 MUST 提供两个层次：分析接口 MUST 返回全部合法的和牌形与全部合法分解及其计分结果，按规则引擎的排序规则降序排列；
便捷入口 MUST 返回其中的最优一项，排序依据为：先比主计值（番或点），再比次级计值（符），再比稳定的牌形顺序。
当不同分解产生相同主计值时，分析接口 MUST 保留全部并列结果，不得只保留第一个。

#### Scenario: 多分解取最优

- **WHEN** 手牌同时可按 `123m` 与 `234m` 两种方式分解，且两者番数不同
- **THEN** 便捷入口 MUST 返回番数更高的分解，分析接口 MUST 同时包含两者

#### Scenario: 并列候选

- **WHEN** 两种分解得到相同番数与符数
- **THEN** 分析接口 MUST 返回两个结果，且顺序 MUST 稳定可复现

### Requirement: 规则选项影响判定与计值

`WinningHandOptions` MUST 支持：无限点数（青天井）、食断、连风雀头 2 符或 4 符、切上满贯、累计役满、多倍役满、复合役满、无役和牌。
对应字段 MUST 为 `unlimited_points`、`allow_open_all_simples`、`double_wind_pair_four_fu`、
`round_up_mangan`、`counted_limit`、`multiple_limits`、`compound_limits`、`allow_no_yaku`。
任一选项 MUST 只影响其声明的判定或计值环节，不得隐式改变其他规则。

#### Scenario: 禁止食断

- **WHEN** 启用 `allow_open_all_simples = false`，手牌有副露且仅满足断幺条件
- **THEN** 断幺 MUST 视为门清限定，副露时不计入番数

### Requirement: 番种与役种定义数据化

番种与役种 MUST 由当前规则以数据形式提供，每项至少包含：稳定标识、显示名、取值、互斥标识集合、
门清限定标记和判定函数。判定函数 MUST 只依赖统一手牌视图，MUST NOT 依赖具体和牌形实现类。
互斥标识集合 MUST 用于在选番阶段排除不可共存的番种。

#### Scenario: 日麻役满互斥

- **WHEN** 手牌同时满足大四喜与其他风牌番种
- **THEN** 规则数据 MUST 声明互斥关系，选番结果 MUST NOT 同时计入被排除的番种

#### Scenario: 国标不重复原则

- **WHEN** 国标手牌同时满足清一色与无字
- **THEN** 规则数据 MUST 声明互斥关系，最终番种集合 MUST 取总番数更高的组合

### Requirement: 计分改为可插拔引擎

和牌分析 MUST 通过计分引擎契约计算主计值与支付，不得在通用路径硬编码单一规则的点数公式。
引擎 MUST 能以同一手牌视图产出：日麻的番符与庄闲点数、国标的番种与总番、川麻的番型与翻倍结果。
引擎选择 MUST 由规则描述决定，调用方 MUST NOT 通过分支判断规则类型。

#### Scenario: 日麻引擎

- **WHEN** 使用日麻规则分析 6 番 30 符的庄家荣和
- **THEN** 引擎 MUST 返回跳满点数 `18000`

#### Scenario: 国标引擎无符数

- **WHEN** 使用国标规则分析一手 10 番手牌
- **THEN** 引擎 MUST 返回番种集合与总番，且结果 MUST NOT 包含符数档位

### Requirement: 花牌只影响计分

花牌 MUST 在计分阶段作为独立输入参与番种或加分判定，MUST NOT 影响面子、雀头、听牌形或和牌分解。
花牌相关的番种 MUST 由规则番种表声明取值，MUST NOT 在通用计分路径硬编码。

#### Scenario: 国标花牌加分

- **WHEN** 国标手牌附带 2 张花牌
- **THEN** 计分结果 MUST 计入对应花牌加分，且和牌分解 MUST 与不带花牌时完全一致

#### Scenario: 无花牌规则

- **WHEN** 使用不含花牌的规则并传入花牌输入
- **THEN** MUST 返回规则校验错误，不得静默忽略

### Requirement: 和牌分析入口与规则选项

日麻 MUST 提供单一和牌分析入口，接收门清牌、副露、和牌张、自摸标记、宝牌数、自风、场风、额外役种与规则选项，
返回和牌形、役种集合、番数、符数与庄闲点数。
规则选项 MUST 至少包含：青天井、是否允许食断、连风雀头是否记 4 符、切上满贯、累计役满、多倍役满与复合役满。
额外役种 MUST 由调用方以役种标识集合传入，番值 MUST 与役种表一致，且 MUST NOT 参与手牌判定。

#### Scenario: 默认选项的和牌

- **WHEN** 以默认选项分析一手 3 番 40 符的荣和手牌
- **THEN** MUST 返回对应役种、`3` 番、`40` 符与庄家、闲家的荣和点数

#### Scenario: 青天井

- **WHEN** 启用青天井分析 8 番 40 符的自摸手牌
- **THEN** 点数 MUST 按 `符 × 2^(番+2)` 计算且不封顶，MUST NOT 被满贯档位截断

#### Scenario: 额外役种计入番数

- **WHEN** 传入额外役种「立直」并分析一手原本 15 番的手牌
- **THEN** 总番 MUST 为 `16`，点数 MUST 按 16 番档位计算

### Requirement: 番符点数查询

计分 MUST 提供按番数与符数查询点数的公开入口，返回庄家荣和、庄家自摸每家、闲家荣和、闲家自摸庄家支付与
闲家自摸闲家支付五个档位。
非法番数或非法符档 MUST 返回可识别错误，MUST NOT 返回零分或静默取默认值。

#### Scenario: 合法番符

- **WHEN** 查询 `2` 番 `30` 符
- **THEN** 庄家荣和 MUST 为 `2900`，闲家自摸时闲家支付 MUST 为 `500`

#### Scenario: 非法符数

- **WHEN** 查询任意番数配 `34` 符
- **THEN** MUST 返回符数非法错误

### Requirement: 和牌参数校验

和牌分析 MUST 拒绝：空手牌；副露超过 4 组；`门清张数 + 副露组数 × 3` 不等于 13 或 14；14 张手牌不含和牌张；
以及任一种牌超过牌集张数。校验失败 MUST 返回对应错误，MUST NOT 返回空结果。

#### Scenario: 和牌张不在手牌

- **WHEN** 输入 14 张手牌且和牌张不在其中
- **THEN** MUST 返回和牌张不在手牌错误

### Requirement: 一杯口与二杯口按相同顺子组计数

一杯口 MUST 在门清手牌中存在 2 张相同顺子时计 1 番；二杯口 MUST 在门清手牌中存在
两组相同顺子，或 4 张相同顺子时计 3 番。相同顺子的数量 MUST 按 `floor(n / 2)` 的分组计数，
MUST NOT 按 `C(n, 2)` 计数。二杯口成立时 MUST NOT 再计一杯口。

#### Scenario: 三张相同顺子

- **WHEN** 门清手牌含 `123m` 三张，且按该分解计值时
- **THEN** 一杯口计数 MUST 为 1

#### Scenario: 四张相同顺子

- **WHEN** 门清手牌含 `123m` 四张与雀头 `99s`，和牌张 `9s`
- **THEN** 二杯口 MUST 成立，且 MUST 与纯全带幺九复合

### Requirement: 无役和牌默认拒绝

`WinningHandOptions::allow_no_yaku` MUST 默认为 `false`。
高层 `winning_hand` 在最优计分结果没有任何 `fan > 0` 的役种命中且未启用该选项时 MUST 返回 `NoYaku` 错误。
宝牌或青天井只能增加总番，MUST NOT 让没有役种命中的手牌通过默认门禁。
启用 `allow_no_yaku = true` 时 MUST 返回结果；没有宝牌或青天井加成时番数与点数 MUST 为 0。
低层 `RiichiEngine::score` 与分析接口 MUST 继续返回 0 番结果，供手牌分析使用。

#### Scenario: 默认拒绝无役和牌

- **WHEN** 使用默认选项分析一手只由顺子和字牌雀头组成、没有任何役种的手牌
- **THEN** `winning_hand` MUST 返回 `NoYaku` 错误，MUST NOT 返回 0 番成功结果

#### Scenario: 宝牌与青天井不改变无役

- **WHEN** 对无役手牌设置 `bonus_tiles = 3` 并启用 `unlimited_points`，未启用 `allow_no_yaku`
- **THEN** `winning_hand` MUST 返回 `NoYaku` 错误，MUST NOT 因总番大于 0 而返回成功结果

#### Scenario: 显式允许无役分析

- **WHEN** 使用 `allow_no_yaku = true` 分析同一手牌
- **THEN** 高层入口 MUST 返回 0 番、0 点结果

#### Scenario: 低层分析保留零番

- **WHEN** 直接使用 `RiichiEngine` 分析同一手牌
- **THEN** 计分结果 MUST 包含 0 番，且 MUST NOT 返回 `NoYaku` 错误

