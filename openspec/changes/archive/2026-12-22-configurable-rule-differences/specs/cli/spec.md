# CLI

## ADDED Requirements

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
`--variant` MUST 过滤 schema；CLI 尚未支持分析的变种 MUST 标明 `engine_available: false`。
`rules` MUST NOT 执行和牌分析或返回牌局结果。

#### Scenario: 列出日麻选项

- **WHEN** 执行 `mahjong rules --variant riichi --json`
- **THEN** `data.presets` MUST 含 `riichi-standard`，`data.options` MUST 含 `riichi.round_up_mangan`

#### Scenario: MCR schema 与可用性

- **WHEN** 执行 `mahjong rules --variant mcr --json`
- **THEN** `engine_available` MUST 为 `false`，`structural.min_fan` MUST 标记为可用，
  `mcr.flower_value` 等未接线选项 MUST 标记为不可用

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
