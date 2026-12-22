# 和牌与计值

## Purpose

定义和牌输入校验、和牌形分解、役种判定、番符计算和最终点数，覆盖门清与副露差异、役满优先规则、
规则选项语义和单一最优解的选择方式，作为和牌分析的完整行为契约。
## Requirements
### Requirement: 和牌输入校验

和牌分析 MUST 接受 13 或 14 张的规范化手牌（`门清张数 + 副露组数 × 3`），并拒绝空手牌、副露多于 4 组、
任一种牌超过 4 张、以及 `14` 张时和牌张不在手牌中。Rust 入口只接受 `tiles` 形态；
手牌加和牌张仍不构成和牌形时 MUST 返回错误。
花牌 MUST NOT 计入规范化张数；和牌张 MUST NOT 为花牌。
含花牌的输入 MUST 按规则的花牌能力校验，规则不允许花牌时 MUST 返回错误。

#### Scenario: 和牌张不在手牌

- **WHEN** 传入 14 张手牌，但 `agari` 不在其中
- **THEN** MUST 返回 `agariNotInTiles` 错误

#### Scenario: 手牌不构成和牌形

- **WHEN** 传入 13 张手牌与和牌张，二者相加仍无法组成 4 面子 1 将、七对、国士或无将
- **THEN** MUST 返回和牌形错误，且 MUST NOT 返回空结果

#### Scenario: 花牌不计张数

- **WHEN** 传入 14 张非花牌手牌并附带 2 张花牌
- **THEN** 规范化张数 MUST 为 `14`，校验 MUST 通过，花牌 MUST NOT 参与和牌张数判定

### Requirement: 和牌形分解覆盖标准形、七对与国士

标准形 MUST 分解为 4 组面子和 1 个雀头，面子包含门清面子与副露；组合龙能力启用时，
标准形还可包含 3 组 `KnittedChow` 特殊顺子，分别对应三花色的 `147` / `258` / `369` 且不得错位。
七对 MUST 为 7 个不同牌种的对子且无副露；国士 MUST 为 13 种幺九牌齐全加 1 张重复。
无将形态 MUST 为三花色 `147` / `258` / `369` 九张与七种字牌共 16 张候选中取 14 张互不重复的单张，
且 MUST 没有副露、没有雀头。
所有合法分解 MUST 全部保留，不得只返回第一个。

#### Scenario: 标准形分解

- **WHEN** 分析门清 `"123m234m66m111z"` 加副露 `789p`，和牌张 `1z`
- **THEN** MUST 得到 1 组标准形和牌手牌，面子为 `123m`、`234m`、`111z`、`789p`，雀头为 `6m`

#### Scenario: 七对分解

- **WHEN** 分析 7 个对子组成的 14 张手牌
- **THEN** MUST 得到七对和牌手牌，且不得同时产出标准形结果

#### Scenario: 组合龙标准形

- **WHEN** 分析 `"147m258p369s234m55m"`，和牌张 `5m`
- **THEN** MUST 得到含 3 组 `KnittedChow`、1 组普通顺子 `234m` 与雀头 `55m` 的标准形，
  且 MUST 保留其它合法普通分解（若存在）

#### Scenario: 无将分解

- **WHEN** 分析 14 张互不重复、由三花色 `147` / `258` / `369` 与字牌组成的无将手牌
- **THEN** MUST 得到 1 个无将和牌形，雀头 MUST 为空，听牌形 MUST 为无待牌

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
对碰荣和完成的那副刻子 MUST 按 `WinningHandOptions::ron_winning_pung_open` 决定明暗：
默认 `true` 时按明刻计符且不计入暗刻，`false` 时按暗刻计符并计入暗刻。
符数与三暗刻/四暗刻计数 MUST 读取同一个开关，MUST NOT 出现符按明刻、暗刻数按暗刻的分叉。
非门清手牌 MUST 至少 30 符。最终符数 MUST 向上取整到 10。
七对 MUST 固定 25 符，国士 MUST 固定 30 符。

#### Scenario: 门清荣和

- **WHEN** 门清手牌荣和，且不含副露、无役牌雀头、非平和自摸
- **THEN** 符数 MUST 至少包含 20 底符与 10 符门清荣和

#### Scenario: 七对符数

- **WHEN** 七对和牌
- **THEN** 符数 MUST 为 `25`

#### Scenario: 荣和完成刻子默认按明刻

- **WHEN** 使用默认 `riichi.ron_winning_pung_open = true` 分析对碰荣和
- **THEN** 和牌张完成的刻子 MUST 按明刻计符，且 MUST NOT 计入暗刻

#### Scenario: 荣和完成刻子配置为暗刻

- **WHEN** 设置 `riichi.ron_winning_pung_open = false` 分析同一手牌
- **THEN** 该刻子 MUST 按暗刻计符，符数构成的增加量 MUST 与暗刻数增加保持一致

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
便捷入口 MUST 返回其中的最优一项，排序依据为：先比主计值（番或点），再比计入起和的计值，再比次级计值（符），
再比稳定的牌形顺序。当不同分解产生相同主计值时，分析接口 MUST 保留全部并列结果，不得只保留第一个。
国标便捷入口在最优结果未达到起和线时 MUST 返回可识别的起和错误；分析接口 MUST 保留该结果并标记未达到起和。

#### Scenario: 多分解取最优

- **WHEN** 手牌同时可按 `123m` 与 `234m` 两种方式分解，且两者番数不同
- **THEN** 便捷入口 MUST 返回番数更高的分解，分析接口 MUST 同时包含两者

#### Scenario: 并列候选

- **WHEN** 两种分解得到相同番数与符数
- **THEN** 分析接口 MUST 返回两个结果，且顺序 MUST 稳定可复现

#### Scenario: 国标低于起和

- **WHEN** 国标手牌最优结果总番为 `6`、计入起和番为 `6`
- **THEN** 便捷入口 MUST 返回起和错误，分析接口 MUST 保留该结果且起和判定 MUST 为未达到

### Requirement: 规则选项影响判定与计值

`WinningHandOptions` MUST 支持：无限点数（青天井）、食断、连风雀头 2 符或 4 符、切上满贯、累计役满、多倍役满、复合役满、无役和牌。
对应字段 MUST 为 `unlimited_points`、`allow_open_all_simples`、`double_wind_pair_four_fu`、
`round_up_mangan`、`counted_limit`、`multiple_limits`、`compound_limits`、`allow_no_yaku`。
任一选项 MUST 只影响其声明的判定或计值环节，不得隐式改变其他规则。

#### Scenario: 禁止食断

- **WHEN** 启用 `allow_open_all_simples = false`，手牌有副露且仅满足断幺条件
- **THEN** 断幺 MUST 视为门清限定，副露时不计入番数

### Requirement: 番种与役种定义数据化

番种与役种 MUST 由当前规则以数据形式提供，每项至少包含：稳定标识、显示名、单位取值、可复计次数上限、
互斥标识集合、门清限定标记和判定函数。判定函数 MUST 只依赖统一手牌视图，MUST NOT 依赖具体和牌形实现类。
可复计番种 MUST 以“单位 + 次数”表达，不得把多次命中压成一次。
互斥标识集合 MUST 用于在选番阶段排除不可共存的番种；按副露来源的排除 MUST 能只排除指定的那副牌，
不得误删同一番种在其它副露上的命中。
选番 MUST 在所有合法组合中取总番最大者；总番相同时 MUST 取番值更高的组合；不得使用可能返回低番的贪心兜底。

#### Scenario: 日麻役满互斥

- **WHEN** 手牌同时满足大四喜与其他风牌番种
- **THEN** 规则数据 MUST 声明互斥关系，选番结果 MUST NOT 同时计入被排除的番种

#### Scenario: 国标不重复原则

- **WHEN** 国标手牌同时满足清一色与平和
- **THEN** 规则数据 MUST NOT 声明二者互斥，最终番种集合 MUST 同时包含两项

#### Scenario: 国标可复计

- **WHEN** 国标手牌有两副幺九刻
- **THEN** 番种结果 MUST 为幺九刻 `count = 2`、`fan = 2`，不得只计 1 番

### Requirement: 计分改为可插拔引擎

和牌分析 MUST 通过计分引擎契约计算主计值与支付，不得在通用路径硬编码单一规则的点数公式。
引擎 MUST 能以同一手牌视图产出：日麻的番符与庄闲点数、国标的番种与总番、川麻的番型与翻倍结果。
引擎选择 MUST 由规则描述决定，调用方 MUST NOT 通过分支判断规则类型。
计分结果 MUST 同时给出总番、计入起和的番、起和线与起和判定；不适用符数或点数的引擎 MUST 返回空值，
不得用 `0` 冒充。

#### Scenario: 日麻引擎

- **WHEN** 使用日麻规则分析 6 番 30 符的庄家荣和
- **THEN** 引擎 MUST 返回跳满点数 `18000`

#### Scenario: 国标引擎无符数

- **WHEN** 使用国标规则分析一手 10 番手牌
- **THEN** 引擎 MUST 返回番种集合、总番、计入起和的番与起和判定，
  且符数与点数 MUST 为空

### Requirement: 花牌只影响计分

花牌 MUST 在计分阶段作为独立输入参与番种或加分判定，MUST NOT 影响面子、雀头、听牌形或和牌分解。
花牌相关的番种 MUST 由规则番种表声明取值，MUST NOT 在通用计分路径硬编码。
国标花牌 MUST 每张计 1 番，且 MUST NOT 计入起和番。
计分上下文 MUST 以数量或独立集合携带花牌；规则不允许花牌时 MUST 返回错误。

#### Scenario: 国标花牌加分

- **WHEN** 国标手牌附带 2 张花牌
- **THEN** 计分结果 MUST 计入花牌 `2` 番，总番 MUST 包含这 2 番，
  计入起和的番 MUST NOT 包含这 2 番，且和牌分解 MUST 与不带花牌时完全一致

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

手牌含风牌且自风/场风未给出时，`NoYaku` MUST 与缺失项说明同时出现：
调用方 MUST 能取得 `seat_wind` / `round_wind` 的缺失项与影响，CLI 失败输出 MUST 带同样说明。
错误类型、`error.kind` 与退出码 MUST 不变；MUST NOT 为了缺风取消 `NoYaku`。

#### Scenario: 默认拒绝无役和牌

- **WHEN** 使用默认选项分析一手只由顺子和字牌雀头组成、没有任何役种的手牌
- **THEN** `winning_hand` MUST 返回 `NoYaku` 错误，MUST NOT 返回 0 番成功结果

#### Scenario: 缺风时结论与说明同时出现

- **WHEN** 分析 `111z234m567p789s22m`，和牌张 `2m`，未给出自风/场风
- **THEN** 便捷入口 MUST 返回 `NoYaku`，且缺失项说明 MUST 列出 `seat_wind`、`round_wind`；
  CLI 文本与 JSON MUST 同时给出该说明

#### Scenario: 宝牌与青天井不改变无役

- **WHEN** 对无役手牌设置 `bonus_tiles = 3` 并启用 `unlimited_points`，未启用 `allow_no_yaku`
- **THEN** `winning_hand` MUST 返回 `NoYaku` 错误，MUST NOT 因总番大于 0 而返回成功结果

#### Scenario: 显式允许无役分析

- **WHEN** 使用 `allow_no_yaku = true` 分析同一手牌
- **THEN** 高层入口 MUST 返回 0 番、0 点结果

#### Scenario: 低层分析保留零番

- **WHEN** 直接使用 `RiichiEngine` 分析同一手牌
- **THEN** 计分结果 MUST 包含 0 番，且 MUST NOT 返回 `NoYaku` 错误

### Requirement: 和牌视图支持无将与组合龙

和牌视图 MUST 用独立的面子种类表示组合龙顺子，MUST NOT 把它混同于普通顺子。
无将形态的雀头访问 MUST 返回空值，MUST NOT panic。
组合龙顺子的展开 MUST 得到起始牌、起始牌加 3、起始牌加 6 三张；
普通顺子查询 MUST 排除组合龙顺子；平和等“顺子面子”查询 MUST 接受组合龙顺子。

#### Scenario: 组合龙展开

- **WHEN** 视图含起始牌为 `1m` 的组合龙顺子
- **THEN** 展开 MUST 得到 `1m`、`4m`、`7m`，普通顺子查询 MUST 返回 false，
  “顺子面子”查询 MUST 返回 true

#### Scenario: 无将雀头

- **WHEN** 查询无将形态的雀头
- **THEN** MUST 返回空值，且 `all_tiles` MUST 返回该形态的 14 张单张牌

### Requirement: 和牌高层入口支持规则选择

库 MUST 提供按规则选择的和牌高层入口，并保留日麻便捷入口。
高层入口 MUST 校验参数、枚举手牌形、选择最优结果，并返回引擎标识、番种、总番、计入起和的番、
起和线与起和判定、符数、点数与花牌。
高层入口 MUST 接受规则专属上下文；国标 MUST 支持杠上开花、抢杠和、海底捞月/妙手回春、
和绝张等局面标记。国标与日麻专属参数（宝牌、额外役种、日麻规则选项）在 MCR 下非默认时
MUST 返回可识别错误，不得静默忽略。
国标高层入口 MUST 在最优结果未达到起和线时返回起和错误；分析接口 MUST 不因未达到起和而丢弃结果。

#### Scenario: 国标高层入口

- **WHEN** 以国标规则调用高层入口分析一手达到 8 番的手牌
- **THEN** 结果 MUST 含国标番种、总番、计入起和的番、起和线与已达成判定，
  符数与点数 MUST 为空

#### Scenario: 国标低于起和

- **WHEN** 以国标规则调用高层入口分析一手 6 番手牌
- **THEN** MUST 返回起和错误，错误 MUST 含实际计入起和的番与起和线

### Requirement: 和牌结果回显输入与局限

`WinningHand` MUST additive 增加 `inputs` 与 `limitations`：

- `inputs` MUST 回显 `bonus_tiles`、`seat_wind`、`round_wind`、`extra_patterns`、
  `mcr_context`、`lack_suit`。
- `limitations` MUST 列出缺失输入及其影响；每项含 `input`（`seat_wind` / `round_wind`）
  与可读 `effect`。
- 旧字段 `fan`、`points`、`patterns` 等 MUST 保持原名与语义。

#### Scenario: 输入回显

- **WHEN** 以 `seat_wind = Some(East)`、`bonus_tiles = 2` 分析日麻和牌
- **THEN** `WinningHand.inputs.seat_wind` MUST 为 East，`inputs.bonus_tiles` MUST 为 2

#### Scenario: 缺风列局限

- **WHEN** 手牌含风牌且未提供场风
- **THEN** `limitations` MUST 含 `input = round_wind` 的条目，且 `effect` MUST 说明场风未计

#### Scenario: 无风手牌无局限

- **WHEN** 手牌不含任何风牌
- **THEN** `limitations` MUST 为空

### Requirement: 缺失风按不匹配计算并说明

日麻和牌分析在自风/场风未给出时 MUST 按「不匹配」计算风牌役与连风雀头符，
番数、符数与点数 MUST 与旧实现一致。MUST NOT 推断缺失的风，MUST NOT 因缺风阻断分析，
MUST NOT 新增风枚举入口。

缺失项 MUST 与结果同时给出：结果对象带 `limitations`，CLI 输出带同样说明。
风牌扫描 MUST 只看和牌形里实际出现的风牌。

#### Scenario: 缺风数值不变

- **WHEN** 分析 `111z234m567p789s22m`，和牌张 `2m`，未给出自风/场风
- **THEN** 役种与番数 MUST 与「按不匹配计算」一致（0 番），且 `limitations` MUST 列出 `seat_wind`、`round_wind`

#### Scenario: 风齐全时计风牌役

- **WHEN** 同一手牌给出自风 East、场风 East
- **THEN** `自风` 与 `场风` MUST 各计 1 番，`limitations` MUST 为空

### Requirement: 宝牌数上限

`WinningHandArgs::validate_with` MUST 在 `bonus_tiles > MAX_BONUS_TILES` 时返回
`TooManyBonusTiles { count, max }`；`MAX_BONUS_TILES` MUST 为 `64`。
该上限只用于拒绝明显错误的输入，MUST NOT 解释为规则上限。
`bonus_tiles` MUST 是调用方加总后的总数；赤五 MUST NOT 自动换算。

#### Scenario: 上限边界

- **WHEN** `bonus_tiles` 为 `0` 或 `64`
- **THEN** 参数校验 MUST 通过

#### Scenario: 超过上限

- **WHEN** `bonus_tiles` 为 `65`
- **THEN** MUST 返回 `TooManyBonusTiles { count: 65, max: 64 }`
