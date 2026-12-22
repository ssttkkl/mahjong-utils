# CLI Delta

## MODIFIED Requirements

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

选择 `sichuan` 时，是否必须提供 `--lack-suit m|p|s` MUST 由最终生效的
`RuleConfig.variant().requires_lack_suit` 决定，MUST NOT 只看基础 `Variant::sichuan()`。
`structural.requires_lack_suit = false` 时 MUST 允许省略 `--lack-suit`。
`--lack-suit` 在非川麻模式或 `score` 上 MUST 以退出码 `2` 拒绝。
`--bonus-tiles` 只在日麻 `winning-hand` 中表示宝牌数；在 `mcr` 与 `sichuan` 下 MUST 以退出码 `2` 拒绝。
不支持的「命令 + 模式」组合 MUST 以退出码 `2` 结束，并在 stderr 指明命令与模式，
MUST NOT 静默回退到日麻。

#### Scenario: 川麻向听

- **WHEN** 执行 `mahjong hand-efficiency 123m456m789p11s22p --variant sichuan --lack-suit s`
- **THEN** 结果 MUST 按川麻牌集计算，缺门进张 MUST 被排除，且输出 MUST 标明 `sichuan`

#### Scenario: 川麻关闭定缺

- **WHEN** 使用 `requires_lack_suit = false` 的川麻配置执行 `hand-efficiency` 且不提供 `--lack-suit`
- **THEN** MUST 成功分析，MUST NOT 因缺少定缺声明退出 `2`

#### Scenario: 川麻和牌

- **WHEN** 执行 `mahjong winning-hand 123m456m789m123p11p --winning-tile 1p --variant sichuan --lack-suit s`
- **THEN** 退出码 MUST 为 `0`，输出 MUST 标明 `sichuan`，且 MUST 含川麻番型与总番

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

## ADDED Requirements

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
