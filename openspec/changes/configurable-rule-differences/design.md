# Design: configurable-rule-differences

## 1. Context

当前实现的规则差异分为三层，但入口不统一：

- `Variant`：牌集、手牌张数、和牌形态、是否可吃、是否定缺、七对四张同牌、起和番；
- 日麻 `WinningHandOptions`：食断、连风雀头、切上满贯、累计/多倍/复合役满、青天井、无役和牌；
- 川麻 `SichuanRules` / `SichuanFans`：底分、封顶、自摸加番、根、11 个番值和杠分；
- 国标 `McrEngine`：起和番已存在，花牌分值、无番和、可选杠番等尚未配置化；
- CLI 只暴露少量日麻开关，没有通用配置文件和 schema 查询。

这些差异多数是“同一变种内部的细微口径”，例如日麻是否食断、川麻封顶几番、国标几番起和。
本 change 为这些差异建立统一配置层，不新增变种，不实现完整牌局流程。

## 2. Goals / Non-Goals

**Goals**

- 用一个 `RuleConfig` 表达“变种 + 结构差异 + 计分差异”。
- 每个可配置项有稳定 key、类型、默认值、范围、说明和所属变种。
- 默认 preset 逐项复现现有行为。
- 支持 preset + 点分 key 覆盖；CLI 可读取版本化 JSON。
- 配置只改变声明的字段，不按变种名称写算法分支。
- 先接日麻、川麻，再以现有 `McrEngine` 的起和番接国标；花牌等选项随 MCR 引擎补齐。

**Non-Goals**

- 不新增牌集、和牌形态、番型集合或任意脚本。
- 不实现川麻血战结算、查花猪、查大叫、退税、呼叫转移；另开 change。
- 不实现国标 81 番种本身；本 change 只定义国标配置契约。
- 不实现完整牌局流程、发牌、摸打、AI、网络、持久化。
- 不改变日麻/川麻默认数值；MCR 默认以 `mcr-complete-support` 为准。
- 不引入第三方依赖到 `mahjong-core` / `mahjong-variants`。

## 3. 总体模型

```rust
pub struct RuleConfig {
    pub id: String,              // preset 名或 "custom"
    pub variant: Variant,        // 结构事实源
    pub engine: EngineConfig,    // 变种计分差异
}

pub enum EngineConfig {
    Riichi(RiichiConfig),
    Sichuan(SichuanConfig),
    Mcr(McrConfig),
}
```

`Variant` 仍由 `mahjong-core` 定义；`RuleConfig` / `EngineConfig` 在 `mahjong-variants` 定义。
`RuleConfig` 不实现 serde；CLI 使用 `serde_json` 映射到 `RuleConfigPatch`。

`RuleConfig` 的职责边界：

- `Variant` 决定“能不能和、用什么牌、什么和牌形态、是否可吃、是否必须定缺”；
- `EngineConfig` 决定“命中什么番、番值多少、封顶/自摸/杠分如何算”；
- 两者 MUST 匹配；例如 `Variant::sichuan()` 不能搭配 `RiichiConfig`。

## 4. 配置值与 schema

### 4.1 值类型

```rust
pub enum ConfigValue {
    Bool(bool),
    Int(i64),
    Text(String),
}

pub enum OptionKind {
    Bool,
    Int { min: i64, max: i64 },
    Enum(&'static [&'static str]),
}

pub struct RuleOptionSpec {
    pub key: &'static str,
    pub kind: OptionKind,
    pub default: ConfigValue,
    pub description: &'static str,
    pub available: bool,
}
```

- `Int` 覆盖番值、底分、封顶、倍率、起和番；
- `Bool` 覆盖开关；
- `Text` 只用于枚举型选项，值必须在 `OptionKind::Enum` 列表中；
- 所有 key 使用稳定的点分命名：`structural.*`、`riichi.*`、`sichuan.*`、`mcr.*`。

### 4.2 覆盖与导出

```rust
pub struct RuleConfigPatch {
    pub preset: Option<String>,
    pub overrides: BTreeMap<String, ConfigValue>,
}

impl RuleConfig {
    pub fn by_preset(name: &str) -> Result<RuleConfig, ConfigError>;
    pub fn apply(&mut self, patch: &RuleConfigPatch) -> Result<(), ConfigError>;
    pub fn validate(&self) -> Result<(), ConfigError>;
    pub fn specs(&self) -> &'static [RuleOptionSpec];
    pub fn effective(&self) -> BTreeMap<String, ConfigValue>;
}
```

- `apply` 先按 `preset` 取默认，再按 key 覆盖；
- 未给出的 key 保持默认；
- 未知 key、类型不匹配、越界、枚举值非法 MUST 返回带 key 的 `ConfigError`；
- `effective` 的输出顺序 MUST 按 key 排序，便于 CLI/测试。

### 4.3 错误模型

```rust
pub struct ConfigError {
    pub key: String,
    pub kind: ConfigErrorKind,
    pub message: String,
}

pub enum ConfigErrorKind {
    UnknownPreset,
    UnknownKey,
    TypeMismatch,
    OutOfRange,
    InvalidEnum,
    IncompatibleVariant,
    UnsupportedOption,
}
```

错误信息 MUST 指明 key 或 preset；CLI 以 `usage` 退出码 2 输出，不返回部分结果。

## 5. 结构选项

结构选项修改 `Variant` 的克隆，不改牌集和形态集合：

| key | 适用变种 | 类型 | 默认 | 说明 |
| --- | --- | --- | --- | --- |
| `structural.min_fan` | 三国标/日麻/川麻 | Int 0..=u16::MAX | 日麻 0、川麻 0、国标 8 | 起和番 |
| `structural.allows_chi` | 全部 | Bool | 日麻 true、川麻 false、国标 true | 是否允许吃 |
| `structural.requires_lack_suit` | 全部 | Bool | 川麻 true、其余 false | 是否必须定缺 |
| `structural.seven_pairs_allows_quad` | 全部 | Bool | 日麻 false、川麻/国标 true | 七对四张同牌口径 |

约束：

- `structural.*` 不得修改 `catalog`、`hand_size`、`forms`、`max_melds`；
- `requires_lack_suit = true` 时，`supports_lack_suit` 必须为 true；
- 修改结构选项后 MUST 重新校验 `RuleConfig`，不能把不一致的配置传给分析入口；
- `Variant.name` 保持 preset 名，自定义配置的 `RuleConfig.id` 可为 `custom`。

## 6. 日麻配置

`RiichiConfig` 直接承载现有 `WinningHandOptions`：

| key | 类型 | 默认 | 对应字段 |
| --- | --- | --- | --- |
| `riichi.unlimited_points` | Bool | false | `unlimited_points` |
| `riichi.allow_open_all_simples` | Bool | true | `allow_open_all_simples` |
| `riichi.double_wind_pair_four_fu` | Bool | true | `double_wind_pair_four_fu` |
| `riichi.round_up_mangan` | Bool | false | `round_up_mangan` |
| `riichi.counted_limit` | Bool | true | `counted_limit` |
| `riichi.multiple_limits` | Bool | true | `multiple_limits` |
| `riichi.compound_limits` | Bool | true | `compound_limits` |
| `riichi.allow_no_yaku` | Bool | false | `allow_no_yaku` |

必须补一个“默认对拍”测试：`RiichiConfig::default().to_options()` 与
`WinningHandOptions::DEFAULT` 逐字段相等。

日麻结构选项仍由 `structural.*` 控制，例如 `seven_pairs_allows_quad = false`。
本 change 不新增日麻番种、宝牌指示牌或里宝。

## 7. 川麻配置

`SichuanConfig` 由现有 `SichuanRules` 扩展：

| key | 类型 | 默认 | 说明 |
| --- | --- | --- | --- |
| `sichuan.base` | Int 1..=u32::MAX | 1 | 底分 |
| `sichuan.cap` | Int 0..=u8::MAX | 0 | 封顶番数，0 不封顶 |
| `sichuan.self_draw_fan` | Int 0..=u8::MAX | 1 | 自摸加番 |
| `sichuan.gen_fan` | Int 0..=u8::MAX | 1 | 每根加番 |
| `sichuan.fans.ping_hu` | Int 0..=u8::MAX | 1 | 平胡 |
| `sichuan.fans.dui_dui_hu` | Int | 1 | 对对胡 |
| `sichuan.fans.qing_yi_se` | Int | 4 | 清一色 |
| `sichuan.fans.qi_dui` | Int | 4 | 七对 |
| `sichuan.fans.long_qi_dui` | Int | 8 | 龙七对 |
| `sichuan.fans.qing_dui` | Int | 8 | 清对 |
| `sichuan.fans.jiang_dui` | Int | 8 | 将对 |
| `sichuan.fans.yao_jiu` | Int | 8 | 幺九 |
| `sichuan.fans.dai_yao_jiu` | Int | 4 | 带幺九 |
| `sichuan.fans.jin_gou_diao` | Int | 4 | 金钩钓 |
| `sichuan.fans.shi_ba_luo_han` | Int | 16 | 十八罗汉 |
| `sichuan.kong.direct` | Int 0..=u32::MAX | 3 | 直杠倍率 |
| `sichuan.kong.added` | Int | 2 | 补杠每家倍率 |
| `sichuan.kong.concealed` | Int | 2 | 暗杠每家倍率 |
| `sichuan.kong.enabled` | Bool | true | 是否计杠分 |

不进入本 change 的川麻结算项：花猪倍率、查大叫、退税、呼叫转移、血战/血流模式。
这些将来作为 `SichuanSettlementRules` 配置，放在独立 change。

川麻结构选项通过 `structural.*` 控制，尤其 `requires_lack_suit`、
`allows_chi` 和 `seven_pairs_allows_quad`。修改这些值只改变对应规则，不改变牌集。

## 8. 国标配置

`McrConfig` 先定义契约。`structural.min_fan` 现在即可接入 `McrEngine::minimum_fan`；
其余选项在 `mcr-complete-support` 补上计分上下文后才能生效：

| key | 类型 | 默认 | 当前可用 | 说明 |
| --- | --- | --- | --- | --- |
| `structural.min_fan` | Int | 8 | 是 | 起和番，现有 `McrEngine` 已持有该字段 |
| `mcr.flower_value` | Int 0..=u16::MAX | 1 | 否 | 每张花牌番值；现有 MCR 计分未读花牌 |
| `mcr.no_fan_hand_value` | Int 0..=u16::MAX | 8 | 否 | 无番和番值；现有回退写死为 8 |
| `mcr.one_open_one_concealed_kong_five_fan` | Bool | false | 否 | 可选地方口径，番表尚无对应项 |

未实现选项 MUST 在 schema 中标记为不可用；覆盖它们 MUST 返回 `UnsupportedOption`，
MUST NOT 接受后静默忽略。默认 `mcr-official` preset 可以加载并给出 `structural.min_fan = 8`，
但 CLI 分析命令仍沿用 `mcr-complete-support` 的 MCR 支持矩阵。
`mcr` 的番种表、互斥和计分仍由 `mcr-complete-support` 定义，本 change 只定义这些数值/开关如何被覆盖。

## 9. Preset 与 JSON

### 9.1 内置 preset

- `riichi-standard`：日麻现有默认值；
- `sichuan-chengdu`：川麻现有默认值；
- `mcr-official`：MCR 正式口径；起和番可用，花牌/无番和/可选杠番标记不可用。

`RuleConfig::by_preset` 的名称大小写不敏感；未知名称返回 `UnknownPreset`。
`RuleConfig::variant()` 返回当前结构描述；`RuleConfig::id` 为 preset 名或 `custom`。

### 9.2 JSON 文件

```json
{
  "version": 1,
  "preset": "sichuan-chengdu",
  "overrides": {
    "structural.min_fan": 0,
    "sichuan.cap": 4,
    "sichuan.fans.qing_yi_se": 4,
    "sichuan.kong.direct": 2
  }
}
```

- `version` MUST 为 1；
- `preset` 可省略，省略时以 `--variant` 对应默认 preset 为基线；
- `overrides` 的 key 必须属于当前变种；
- 未给出的 key 使用 preset；
- CLI 输出回显 `preset`、`variant` 和实际覆盖的 key 列表。

### 9.3 优先级

1. 内置 preset；
2. `--rules` 文件中的 `preset`；
3. `--rules` 文件中的 `overrides`；
4. CLI 显式单选项参数（仅日麻现有参数保留）。

显式 CLI 参数优先于配置文件，但冲突时 MUST 以可解释的错误拒绝，而不是静默覆盖。
例如 `--round-up-mangan` 与文件中的 `riichi.round_up_mangan = false` 同时出现时，
CLI 参数优先并在输出中回显最终值；如果实现选择“冲突拒绝”，必须有测试固定。

## 10. CLI

### 10.1 参数

- 全局 `--rule-preset <name>` 与 `--rules <path>`；
- `--variant` 仍保留；preset 与 variant 不匹配时退出 2；
- 所有分析命令（`hand-efficiency`、`meld-efficiency`、`winning-hand`）接受配置；
- `score` 仍只接受日麻番符查询，不接受川麻/MCR 配置；
- 新增 `rules` 命令：

```shell
mahjong rules --json
mahjong rules --variant riichi --json
```

输出 preset 列表、当前变种的选项 schema、默认值和说明。

### 10.2 输出

成功 JSON 增加 additive 字段：

```json
{
  "command": "hand-efficiency",
  "variant": "sichuan",
  "ok": true,
  "rule_config": {
    "preset": "sichuan-chengdu",
    "id": "custom",
    "overrides": ["sichuan.cap"]
  },
  "data": {}
}
```

旧字段保持不变；未给 `--rules`/`--rule-preset` 时不要求新增字段，若实现总是输出 `rule_config`，
其值必须为默认 preset 且不得改变旧字段。

## 11. 兼容与迁移

| 变更 | 迁移 |
| --- | --- |
| 新增 `RuleConfig` / `ConfigValue` / `ConfigError` | additive；旧入口保留 |
| `SichuanRules` 增加杠分/结构配置 | 旧字段保留，新增字段有 Default |
| `McrEngine.minimum_fan` 改为读 `structural.min_fan` | 接线时默认 8 不变；其余 MCR 选项留待 `mcr-complete-support` |
| 日麻 `WinningHandOptions` 保留 | `RiichiConfig` 只做映射 |
| CLI 新增 `--rule-preset`/`--rules`/`rules` | 旧参数和输出不变 |
| 旧 JSON 消费方 | 新字段 additive，可忽略 |

crate 仍为未发布 `0.1.0`；本 change 不 bump 版本、不发布。

## 12. 测试策略

- schema：每个选项 key 唯一、类型/默认值/范围正确、每个变种都有覆盖；
- 默认对拍：三个 preset 的 `effective()` 与现有硬编码默认值逐项相等；
- 覆盖：单个 key、多个 key、未知 key、类型错误、越界、枚举非法、变种不匹配；
- 生效：日麻每个开关至少一个牌例；川麻每个番值/封顶/自摸/根/杠分至少一个数值对拍；
  MCR 在引擎落地后对拍；
- 正交性：修改 `riichi.*` 不影响川麻/MCR，修改 `structural.*` 只改变声明结构；
- CLI：`rules` schema、`--rules` 往返、优先级、退出码、旧日麻命令回归；
- 属性测试：随机合法 patch 后 `validate` 与 `effective` 确定、无 panic；
- 不引入性能门禁；配置解析是冷路径。

## 13. 风险

| 风险 | 处理 |
| --- | --- |
| 选项过多导致 API 膨胀 | 只纳入已有或即将落地的真实差异；按变种分组 |
| `Variant` 结构覆盖引入非法组合 | `RuleConfig::validate` + 选项依赖校验 |
| 默认值对拍遗漏 | preset `effective()` 与旧默认逐字段测试 |
| CLI 参数与配置冲突 | 明确优先级；输出最终值；测试冲突 |
| MCR 选项尚未接线 | `structural.min_fan` 立即接线；其余标记 `availability = false`，覆盖返回 `UnsupportedOption` |
| 配置键成为新契约 | 稳定 key、版本化 JSON、文档和测试固定 |

## 14. 推进顺序

1. **配置契约**：`ConfigValue` / `RuleOptionSpec` / `RuleConfigPatch` / `ConfigError`、preset 骨架。
2. **日麻适配**：`RiichiConfig` 映射现有 8 个开关；默认对拍；库层选项生效。
3. **川麻适配**：`SichuanConfig` 映射 `SichuanRules`/`SichuanFans`，补杠分和结构选项；单局对拍。
4. **CLI 与 `rules`**：`--rule-preset`/`--rules`、schema 查询、输出回显。
5. **国标适配**：接 `McrConfig` 的 `structural.min_fan`；花牌、无番和、可选杠番标记不可用，
   等 `mcr-complete-support` 落地后再接线。
6. **回归与文档**：全量测试、术语表、README、独立复核、归档。

日麻先行的原因：现有选项最多、测试最完整，最适合验证配置层不改变默认行为。
川麻其次：现有 `SichuanRules` 已接近目标，只差 schema 和几项扩展。
国标最后：计分引擎尚不完整，先把可接线的起和番接上，其余等番种补齐。

## 15. 待确认

- 国标是否默认采用 8 番起和、花牌 1 番、无番和 8 番？本设计按正式口径。
- 川麻默认是否保留“不封顶”（`cap = 0`）？本设计保留现有行为。
- 是否需要把“七对四张同牌”暴露为结构配置？本设计暴露，但默认严格按现有变种值。
- 是否需要 `rules` 命令输出全部有效值？本设计默认输出 preset + schema；`--json` 可含有效值。
