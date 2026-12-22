# cli Specification

## Purpose

定义 Rust CLI 的命令语法、规则模式、三语与 JSON 输出、退出码，以及与库结果的字段对应关系。

适用实现：`rust/crates/mahjong-cli`，二进制 `mahjong`。
## Requirements
### Requirement: CLI 提供四个命令与稳定参数语法

CLI 二进制 MUST 为 `mahjong`，提供 `hand-efficiency`、`meld-efficiency`、`winning-hand`、`score`、`rules` 五个子命令。
牌张参数 MUST 使用 `123m456p789s1122z` 分组记法，赤五 MUST 写作 `0m` / `0p` / `0s`；
副露 MUST 为逗号分隔的 `123m,111z`，暗杠 MUST 为 `0dd0t`（如 `0550m`）。

命令选项 MUST 至少包含：

| 命令 | 位置参数 | 选项 |
| --- | --- | --- |
| `hand-efficiency` | `<tiles>` | `--melds`、`--lack-suit` |
| `meld-efficiency` | `<tiles> <chance-tile>` | `--no-chow`、`--lack-suit` |
| `winning-hand` | `<tiles>` | `--winning-tile`、`--self-draw`、`--discard-win`、`--bonus-tiles`、`--seat-wind`、`--round-wind`、`--melds` |
| `score` | `<fan> <minipoints>` | `--self-draw`、`--discard-win`、`--dealer` |
| `rules` | 无 | 无（`--variant` 过滤 schema） |

未知子命令、未知选项、缺少必填参数 MUST 在 stderr 输出用法并以退出码 `2` 结束，
MUST NOT 输出部分计算结果。

兼容别名 MUST 等价于对应 canonical 名，且 MUST 不出现在 `--help` 与 `--json`：
`shanten` → `hand-efficiency`，`--tsumo` → `--self-draw`，`--ron` → `--discard-win`，`--dora` → `--bonus-tiles`。
不在此列表的旧名 MUST 报未知命令或未知选项。

#### Scenario: 向听分析

- **WHEN** 执行 `mahjong hand-efficiency 113579m2246p579s`
- **THEN** stdout MUST 含 `3向听` 与进张牌，退出码 MUST 为 `0`

#### Scenario: 带副露的和牌分析

- **WHEN** 执行 `mahjong winning-hand 123m456p789s1122z --winning-tile 2z --self-draw --bonus-tiles 2`
- **THEN** stdout MUST 含和牌张、役种、番、符与庄闲点数，退出码 MUST 为 `0`

#### Scenario: 兼容别名

- **WHEN** 执行 `mahjong shanten 113579m2246p579s --tsumo`
- **THEN** 行为 MUST 等价于 `mahjong hand-efficiency ... --self-draw`，且 `--help` MUST NOT 列出别名

#### Scenario: 未知命令

- **WHEN** 执行 `mahjong unknown 123m`
- **THEN** stderr MUST 含用法说明，退出码 MUST 为 `2`，stdout MUST NOT 含计算结果

### Requirement: 规则模式在 CLI 上显式选择

`--variant` MUST 接受 `riichi`、`sichuan`、`mcr`，大小写不敏感，缺省 MUST 为 `riichi`。
成功输出 MUST 回显实际使用的模式。

支持矩阵：

| 命令 | `riichi` | `sichuan` | `mcr` |
| --- | --- | --- | --- |
| `hand-efficiency` | 是 | 是 | 是 |
| `meld-efficiency` | 是 | 是 | 是 |
| `winning-hand` | 是 | 是 | 是 |
| `score` | 是 | 否 | 否 |

选择 `sichuan` 时，`--lack-suit m|p|s` MUST 可选：省略时 MUST 枚举三门，
MUST NOT 因缺少该参数退出 `2`。和牌取满足缺一门的一项（三门齐全时返回无解错误），
向听取最优（距离 → 进张数 → 结构向听 → `m` < `p` < `s`）。
显式给出的 `--lack-suit` MUST 优先于枚举，并 MUST 按最终生效的 `RuleConfig` 校验合法性。
`--lack-suit` 在非川麻模式或 `score` 上 MUST 以退出码 `2` 拒绝。
`--bonus-tiles` 只在日麻 `winning-hand` 中表示宝牌数；在 `mcr` 与 `sichuan` 下 MUST 以退出码 `2` 拒绝。
不支持的「命令 + 模式」组合 MUST 以退出码 `2` 结束，并在 stderr 指明命令与模式，
MUST NOT 静默回退到日麻。

#### Scenario: 川麻向听

- **WHEN** 执行 `mahjong hand-efficiency 123m456m789p11s22p --variant sichuan --lack-suit s`
- **THEN** 结果 MUST 按川麻牌集计算，缺门进张 MUST 被排除，且输出 MUST 标明 `sichuan`

#### Scenario: 川麻向听省略定缺

- **WHEN** 同一命令省略 `--lack-suit`
- **THEN** 退出码 MUST 为 `0`，结果 MUST 等于分别显式传 `m`、`p`、`s` 三者中的最优，
  并 MUST 标明来源为枚举

#### Scenario: 川麻关闭定缺

- **WHEN** 使用 `requires_lack_suit = false` 的川麻配置执行 `hand-efficiency` 且不提供 `--lack-suit`
- **THEN** MUST 成功分析并枚举三门，结果 MUST 与默认配置逐字段一致；
  该字段只是牌局层元数据，MUST NOT 改变分析行为

#### Scenario: 川麻和牌

- **WHEN** 执行 `mahjong winning-hand 123m456m789m123p11p --winning-tile 1p --variant sichuan`
- **THEN** 退出码 MUST 为 `0`，输出 MUST 标明 `sichuan`、定缺 `s`、来源枚举与川麻番型

#### Scenario: 三门齐全无解

- **WHEN** 执行 `winning-hand 123m456m456p789s55p --winning-tile 5p --variant sichuan`
- **THEN** 退出码 MUST 为 `2`，stderr MUST 列出 `m`、`p`、`s` 的张数与缺一门无解原因

#### Scenario: 国标和牌

- **WHEN** 执行 `mahjong winning-hand 147m258p369s234m55m --winning-tile 5m --variant mcr`
- **THEN** 退出码 MUST 为 `0`，输出 MUST 标明 `mcr`，且 MUST 含组合龙与平和

#### Scenario: 国标拒绝宝牌参数

- **WHEN** 执行 `mahjong winning-hand 123m456p789s11z55z --winning-tile 5z --variant mcr --bonus-tiles 2`
- **THEN** 退出码 MUST 为 `2`，stderr MUST 说明花牌写在 `<tiles>`，不得把 2 当宝牌计入

#### Scenario: 国标拒绝点数查询

- **WHEN** 执行 `mahjong score 8 30 --variant mcr`
- **THEN** 退出码 MUST 为 `2`，stderr MUST 说明 `score` 不支持 `mcr`

#### Scenario: 未知规则模式

- **WHEN** 传入 `--variant unknown`
- **THEN** 退出码 MUST 为 `2`，stdout MUST NOT 含部分结果

### Requirement: 输出、JSON 与退出码稳定

默认输出 MUST 为人类可读文本，并按 `--lang zh|en|ja` 选择文案；
未给出 `--lang` 时 MUST 读取 `LANG` / `LC_ALL`：`zh*` 用中文、`ja*` 用日文、其余英文。

`--json` MUST 向 stdout 写入恰好一个 JSON 对象，MUST NOT 混入日志、提示或用法文本。
成功对象 MUST 为 `{"command","variant","ok":true,"data"}`；
失败对象 MUST 为 `{"command","variant","ok":false,"error":{"kind","message"}}`，
`kind` MUST 为 `usage` 或 `runtime`。
`data` MUST 使用下划线字段名，至少覆盖对应库结果的公开字段（距离、进张、弃牌表、改良、副露机会、
番种、fan、counted_fan、minimum_fan、minimum_fan_met、minipoints、points、flowers）；
距离字段 MUST 为 `distance`，结构距离 MUST 为 `structural_distance`，
弃牌表 MUST 为 `discard_to_distance`，番种命中值 MUST 为 `fan`，命中次数 MUST 为 `count`。

退出码 MUST 为：成功 `0`；参数、牌张、规则输入校验失败 `2`；运行期失败 `1`。
国标低于起和是分析结论而不是输入错误：`winning-hand --variant mcr` MUST 以退出码 `0` 输出
`ok:true` 与 `minimum_fan_met:false`，MUST NOT 丢弃番种明细。

#### Scenario: JSON 输出

- **WHEN** 执行 `mahjong hand-efficiency 113579m2246p579s --json`
- **THEN** stdout MUST 可被解析为单个 JSON 对象，`ok` 为 `true`，`data.distance` MUST 为 `3`

#### Scenario: 校验失败

- **WHEN** 执行 `mahjong hand-efficiency 123m --json`
- **THEN** 退出码 MUST 为 `2`，stdout 的 `ok` MUST 为 `false`，`error.kind` MUST 为 `usage`

#### Scenario: 语言检测

- **WHEN** 未给出 `--lang` 且 `LANG=ja_JP.UTF-8`
- **THEN** 文本输出 MUST 使用日语文案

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

### Requirement: 日麻额外役与规则选项

`winning-hand` MUST 接受以下额外役开关：
`--riichi`、`--double-riichi`、`--ippatsu`、`--rinshan`、`--chankan`、`--haitei`、
`--houtei`、`--tenhou`、`--chiihou`。这些开关 MUST 映射到库的 `ExtraPatterns`，
CLI MUST NOT 自行判定或复制番值。

`winning-hand` MUST 接受以下规则选项：
`--no-open-all-simples`（别名 `--no-kuitan`）、`--double-wind-pair-two-fu`、
`--round-up-mangan`、`--no-counted-limit`、`--no-multiple-limits`、
`--no-compound-limits`、`--unlimited-points`、`--allow-no-yaku`。

`score` MUST 接受 `--round-up-mangan`、`--no-counted-limit`、`--unlimited-points`。
新参数 MUST 为增量参数，MUST NOT 删除、改名或改变既有参数语义。
成功 JSON 结构 MUST 保持不变，额外役 MUST 继续通过 `data.patterns` 输出。

#### Scenario: 立直一发

- **WHEN** 执行 `mahjong winning-hand 123m456p789s11z22z --winning-tile 2z --self-draw --riichi --ippatsu`
- **THEN** `data.patterns` MUST 含 `Richi` 与 `Ippatsu`，且番数 MUST 比未加两项时多 2

#### Scenario: 关闭累计役满

- **WHEN** 执行 `mahjong winning-hand ... --no-counted-limit`，手牌为真实国士无双
- **THEN** 庄家荣和 MUST 仍为 `48000`，MUST NOT 降为三倍满

#### Scenario: 无役默认拒绝

- **WHEN** 执行 `mahjong winning-hand ...` 分析无役和牌且未给 `--allow-no-yaku`
- **THEN** 退出码 MUST 为 `2`，`error.kind` MUST 为 `usage`，MUST NOT 输出成功结果

#### Scenario: 显式允许无役

- **WHEN** 执行同一牌例并附加 `--allow-no-yaku`
- **THEN** 退出码 MUST 为 `0`，`data.fan` MUST 为 `0`

#### Scenario: 点数查询切上

- **WHEN** 执行 `mahjong score 3 60 --round-up-mangan`
- **THEN** 庄家荣和 MUST 为 `12000`，闲家荣和 MUST 为 `8000`

#### Scenario: 非法参数组合

- **WHEN** 同时给出 `--tenhou` 与 `--chiihou`，或在有副露时给出 `--riichi`
- **THEN** 退出码 MUST 为 `2`，stderr MUST 说明参数冲突，MUST NOT 输出部分结果

#### Scenario: 额外役与和牌方式冲突

- **WHEN** 给出 `--chankan --self-draw`，或给出 `--haitei` 而没有 `--self-draw`
- **THEN** 退出码 MUST 为 `2`，stderr MUST 说明该额外役要求的和牌方式，MUST NOT 输出部分结果

### Requirement: 分析命令接受统一规则配置

`hand-efficiency`、`meld-efficiency`、`winning-hand` MUST 接受全局 `--rule-preset <name>` 和
`--rules <path>`。
`--rule-preset` MUST 选择内置 preset；`--rules` MUST 读取版本化 JSON。
两者同时出现时 MUST 先应用文件中的 preset，再应用文件覆盖；CLI 显式单选项参数 MUST 优先于文件值。
`--variant` 与 preset 不匹配时 MUST 以退出码 `2` 拒绝，MUST NOT 静默改换变种。
未提供配置参数时行为 MUST 与 change 前一致。

#### Scenario: preset

- **WHEN** 执行 `mahjong hand-efficiency 113579m2246p579s --rule-preset sichuan-chengdu --lack-suit s`
- **THEN** 分析 MUST 使用川麻成都默认配置，输出 MUST 标明 preset

#### Scenario: JSON 覆盖

- **WHEN** 执行 `mahjong winning-hand ... --rules local.json`，文件覆盖 `riichi.round_up_mangan = true`
- **THEN** 计值 MUST 使用覆盖后的值，输出 MUST 回显实际覆盖 key

#### Scenario: 变种不匹配

- **WHEN** 执行 `mahjong hand-efficiency ... --variant riichi --rule-preset sichuan-chengdu`
- **THEN** 退出码 MUST 为 `2`，stderr MUST 说明 preset 与变种不匹配

### Requirement: rules 命令提供 schema 与 preset

新增 `rules` 命令 MUST 支持文本和 `--json` 输出。
输出 MUST 包含可用 preset 列表，以及当前变种的选项 key、类型、默认值、说明和 `available`。
`--variant` MUST 过滤 schema。
`engine_available` MUST 反映当前 CLI 的和牌分析支持矩阵；日麻、国标、川麻均为 `true`。
`rules` MUST NOT 执行和牌分析或返回牌局结果。

#### Scenario: 列出日麻选项

- **WHEN** 执行 `mahjong rules --variant riichi --json`
- **THEN** `data.presets` MUST 含 `riichi-standard`，`data.options` MUST 含 `riichi.round_up_mangan`

#### Scenario: 国标 schema 全部可用

- **WHEN** 执行 `mahjong rules --variant mcr --json`
- **THEN** `engine_available` MUST 为 `true`，四项 MCR 选项 MUST 全部 `available: true`

#### Scenario: 川麻 schema

- **WHEN** 执行 `mahjong rules --variant sichuan --json`
- **THEN** `engine_available` MUST 为 `true`，且 MUST 含 `sichuan.*` 与 `structural.*` 选项

### Requirement: 配置 JSON 版本化且错误稳定

`--rules` 文件 MUST 是单个 JSON 对象，至少包含 `version`；当前版本 MUST 为 `1`。
`preset` 可省略；`overrides` MUST 为 key 到值的对象。
未知字段、未知 key、类型错误、越界、枚举非法、版本不匹配 MUST 以退出码 `2` 拒绝，
stdout MUST NOT 含部分分析结果。

#### Scenario: 未知 key

- **WHEN** `--rules` 包含 `overrides["riichi.unknown"]`
- **THEN** 退出码 MUST 为 `2`，错误 MUST 指出 `riichi.unknown`

#### Scenario: 版本不匹配

- **WHEN** `--rules` 的 `version` 为 2
- **THEN** 退出码 MUST 为 `2`，错误 MUST 说明只支持版本 1

### Requirement: 配置回显为 additive 字段

成功 JSON MUST 保持 `{"command","variant","ok":true,"data"}` 外壳。
提供配置参数时 MAY 增加顶层 `rule_config` 对象，包含 `preset`、`id` 和 `overrides` 列表；
未提供配置参数时 MUST NOT 改变旧字段含义。
`data` 中原有字段 MUST 保持原名与语义。

#### Scenario: 配置回显

- **WHEN** 执行 `mahjong winning-hand ... --rule-preset riichi-standard --json`
- **THEN** `rule_config.preset` MUST 为 `riichi-standard`，`data` 的既有番符字段 MUST 仍可读取

#### Scenario: 旧输出

- **WHEN** 执行不提供配置参数的既有日麻命令
- **THEN** 旧 JSON 字段和值 MUST 与 change 前一致

### Requirement: 国标和牌文本与 JSON 输出

`winning-hand --variant mcr` 的文本输出 MUST 含：模式、门清牌与副露、和牌张、自摸/荣和、
花牌列表与花牌番、番种列表（含每个番种的次数与番值）、总番、计入起和的番、起和线与是否达到。
MCR 文本 MUST NOT 输出符数与庄闲点数。
低于 8 番时 MUST 追加“未达到起和番，不能和牌”的明确文案。

MCR JSON `data` MUST 含：`engine`、`winning_tile`、`self_draw`、`wait`、`patterns`（每项含
`id`、`name`、`fan`、`count`）、`fan`、`counted_fan`、`minimum_fan`、`minimum_fan_met`、
`flowers`；`minipoints` 与 `points` MUST 为 `null`。
`fan` MUST 等于各 `patterns[].fan` 之和；`counted_fan` MUST 等于总番减去花牌番。

#### Scenario: 正常国标文本

- **WHEN** 执行 `mahjong winning-hand 555z666z777z123m11p --winning-tile 1p --variant mcr --self-draw --lang zh`
- **THEN** stdout MUST 含“大三元”、总番、计入起和的番、起和线与已达成，MUST NOT 含符数或庄闲点数

#### Scenario: 正常国标 JSON

- **WHEN** 执行 `mahjong winning-hand 555z666z777z123m11p --winning-tile 1p --variant mcr --json`
- **THEN** `data.engine` MUST 为 `mcr`，`data.minimum_fan` MUST 为 `8`，
  `data.minimum_fan_met` MUST 为 `true`，`data.minipoints` 与 `data.points` MUST 为 `null`，
  且 `data.fan` MUST 等于各 `patterns[].fan` 之和

#### Scenario: 低于起和

- **WHEN** 执行 `mahjong winning-hand 123m456p789s11z234s --winning-tile 4s --variant mcr --json`
- **THEN** 退出码 MUST 为 `0`，`ok` MUST 为 `true`，`data.minimum_fan_met` MUST 为 `false`，
  且 `data.patterns` MUST 保留实际命中的番种

#### Scenario: 花牌

- **WHEN** 执行 `mahjong winning-hand 147m258p369s234m55m1f2f --winning-tile 5m --variant mcr --json`
- **THEN** `data.flowers` MUST 为 `["1f","2f"]`，`data.fan` MUST 比不带花牌时多 `2`，
  `data.counted_fan` MUST 不变，且分解结果 MUST 与不带花牌时一致

### Requirement: 国标局面番参数

`winning-hand --variant mcr` MUST 接受以下增量参数，并映射到 `McrContext`：

| 参数 | 语义 |
| --- | --- |
| `--after-kan` | 杠上开花；要求自摸 |
| `--robbing-kan` | 抢杠和；要求荣和 |
| `--last-tile` | 妙手回春（自摸）/ 海底捞月（荣和） |
| `--last-copy` | 和绝张 |

这些参数 MUST 只在 `winning-hand --variant mcr` 可用；其它变种或命令给出时 MUST 以退出码 `2` 拒绝。
参数 MUST NOT 引入牌局状态；调用方负责声明上下文。
未给出参数时 MUST 保持默认结果不变。

#### Scenario: 杠上开花

- **WHEN** 执行 `mahjong winning-hand ... --variant mcr --self-draw --after-kan`
- **THEN** `data.patterns` MUST 含 `KongBlossom`

#### Scenario: 抢杠和

- **WHEN** 执行 `mahjong winning-hand ... --variant mcr --robbing-kan`
- **THEN** `data.patterns` MUST 含 `RobbingKong`

#### Scenario: 海底捞月

- **WHEN** 执行 `mahjong winning-hand ... --variant mcr --last-tile`
- **THEN** 自摸时 `data.patterns` MUST 含 `LastTileDraw`，荣和时 MUST 含 `LastTileDiscard`

#### Scenario: 和绝张

- **WHEN** 执行 `mahjong winning-hand ... --variant mcr --last-copy`
- **THEN** `data.patterns` MUST 含 `LastTile`（和绝张，4 番）

### Requirement: 日麻荣和刻子与真实役满参数

`winning-hand` MUST 接受 `--ron-winning-pung-concealed`，映射为
`riichi.ron_winning_pung_open = false`；未给出时 MUST 保持默认 `true`。

`score` MUST 接受 `--true-yakuman`，把本次查询标记为真实役满；该参数 MUST 只影响本次查询，
MUST NOT 改变配置文件或其它命令。
`--true-yakuman` 与小于 `13` 的番数同时出现时 MUST 以退出码 `2` 拒绝。

#### Scenario: 荣和刻子按暗刻

- **WHEN** 执行 `winning-hand ... --ron-winning-pung-concealed`
- **THEN** 对碰荣和完成刻子 MUST 按暗刻计符并计入暗刻

#### Scenario: 真实役满查询

- **WHEN** 执行 `mahjong score 13 30 --true-yakuman --no-counted-limit`
- **THEN** 输出 MUST 按真实役满计算，MUST NOT 按三倍满计算

### Requirement: 和牌 JSON 回显输入与局限

成功 `winning-hand` JSON MUST 在 `data` 中 additive 增加：

- `inputs`：`bonus_tiles`、`seat_wind`、`round_wind`、`extra_patterns`、
  `mcr_context`、`lack_suit`；
- `limitations`：数组，每项含 `input`（`seat_wind` / `round_wind`）与 `effect`。

失败 JSON MUST 在 `error` 中 additive 增加同名 `limitations`；`error.kind` 与退出码 MUST 不变。
旧字段 MUST 保持原名与语义。未提供风时 `inputs.seat_wind` / `inputs.round_wind` MUST 为 `null`。
文本输出 MUST 在末尾追加「局限」段；失败文本 MUST 在错误信息后追加同样说明。

#### Scenario: 缺风无役 JSON

- **WHEN** 执行 `mahjong winning-hand 111z234m567p789s22m --winning-tile 2m --json`
- **THEN** `ok` MUST 为 `false`、`error.kind` MUST 为 `usage`、退出码 MUST 为 `2`，
  `error.limitations` MUST 含 `seat_wind`、`round_wind`

#### Scenario: 缺风国标 JSON

- **WHEN** 执行 `mahjong winning-hand 111z222z345m678p99s --winning-tile 9s --variant mcr --json`
- **THEN** `data.counted_fan` MUST 为 `7`、`data.minimum_fan_met` MUST 为 `false`，
  `data.limitations` MUST 含 `seat_wind`、`round_wind`

#### Scenario: 旧字段不变

- **WHEN** 解析任一成功 `winning-hand` JSON
- **THEN** `data.fan`、`data.points`、`data.patterns` MUST 保持原有字段名

### Requirement: 和牌文本说明局限

`winning-hand` 文本输出在 `limitations` 非空时 MUST 增加可读的「局限」段，列出缺失项与影响方向。
缺风无役时 MUST 同时输出无役结论与缺失项说明，MUST NOT 只输出否定结论。

#### Scenario: 缺风无役文本

- **WHEN** 执行 `mahjong winning-hand 111z234m567p789s22m --winning-tile 2m --lang zh`
- **THEN** stderr MUST 含无役结论与「未提供自风」「未提供场风」的说明

#### Scenario: 缺风国标文本

- **WHEN** 执行 `mahjong winning-hand 111z222z345m678p99s --winning-tile 9s --variant mcr --lang zh`
- **THEN** stdout MUST 含 7 番、未达起和与圈风刻/门风刻可能少计的说明

### Requirement: 不适用输入在 CLI 明确拒绝

`--variant sichuan` 下的 `--seat-wind` / `--round-wind` MUST 以退出码 `2` 拒绝，
错误信息 MUST 指明川麻不使用风牌。`--variant mcr` / `sichuan` 下的 `--bonus-tiles`
MUST 按既有口径拒绝。MUST NOT 静默忽略这些输入。

#### Scenario: 川麻拒绝风

- **WHEN** 执行 `mahjong winning-hand … --variant sichuan --lack-suit s --seat-wind E`
- **THEN** 退出码 MUST 为 `2`，错误信息 MUST 含「川麻」与 `--seat-wind`

### Requirement: 进张 JSON 标注口径

`hand-efficiency` / `meld-efficiency` 的 JSON MUST 增加
`data.advance_count_scope = "self_view"`。旧字段 MUST 保持不变。

#### Scenario: 进张口径字段

- **WHEN** 执行 `mahjong hand-efficiency ... --json`
- **THEN** `data.advance_count_scope` MUST 为 `"self_view"`

### Requirement: 川麻定缺枚举回显

`winning-hand --variant sichuan` 成功 JSON MUST 在 `data.inputs` 中给出
`lack_suit`（生效花色）、`lack_suit_source`（`explicit` / `enumerated`）与
`lack_suit_candidates`（满足缺一门的候选花色，按 `m` < `p` < `s`）。
`hand-efficiency` / `meld-efficiency --variant sichuan` 成功 JSON MUST 在 `data` 顶层
给出 `lack_suit` 与 `lack_suit_source`。非川麻模式下这些字段 MUST 为 `null` 或空数组。
文本输出 MUST 增加一行 `定缺: <花色>`；来源为枚举时 MUST 追加
「枚举三门」之类的说明。

#### Scenario: 和牌回显枚举

- **WHEN** 执行 `winning-hand 123m456m789m123p11p --winning-tile 1p --variant sichuan --json`
- **THEN** `data.inputs.lack_suit` MUST 为 `"s"`、
  `data.inputs.lack_suit_source` MUST 为 `"enumerated"`、
  `data.inputs.lack_suit_candidates` MUST 为 `["s"]`

#### Scenario: 单门手牌候选

- **WHEN** 分析只含万子的和牌手牌且未给 `--lack-suit`
- **THEN** `data.inputs.lack_suit_candidates` MUST 含 `p` 与 `s`，结果只输出一份

#### Scenario: 向听回显

- **WHEN** 执行 `hand-efficiency 123m456m789p11s22p --variant sichuan --json` 且未给 `--lack-suit`
- **THEN** `data.lack_suit` MUST 为三种定缺中的最优花色，
  `data.lack_suit_source` MUST 为 `"enumerated"`

#### Scenario: 显式来源

- **WHEN** 同一手牌显式给出 `--lack-suit m`
- **THEN** `lack_suit` MUST 为 `"m"`，`lack_suit_source` MUST 为 `"explicit"`，
  且结果 MUST 与只按 `m` 计算时逐字段一致

#### Scenario: 非川麻为空

- **WHEN** 执行任一日麻或国标分析且带 `--json`
- **THEN** `lack_suit` 与 `lack_suit_source` MUST 为 `null`
