# sichuan-scoring Specification

## Purpose
TBD - created by archiving change hand-analysis-completion. Update Purpose after archive.
## Requirements
### Requirement: 川麻手牌结果只包含番型与总番

川麻计分 MUST 接收标准形、七对或其它川麻允许的和牌形，返回：

- 番型集合，每项含稳定 id、名称、番值；
- 总番；
- 计入起和的番（川麻默认无起和，等于总番）；
- `minipoints = None`、`points = None`；
- `minimum_fan = None`、`minimum_fan_met = true`。

川麻计分 MUST NOT 返回支付矩阵、杠分、血战/血流结算或牌局状态。

#### Scenario: 单局番型

- **WHEN** 分析一手清一色对对胡
- **THEN** 结果 MUST 含 `Sichuan.QingDui`，且 `minipoints` / `points` MUST 为 `None`

#### Scenario: 花牌拒绝

- **WHEN** 川麻计分上下文含花牌
- **THEN** MUST 返回 `FlowersNotAllowed`

### Requirement: 11 个番型与默认番值

川麻 MUST 支持以下 11 个番型，默认番值 MUST 为：

| id | 名称 | 默认番值 |
| --- | --- | ---: |
| `Sichuan.PingHu` | 平胡 | 1 |
| `Sichuan.DuiDuiHu` | 对对胡 | 1 |
| `Sichuan.QingYiSe` | 清一色 | 4 |
| `Sichuan.QiDui` | 七对 | 4 |
| `Sichuan.LongQiDui` | 龙七对 | 8 |
| `Sichuan.QingDui` | 清对 | 8 |
| `Sichuan.JiangDui` | 将对 | 8 |
| `Sichuan.YaoJiu` | 幺九 | 8 |
| `Sichuan.DaiYaoJiu` | 带幺九 | 4 |
| `Sichuan.JinGouDiao` | 金钩钓 | 4 |
| `Sichuan.ShiBaLuoHan` | 十八罗汉 | 16 |

总番 MUST 为命中番型番值之和；除本规格声明的互斥（清对与清一色/对对胡、龙七对与七对、
幺九与带幺九）外 MUST NOT 额外互斥，将对、金钩钓、十八罗汉 MUST 可与不冲突的番型复合。

#### Scenario: 平胡兜底

- **WHEN** 手牌不满足其它 10 个番型
- **THEN** MUST 计 `Sichuan.PingHu`

#### Scenario: 清对

- **WHEN** 手牌同时满足清一色与对对胡
- **THEN** MUST 只计 `Sichuan.QingDui`，MUST NOT 再计 `Sichuan.QingYiSe` 或 `Sichuan.DuiDuiHu`

### Requirement: 七对与龙七对互斥

七对 MUST 为 7 个对子；龙七对 MUST 为含至少一组四张同牌的五对/七对形。
龙七对成立时 MUST NOT 再计七对。
七对与龙七对 MUST NOT 计根。

#### Scenario: 龙七对

- **WHEN** 七对形含 `1111m`
- **THEN** MUST 计 `Sichuan.LongQiDui`，MUST NOT 计 `Sichuan.QiDui` 或 `Sichuan.Gen`

#### Scenario: 普通七对

- **WHEN** 七对形不含四张同牌
- **THEN** MUST 计 `Sichuan.QiDui`

### Requirement: 幺九与带幺九互斥

幺九 MUST 为全部牌张都是 `1` 或 `9` 的序数牌；带幺九 MUST 为标准形中每副面子和雀头都含
`1` 或 `9`。幺九成立时 MUST NOT 再计带幺九。

#### Scenario: 幺九

- **WHEN** 手牌全部由 `1m`/`9m`/`1p`/`9p`/`1s`/`9s` 组成
- **THEN** MUST 计 `Sichuan.YaoJiu`，MUST NOT 计 `Sichuan.DaiYaoJiu`

#### Scenario: 带幺九

- **WHEN** 标准形每副面子和雀头都含 `1` 或 `9`，但并非全部牌张都是幺九
- **THEN** MUST 计 `Sichuan.DaiYaoJiu`

### Requirement: 将对、金钩钓与十八罗汉

将对 MUST 为对对胡且全部牌张只含 `2`/`5`/`8`。
金钩钓 MUST 为四副副露且单钓雀头。
十八罗汉 MUST 为四杠。
三者 MUST 可与不冲突的其它番型复合；具体互斥按本规格与 `sichuan.*` 配置执行。

#### Scenario: 将对

- **WHEN** 对对胡且全部牌张只含 `2`/`5`/`8`
- **THEN** MUST 计 `Sichuan.JiangDui`

#### Scenario: 金钩钓

- **WHEN** 四副副露且和牌张为单钓
- **THEN** MUST 计 `Sichuan.JinGouDiao`

#### Scenario: 十八罗汉

- **WHEN** 手牌有四个杠
- **THEN** MUST 计 `Sichuan.ShiBaLuoHan`

### Requirement: 根、自摸与封顶

非七对形中，每个四张同牌 MUST 计一个 `Sichuan.Gen`（含杠子占用的四张），
每个根的番值取 `sichuan.gen_fan`。
自摸 MUST 计 `Sichuan.SelfDraw`，番值取 `sichuan.self_draw_fan`；为 `0` 时 MUST NOT 输出该番型。
`sichuan.cap > 0` 时总番 MUST 取 `min(原始总番, cap)`；`cap = 0` MUST 表示不封顶。
番值为 `0` 的番型 MUST NOT 输出。

#### Scenario: 两个根

- **WHEN** 手牌含两组四张同牌且不是七对
- **THEN** `Sichuan.Gen` 的番值 MUST 等于 `2 × sichuan.gen_fan`

#### Scenario: 封顶

- **WHEN** 原始总番为 12，`sichuan.cap = 8`
- **THEN** 结果总番 MUST 为 8

#### Scenario: 关闭自摸番

- **WHEN** `sichuan.self_draw_fan = 0` 且自摸
- **THEN** MUST NOT 输出 `Sichuan.SelfDraw`

### Requirement: 高层入口与 CLI 一致

`winning_hand_with_variant`、`winning_hand_with_config` 与 CLI `winning-hand --variant sichuan`
MUST 使用同一套 `SichuanEngine` / `SichuanConfig` 计算番型与总番。
结果 MUST 包含 `engine = "sichuan"`、`patterns`、`fan`、`counted_fan`；
`minipoints` 与 `points` MUST 为 `None`。
未给定缺时，库与 CLI MUST 使用同一套三门枚举结果，并在
`inputs.lack_suit`、`inputs.lack_suit_source`、`inputs.lack_suit_candidates` 回显。
CLI JSON MUST 输出 `patterns[].id`、`patterns[].fan`、`fan`、`counted_fan`，
且 `minipoints` / `points` 为 `null`。

#### Scenario: 库与 CLI 对拍

- **WHEN** 同一手牌分别调用 `winning_hand_with_config` 与 CLI `winning-hand --variant sichuan --json`
- **THEN** 番型 id 集合、总番与生效定缺 MUST 相等

#### Scenario: 缺少定缺

- **WHEN** 使用默认 `sichuan-chengdu` 配置且未提供定缺
- **THEN** MUST 按枚举结果分析并回显来源 `enumerated`，MUST NOT 返回 `LackSuitRequired`

### Requirement: 低层川麻引擎拒绝不适用输入

`SichuanEngine::score` 在以下任一条件成立时 MUST 返回可识别错误：

- `ScoreContext.bonus_tiles > 0`
- `ScoreContext.seat_wind.is_some()`
- `ScoreContext.round_wind.is_some()`

错误信息 MUST 说明川麻不接受宝牌或风。MUST NOT 静默忽略这些输入。
高层入口传入风时 MUST 走同一拒绝路径，不得静默丢弃。

#### Scenario: 拒绝宝牌

- **WHEN** 直接调用 `SichuanEngine::score` 且 `bonus_tiles = 1`
- **THEN** MUST 返回 `Unsupported`，错误信息 MUST 说明川麻不接受宝牌

#### Scenario: 拒绝风

- **WHEN** 直接调用 `SichuanEngine::score` 且 `seat_wind = Some(East)`
- **THEN** MUST 返回 `Unsupported`，错误信息 MUST 说明川麻不接受风

### Requirement: 川麻单局支付结果

`WinPayment` MUST 同时给出：

- `total`：荣和全额；自摸时每家应付；
- `payer_count`：荣和 `1`，自摸 `3`；
- `total_received`：荣和等于 `total`，自摸等于 `total × payer_count`；
- `from_discarder`：荣和付款方金额；
- `from_each`：自摸每家金额。

`total_received` MUST 使用饱和乘法，MUST NOT 因溢出回绕。
旧字段 `total`、`from_discarder`、`from_each` MUST 保持原有数值语义。
`payment()` 是独立的支付辅助函数，MUST NOT 进入 `SichuanEngine::score` 的返回结果；
计分结果仍不返回支付矩阵。

#### Scenario: 荣和

- **WHEN** `payment(3, rules, false)`
- **THEN** `payer_count` MUST 为 1，`total_received` MUST 等于 `total`

#### Scenario: 自摸

- **WHEN** `payment(2, rules, true)`
- **THEN** `payer_count` MUST 为 3，`total_received` MUST 等于 `from_each × 3`

#### Scenario: 饱和乘法

- **WHEN** `total` 极大且自摸
- **THEN** `total_received` MUST 饱和到 `u64::MAX`，MUST NOT 回绕

### Requirement: 定缺省略时枚举三门

川麻和牌分析在未给定缺时 MUST 枚举 `m`、`p`、`s` 三种定缺，MUST NOT 选默认值，
MUST NOT 按张数推断。

- 候选 MUST 是手牌（含副露）里张数为 `0` 的花色。
- 只有一个候选时 MUST 使用它。
- 有多个候选时 MUST 按 `m` < `p` < `s` 选第一个；这些候选都不在手牌里，
  和牌形与计分值 MUST 相同，结果 MUST 去重后只返回一份。
- 没有候选（三门都出现）时 MUST 返回可识别的缺一门无解错误，错误信息 MUST 列出
  三门张数与每种定缺为何不成立。该错误是规则结论，MUST NOT 当作缺参错误。

结果 MUST 回显生效定缺、来源 `enumerated` 与候选列表。
显式给出的定缺 MUST 优先，来源 `explicit`，且 MUST NOT 参与枚举。
`structural.requires_lack_suit` MUST NOT 影响枚举。

#### Scenario: 只有一个候选

- **WHEN** 分析 `123m456m789m123p11p`，和牌张 `1p`，未提供定缺
- **THEN** 生效定缺 MUST 为 `s`，来源 MUST 为 `enumerated`，候选 MUST 为 `["s"]`

#### Scenario: 单门手牌去重

- **WHEN** 分析只含万子的和牌手牌，未提供定缺
- **THEN** `p` 与 `s` 都满足，结果 MUST 只返回一份，生效定缺 MUST 为 `p`，
  候选 MUST 为 `["p", "s"]`

#### Scenario: 三门齐全无解

- **WHEN** 分析 `123m456m456p789s55p`，和牌张 `5p`，未提供定缺
- **THEN** MUST 返回缺一门无解错误，信息 MUST 含 `m`、`p`、`s` 的张数与逐门原因

#### Scenario: 显式优先

- **WHEN** 同一手牌显式给出定缺 `s`
- **THEN** 来源 MUST 为 `explicit`，候选列表 MUST 为空，结果 MUST 与枚举到 `s` 时逐字段一致
