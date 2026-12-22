# Sichuan Scoring Delta

## ADDED Requirements

### Requirement: 定缺省略时按最少花色推断

川麻和牌分析在未给定缺时 MUST 按手牌（含副露）里张数最少的一门花色推断：
统计每门数牌张数，取最少的一门；并列时 MUST 按 `m` < `p` < `s` 顺序取第一个。
花牌与字牌 MUST NOT 参与计数。MUST NOT 枚举并列候选。

结果 MUST 回显生效定缺与来源：`inputs.lack_suit` 与
`inputs.lack_suit_source`（`explicit` / `inferred`）。推断 MUST NOT 写入 `limitations`。
显式给出的定缺 MUST 优先于推断。

和牌形校验 MUST 使用生效定缺：手牌仍含该门时 MUST 拒绝，错误信息 MUST 点明该花色。
`structural.requires_lack_suit` MUST NOT 影响本推断。

#### Scenario: 缺省推断

- **WHEN** 分析 `123m456m789m123p11p`，和牌张 `1p`，未提供定缺
- **THEN** 生效定缺 MUST 为 `s`，来源 MUST 为 `inferred`，且 `limitations` MUST 不含定缺

#### Scenario: 显式优先

- **WHEN** 同一手牌显式给出定缺 `p`
- **THEN** 生效定缺 MUST 为 `p`，来源 MUST 为 `explicit`

#### Scenario: 并列取 m

- **WHEN** 手牌中 `m` 与 `p` 张数相同且都是最少
- **THEN** 推断结果 MUST 为 `m`

#### Scenario: 缺门未清空

- **WHEN** 推断定缺为 `s`，且手牌仍含 `s`
- **THEN** MUST 拒绝和牌，错误信息 MUST 含 `s` 与「定缺未清空」

## REMOVED Requirements

### Requirement: 川麻定缺仍是规则必填项

**Reason**: `8632006` 把定缺列为可枚举参数：省略时按最少花色推断。旧 requirement 强制
`LackSuitRequired`，与「缺参忽略、可枚举则推断」的边界冲突。

**Migration**: 省略定缺改为推断；显式定缺仍优先。`structural.requires_lack_suit` 只作牌局层
元数据保留，分析侧不再读取。`Error::LackSuitRequired` 保留在枚举中以兼容下游匹配，
但分析路径不再产生。

## MODIFIED Requirements

### Requirement: 高层入口与 CLI 一致

`winning_hand_with_variant`、`winning_hand_with_config` 与 CLI `winning-hand --variant sichuan`
MUST 使用同一套 `SichuanEngine` / `SichuanConfig` 计算番型与总番。
结果 MUST 包含 `engine = "sichuan"`、`patterns`、`fan`、`counted_fan`；
`minipoints` 与 `points` MUST 为 `None`。
未给定缺时，库与 CLI MUST 使用同一推断结果（最少的一门，并列按 `m` < `p` < `s`），
并在 `inputs.lack_suit` / `inputs.lack_suit_source` 回显。
CLI JSON MUST 输出 `patterns[].id`、`patterns[].fan`、`fan`、`counted_fan`，
且 `minipoints` / `points` 为 `null`。

#### Scenario: 库与 CLI 对拍

- **WHEN** 同一手牌分别调用 `winning_hand_with_config` 与 CLI `winning-hand --variant sichuan --json`
- **THEN** 番型 id 集合、总番与推断定缺 MUST 相等

#### Scenario: 缺少定缺

- **WHEN** 使用默认 `sichuan-chengdu` 配置且未提供定缺
- **THEN** MUST 成功分析并回显推断花色与来源，MUST NOT 返回 `LackSuitRequired`
