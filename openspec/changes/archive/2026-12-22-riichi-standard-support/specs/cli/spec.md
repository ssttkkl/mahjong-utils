## ADDED Requirements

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
