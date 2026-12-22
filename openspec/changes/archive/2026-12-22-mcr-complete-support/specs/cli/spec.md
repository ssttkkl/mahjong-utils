## MODIFIED Requirements

### Requirement: 规则模式在 CLI 上显式选择

`--variant` MUST 接受 `riichi`、`sichuan`、`mcr`，大小写不敏感，缺省 MUST 为 `riichi`。
成功输出 MUST 回显实际使用的模式。

支持矩阵：

| 命令 | `riichi` | `sichuan` | `mcr` |
| --- | --- | --- | --- |
| `hand-efficiency` | 是 | 是 | 是 |
| `meld-efficiency` | 是 | 是 | 是 |
| `winning-hand` | 是 | 否 | 是 |
| `score` | 是 | 否 | 否 |

选择 `sichuan` 时 MUST 提供 `--lack-suit m|p|s`；未提供 MUST 以退出码 `2` 拒绝。
`--lack-suit` 在非川麻模式或 `winning-hand` / `score` 上 MUST 以退出码 `2` 拒绝。
`--bonus-tiles` 只在日麻 `winning-hand` 中表示宝牌数；在 `mcr` 下 MUST 以退出码 `2` 拒绝，
并提示花牌直接写在 `<tiles>` 中。
不支持的「命令 + 模式」组合 MUST 以退出码 `2` 结束，并在 stderr 指明命令与模式，
MUST NOT 静默回退到日麻。

#### Scenario: 川麻向听

- **WHEN** 执行 `mahjong hand-efficiency 123m456m789p11s22p --variant sichuan --lack-suit s`
- **THEN** 结果 MUST 按川麻牌集计算，缺门进张 MUST 被排除，且输出 MUST 标明 `sichuan`

#### Scenario: 国标和牌

- **WHEN** 执行 `mahjong winning-hand 147m258p369s234m55m --winning-tile 5m --variant mcr`
- **THEN** 退出码 MUST 为 `0`，输出 MUST 标明 `mcr`，且 MUST 含组合龙与平和

#### Scenario: 国标拒绝宝牌参数

- **WHEN** 执行 `mahjong winning-hand 123m456p789s11z55z --winning-tile 5z --variant mcr --bonus-tiles 2`
- **THEN** 退出码 MUST 为 `2`，stderr MUST 说明花牌写在 `<tiles>`，不得把 2 当宝牌计入

#### Scenario: 国标拒绝点数查询

- **WHEN** 执行 `mahjong score 8 30 --variant mcr`
- **THEN** 退出码 MUST 为 `2`，stderr MUST 说明 `score` 不支持 `mcr`

#### Scenario: 和牌命令拒绝川麻模式

- **WHEN** 执行 `mahjong winning-hand 123m456p789s1122z --variant sichuan`
- **THEN** 退出码 MUST 为 `2`，stderr MUST 说明该命令不支持 `sichuan`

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

## ADDED Requirements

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
