# Proposal: hand-analysis-boundary-fixes

## Why

`docs/README.md` 的「分析边界」要求：手牌分析只能使用手牌本身、规则配置，或调用方显式给出的牌局状态。
当前实现有 6 处把缺失输入当成默认值，或把需要外部信息的结果当确定值输出：

- 日麻缺自风/场风时，风牌役与风雀头符按「不匹配」处理，可能错误返回 `NoYaku`。
- 国标缺自风/场风时，圈风刻/门风刻按「不存在」处理，可能错误判定未达 8 番。
- `WinningHand` 与 CLI JSON 不回显宝牌数、风、额外役、国标局面标志、定缺。
- 川麻/国标低层引擎静默忽略不适用的 `ScoreContext` 字段。
- 川麻 `WinPayment.total` 在自摸时是每家支付，但注释写「应付总额」。
- 进张张数只扣自家已用牌，字段名没有说明这是「自家视角上限」。

本 change 只修这些边界语义，不新增牌局流程。

## What Changes

- **结果形态（采用 additive 方案）**：
  - `WinningHand` 增加 `assumptions` 与 `inputs` 两个 additive 字段。
  - `assumptions.conditional = true` 表示结论依赖未给出的输入；
    `unresolved_inputs` 列出 `seat_wind` / `round_wind`。
  - `inputs` 回显 `bonus_tiles`、`seat_wind`、`round_wind`、`extra_patterns`、
    `mcr_context`、`lack_suit`。
  - 旧字段名与语义保持不变；不改为 4×4 风枚举入口。
- **缺风不再硬否定**：
  - 日麻：手牌含风牌且缺自风/场风时，即使当前命中 0 番，也返回结果并标记条件，
    不返回 `NoYaku`。
  - 国标：手牌含风牌且缺风时，即使当前 `counted_fan < 8`，也保留结果并标记条件，
    不返回 `BelowMinimumFan`。
  - 风齐全时仍按现有规则硬判定。
- **输入回显**：CLI JSON 增加 `data.inputs` 与 `data.assumptions`；文本追加条件提示。
- **低层引擎拒绝不适用输入**：
  - `SichuanEngine::score` 拒绝 `bonus_tiles > 0` 或 `seat_wind` / `round_wind` 非空。
  - `McrEngine::score` 拒绝 `bonus_tiles > 0`。
- **支付字段**：`WinPayment` 增加 `payer_count` 与 `total_received`；
  `total` 保留旧语义并补清楚注释。
- **进张口径**：`EfficiencyInfo` 与 CLI JSON 标注 `advance_count` 是自家视角上限，
  不扣牌河与对手副露。
- **宝牌数**：增加 `MAX_BONUS_TILES` 上限校验；赤五不自动换算，文档写明调用方负责加总。

## Capabilities

### Modified Capabilities

- `hora-scoring`：条件结果、输入回显、缺风不硬否定。
- `mcr-scoring`：缺风不硬否定、低层引擎拒绝宝牌。
- `sichuan-scoring`：低层引擎拒绝风/宝牌、支付字段语义。
- `cli`：`inputs` / `assumptions` / `advance_count_scope` additive 字段。
- `shanten-analysis`：进张张数口径。

## Impact

- 公开 API：`WinningHand`、`WinningHandArgs`、`WinPayment`、`EfficiencyInfo` 增加字段；
  旧构造与旧字段保留。
- CLI：成功 JSON additive 字段；旧字段不改名；文本追加条件提示。
- 不改变日麻/国标/川麻的番值、符数、点数或默认结果；只改变缺失输入时的错误/条件标记。
- 不做牌局状态、宝牌指示牌、结算或风枚举入口。

## Non-Goals

- 不实现 4×4 风组合枚举入口；采用 `assumptions` additive 方案。
- 不实现宝牌指示牌、里宝、赤宝、杠宝自动换算。
- 不实现振听、立直宣言、流局、包牌、多家和、血战结算。
- 不改变 `total` 旧字段含义；只补 `total_received` 与 `payer_count`。

## Verification

- 日麻缺风复现牌例不再返回 `NoYaku`，且 `assumptions.conditional = true`。
- 国标缺风复现牌例保留 7 番，`minimum_fan_met = false` 但 `conditional = true`。
- 风齐全时旧牌例回归不变。
- 川麻/国标低层引擎对不适用输入返回明确错误。
- `cargo test --workspace`、`cargo fmt --all --check`、`cargo clippy --all-targets -- -D warnings`、
  `openspec validate --all --strict`、`openspec doctor`、`git diff --check` 全绿。
