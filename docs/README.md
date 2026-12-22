# 规则说明

本目录介绍本库支持的三种麻将规则：日麻、川麻、国标。每篇都包含牌集、手牌规则、和牌要求、
计分规则，以及「本库支持到哪一层」的清单。

| 文档 | 规则 | 代码标识 | 预设 |
| --- | --- | --- | --- |
| [日麻](riichi.md) | 日本立直麻将 | `riichi` | `riichi-standard` |
| [川麻](sichuan.md) | 四川麻将（成都血战） | `sichuan` | `sichuan-chengdu` |
| [国标](mcr.md) | 中国竞技麻将 | `mcr` | `mcr-official` |

## 三规则对照

| 项目 | 日麻 | 川麻 | 国标 |
| --- | --- | --- | --- |
| 牌张总数 | 136 | 108 | 144 |
| 字牌 | 7 种 | 无 | 7 种 |
| 花牌 | 无 | 无 | 8 张，每种 1 张 |
| 赤宝牌 | 3 张（`0m` / `0p` / `0s`） | 无 | 无 |
| 吃 | 可 | 不可 | 可 |
| 和牌形态 | 标准形、七对、十三幺 | 标准形、七对 | 标准形、七对、十三幺、无将 |
| 七对拆分四张同牌 | 不允许 | 允许（龙七对） | 允许 |
| 组合龙特殊顺子 | 不支持 | 不支持 | 支持 |
| 起和门槛 | 0 番，但必须有役 | 0 番，必须缺一门 | 8 番，花牌番不计入 |
| 计值单位 | 番加符折算点数 | 番数翻倍 | 番种定值 |
| 支付 | 庄闲各档，进位到 100 | 底分乘 `2^番` | 无支付 |
| 起和错误 | `NoYaku` | 无番数门槛，留定缺牌会拒绝 | `BelowMinimumFan` |

## 支持度总览

分层看，本库覆盖「手牌域」的完整链路：牌张模型、向听与进张、和牌分解、番种与计分。
不包括牌局流程与桌面结算。

| 层级 | 日麻 | 川麻 | 国标 |
| --- | --- | --- | --- |
| 牌张与牌集 | 完成 | 完成 | 完成（含花牌旁路） |
| 向听与进张 | 完成 | 完成（定缺死牌） | 完成（含无将向听） |
| 副露机会向听 | 完成 | 完成（默认不可吃） | 完成 |
| 和牌分解 | 完成 | 完成 | 完成（含组合龙） |
| 番种 / 役种 | 36 个手牌役 + 9 个额外役 | 11 个番型 | 81 个番种 |
| 计分结果 | 番、符、点数 | 番、封顶 | 番、计入起和番、起和判定 |
| 支付 | 庄闲五档点数 | 单局翻倍加杠分 | 无（国标不计点） |
| 高层和牌入口 | `winning_hand` | `winning_hand --variant sichuan` | `winning_hand --variant mcr` |
| CLI 覆盖 | 五个命令全部可用 | 向听两条加 `winning-hand` | 向听两条加 `winning-hand` |
| 规则配置 | `riichi.*` 9 项 | `sichuan.*` 19 项 | `mcr.*` 3 项 |
| 牌局流程 | 未建模 | 未建模 | 未建模 |

「牌局流程」包括发牌、巡目、舍牌、振听、立直宣告、流局、血战结算、比赛编排。
本库定位是手牌分析引擎，这些内容不在范围内。

## 分析边界

手牌分析只使用能从手牌本身得到的信息，以及规则配置。依赖牌局状态的信息，必须按下面两条之一处理：

1. **作为输入直接给出**：宝牌数、自风与场风、额外役种（立直、一发、海底等）、国标局面标志
   （杠上开花、抢杠和、和绝张）、花牌。
2. **枚举全部可能**：庄家与闲家的点数、荣和与自摸的支付档位，由一次调用全部返回，
   不替调用方挑一个。川麻定缺只有三门可选，因此也可以省略：三门都枚举，和牌取满足缺一门的那一种，
   牌效取最优。

判据：如果一个结论会随牌局状态变化，而该状态既没有作为输入给出，也没有被枚举，
就属于越界。越界有两种表现：把未说明的默认值当成事实，或者把需要外部信息的结果当确定值输出。
缺参本身不越界，缺参却不说明才越界。

不做的内容：振听、立直宣告与一发时机、巡目与牌山、宝牌指示牌与里宝牌、对手手牌与副露、
点数移动、流局与桌面结算。

### 缺参处理

调用方可以只给一部分外部参数。缺失的参数不臆造默认结论，也不阻断分析：可枚举的直接枚举，
其余按忽略处理，并在输出说明局限。

- 文本输出与 JSON 都要列出缺失项及其影响，例如「未提供自风与场风：自风、场风役与连风雀头符未计」。
- 影响方向要写清：番数与点数可能偏低；国标可能因此少计圈风刻与门风刻而误判未达起和。
- 依赖缺失参数的否定性结论（无役、未达起和）必须与说明同时出现，不得单独当作结论。
- 能枚举的结果仍然枚举（庄家与闲家、荣和与自摸），不得因缺参只给一个分支。
- 可枚举的参数省略时直接枚举：定缺把 `m`、`p`、`s` 三种都算一遍，和牌取满足缺一门的那一种，
  牌效取最优（距离 → 进张数 → 结构向听 → 花色顺序）；输出回显采用的花色与来源。
- 显式给出的参数优先于枚举结果，输出要标明来源是显式还是枚举。

本库的落点：`winning-hand` 成功 JSON 的 `data.limitations` 与失败 JSON 的 `error.limitations`
逐项给出 `input`（`seat_wind` / `round_wind`）与 `effect`，文本输出的「局限」段复用同一文案；
`data.inputs` 回显宝牌数、风、额外役、国标局面与定缺；定缺省略时回显采用值、候选与来源。
无风手牌不产生风局限项。进张类结果带 `advance_count_scope = "self_view"`，说明张数只扣自家已用牌。

## 牌张记法

- 牌种：`<num><type>`，`num` 为 `0`–`9`，`type` 为 `m`（万）、`p`（筒）、`s`（索）、`z`（字）、`f`（花）。
  `0` 只用于数牌表示赤五，`0z` 与 `0f` 是非法牌张。
- 分组写法：`123m456p789s1122z`。
- 赤宝牌：`0m` / `0p` / `0s`。
- 字牌：`1z`–`4z` 为风牌，`5z`–`7z` 为三元牌。
- 花牌：`1f`–`8f`，依次春夏秋冬梅兰竹菊。
- 副露：逗号分隔，例如 `123m,111z`；暗杠写作 `0` 加数字加数字加 `0` 加牌种，例如 `0550m`。

## 常用命令

```shell
cd rust

# 向听与进张
cargo run -p mahjong-cli -- hand-efficiency 113579m2246p579s --lang zh
cargo run -p mahjong-cli -- meld-efficiency 3467m119p 5m --lang zh

# 日麻和牌与番符点数
cargo run -p mahjong-cli -- winning-hand 123m456p789s111z22z --winning-tile 1z --self-draw --lang zh
cargo run -p mahjong-cli -- score 2 30 --lang zh

# 国标和牌
cargo run -p mahjong-cli -- winning-hand 555z666z777z123m11p --winning-tile 1p --variant mcr --self-draw --lang zh

# 川麻向听与和牌（定缺可省略，缺省枚举三门）
cargo run -p mahjong-cli -- hand-efficiency 123m456m789p11s22p --variant sichuan --lack-suit s --lang zh
cargo run -p mahjong-cli -- winning-hand 123m456m789m123p11p --winning-tile 1p --variant sichuan --lack-suit s --self-draw --lang zh

# 规则选项表
cargo run -p mahjong-cli -- rules --variant mcr --lang zh
```

## 事实源

规则文档是入口说明，行为契约以规格为准：

| 主题 | 规格 |
| --- | --- |
| 牌张与牌集 | `openspec/specs/tile-model/spec.md` |
| 规则描述与和牌形态 | `openspec/specs/rules-variant/spec.md` |
| 向听分析 | `openspec/specs/shanten-analysis/spec.md` |
| 和牌与计值 | `openspec/specs/hora-scoring/spec.md` |
| 国标番种 | `openspec/specs/mcr-scoring/spec.md` |
| 规则配置 | `openspec/specs/rule-config/spec.md`、`riichi-config`、`sichuan-config`、`mcr-config` |
| 命令行 | `openspec/specs/cli/spec.md` |

术语与命名以 `DOMAIN_GLOSSARY.md` 为准。实现状态与已知限制见 `rust/README.md`。

## 已知口径不一致

以下一处是文档与代码之间的口径差，读文档时需要留意：

1. **三元牌编号**：`riichi.rs` 把 `5z` 标为白、`7z` 标为「中」，
   而 `tile.rs` 头部注释与 `tile-model` 主规格写作「东南西北中发白」（即 `5z` 为中）。
   当前实现按日麻常用记法（`5z` 白、`6z` 发、`7z` 中），需要统一时另开命名修正 change。
