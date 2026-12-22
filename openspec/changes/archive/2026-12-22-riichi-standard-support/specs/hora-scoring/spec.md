## MODIFIED Requirements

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

## ADDED Requirements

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
