# Proposal: configurable-rule-differences

## Why

当前规则差异散落在多个类型和硬编码默认值中：

- `Variant` 固定了牌集、和牌形态、是否可吃、是否定缺、七对四张同牌等结构差异；
- 日麻差异在 `WinningHandOptions` 和 `ExtraPatterns` 中；
- 川麻差异在 `SichuanRules` / `SichuanFans` 的字段和默认值中，杠分、封顶、自摸方式无法统一配置；
- 国标已有部分番种和 `minimum_fan` 字段，但花牌、无番和、可选杠番尚未接入计分；
- CLI 只能通过固定参数调整少数日麻选项，无法加载同一套规则配置。

用户的目标不是“再实现一套完整地方麻将”，而是让**同一变种内部的细微规则差异**可以用同一套数据配置表达。
先覆盖日麻、川麻、国标三个变种；完整牌局流程、川麻血战结算和任意新番型不在本 change。

## What Changes

- 新增 **`rule-config`** 能力：
  - `RuleConfig` 组合 `Variant`（结构）与变种计分配置；
  - `RuleOptionSpec` 描述每个可配置项的 key、类型、默认值、范围和说明；
  - `RuleConfigPatch` 以稳定的点分 key 覆盖配置；
  - preset、导出/导入、错误类型和确定性规则；
  - 配置只改变声明字段，不按变种名写算法分支。
- 新增 **`riichi-config`** 能力：
  - 把现有 `WinningHandOptions` 的 8 个开关和日麻结构选项纳入统一配置；
  - 覆盖食断、切上满贯、累计/多倍/复合役满、连风雀头、青天井、无役和牌。
- 新增 **`sichuan-config`** 能力：
  - 把 `SichuanRules` 的底分、封顶、自摸加番、根和 11 个番值纳入统一配置；
  - 增加直杠/补杠/暗杠倍率、七对四张同牌、起和番、是否可吃等结构/计分选项；
  - 只做配置和现有单局计分，不实现血战结算流程。
- 新增 **`mcr-config`** 能力：
  - 定义国标起和番、花牌分值、无番和、可选杠番等配置契约；
  - `structural.min_fan` 立即接入现有 `McrEngine`；其余选项在 `mcr-complete-support`
    补上花牌与无番和计分前标记为不可用，覆盖时返回 `UnsupportedOption`。
- CLI：
  - 所有分析命令接受 `--rule-preset <name>` 和 `--rules <path>`；
  - 新增 `rules` 命令，列出 preset、选项 schema 和有效配置；
  - 成功 JSON 增加 additive 的 `rule_config` 标识与有效配置摘要。
- `rules-variant` 明确：`Variant` 仍负责结构，`RuleConfig` 负责变种内的可调差异。

## Capabilities

### New Capabilities

- `rule-config`：统一配置模型、schema、preset、覆盖和校验。
- `riichi-config`：日麻细微规则差异的选项表。
- `sichuan-config`：川麻细微规则差异的选项表。
- `mcr-config`：国标细微规则差异的选项表（起和番先接线，其余标记不可用）。

### Modified Capabilities

- `cli`：新增规则配置参数、`rules` 命令和配置回显。
- `rules-variant`：结构描述与可配置计分差异的边界。

## Impact

- 受影响 crate：`mahjong-variants`、`mahjong-cli`；`mahjong-core` 只增加通用配置值/错误类型，不读取变种名称。
- 公开 Rust API：
  - 新增 `RuleConfig`、`RuleOptionSpec`、`RuleConfigPatch`、`ConfigValue`、`ConfigError`；
  - 日麻/川麻/国标各有一个 typed rules 结构，现有结构保留；
  - `winning_hand_with_variant` / `hand_efficiency` / `meld_efficiency` 接受 `RuleConfig` 或从 `Variant + config` 组合。
- CLI：
  - `--rule-preset`、`--rules` 为增量参数；
  - `rules` 为新增命令；
  - 旧参数、JSON 字段、退出码保持。
- 依赖：
  - `structural.min_fan` 现在即可接入 `McrEngine`；
  - 花牌、无番和、可选杠番配置依赖 `mcr-complete-support` 补齐计分上下文；
  - 本 change 不实现完整川麻血战结算，相关需求另开 change。

## Non-Goals

- 不实现新的麻将变种、任意牌集、任意脚本或第三方番型插件。
- 不实现川麻血战/血流结算、查花猪、查大叫、退税、呼叫转移。
- 不实现国标 81 番种本身；只定义国标可配置项的契约。
- 不改变日麻/川麻的默认数值；默认 preset 必须复现现有行为。
- 不做发布、版本号 bump、tag 或外部写入。

## Compatibility and Migration

- `WinningHandOptions`、`SichuanRules`、`SichuanFans` 保留；新增 `RuleConfig` 作为统一入口。
- 旧构造方式继续可用；默认 `RuleConfig` 必须与旧默认值逐项相等。
- CLI 旧参数继续有效；`--rule-preset`/`--rules` 未给出时行为不变。
- 新增 JSON 字段为 additive；旧消费方可忽略。
- 若 MCR 选项尚未接线，覆盖 MUST 返回 `UnsupportedOption`，不得返回伪番数或静默忽略。

## 推进顺序

1. **先定义配置契约与选项矩阵**：`rule-config` + 三份选项表；不接线业务逻辑。
2. **日麻适配**：日麻最成熟，先接 `RiichiConfig`，在库层验证默认值不变、八个选项生效。
3. **川麻适配**：接 `SichuanConfig`，覆盖单局番值、封顶、自摸、根、杠分和结构选项；不做血战结算。
4. **CLI 与 `rules` 命令**：接 `--rule-preset`、`--rules`、schema 查询和配置回显；此时日麻/川麻已可用。
5. **国标适配**：接 `McrConfig` 的 `structural.min_fan`；花牌、无番和、可选杠番在
   `mcr-complete-support` 落地前标记不可用并返回 `UnsupportedOption`。
6. **回归、文档和归档**：默认行为对拍、属性测试、术语表和 README。

## Verification

- `cargo test --workspace`
- `cargo fmt --all --check`
- `cargo clippy --all-targets -- -D warnings`
- `openspec validate --all --strict`
- `openspec doctor`
- `git diff --check`
- 默认 preset 与现有日麻/川麻测试逐项对拍；MCR 覆盖未实现选项时验证 `UnsupportedOption`。
- 配置 schema 每个选项至少有一个生效测试和一个非法值测试。

## Assumptions

- 只配置**已知变种内**的规则差异，不通过配置文件新增牌集、番型集合或和牌形态。
- 日麻、川麻默认值完全保留；MCR 默认值以 `mcr-complete-support` 的正式口径为准。
- 配置文件使用 JSON；库层不引入 serde，CLI 负责解析和错误映射。
- 本 change 只做配置框架和现有单局能力接线，不承担完整地方牌局流程。
