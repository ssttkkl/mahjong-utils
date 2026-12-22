# CLI Delta

## ADDED Requirements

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
