# Sichuan Scoring Delta

## ADDED Requirements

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

## REMOVED Requirements

### Requirement: 川麻定缺仍是规则必填项

**Reason**: `db131e9` 把定缺列为可枚举参数：省略时三门都枚举，和牌取满足缺一门的一项。
旧 requirement 强制 `LackSuitRequired`，与「可枚举则枚举」的边界冲突。

**Migration**: 省略定缺改为枚举；显式定缺仍优先。`structural.requires_lack_suit` 只作牌局层
元数据保留，分析侧不再读取。`Error::LackSuitRequired` 保留在枚举中以兼容下游匹配，
但分析路径不再产生。

## MODIFIED Requirements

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
