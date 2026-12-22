# Proposal: hand-analysis-boundary-fixes

## Why

`docs/README.md` 的「分析边界」与「缺参处理」要求：手牌分析只能使用手牌本身、规则配置，或调用方显式给出的牌局状态；
缺失参数按「忽略」处理，不推断、不阻断，但输出必须说明局限。当前实现有 6 处把缺失输入当成默认事实，
或把需要外部信息的结果当确定值输出，且没有把缺失项告诉调用方：

- 日麻缺自风/场风时，风牌役与风雀头符按「不匹配」计算，却不说明这一点。
- 国标缺自风/场风时，圈风刻/门风刻按「不存在」计算，却不说明 7 番可能因此翻转。
- `WinningHand` 与 CLI JSON 不回显宝牌数、风、额外役、国标局面标志、定缺。
- 川麻/国标低层引擎静默忽略不适用的 `ScoreContext` 字段。
- 川麻 `WinPayment.total` 在自摸时是每家支付，但注释写「应付总额」。
- 进张张数只扣自家已用牌，字段名没有说明这是「自家视角上限」。

本 change 只修这些边界语义，不新增牌局流程。

## What Changes

- **结果形态（additive limitations）**：
  - `WinningHand` 增加 `inputs` 与 `limitations` 两个 additive 字段。
  - `inputs` 回显 `bonus_tiles`、`seat_wind`、`round_wind`、`extra_patterns`、`mcr_context`、`lack_suit`。
  - `limitations` 列出缺失项与影响：每项含 `input`（`seat_wind` / `round_wind`）与可读 `effect`。
  - 旧字段名与语义保持不变；不改为 4×4 风枚举入口，不把风改为必填。
- **缺参按忽略处理且说明**：
  - 缺风仍按「不匹配」计算，番数、符数、点数与旧实现完全一致。
  - 日麻缺风时仍可返回 `NoYaku`，国标仍可返回 `BelowMinimumFan`；两者必须与局限说明同时出现。
  - CLI 在已知缺参时补提示：文本追加「局限」段，错误文本追加同样说明；JSON 增加 `limitations` 字段，
    `error.kind` 与退出码不变。
  - 只有和牌形里实际出现风牌、且对应风未给出时才列出风局限；无风手牌不列。
- **输入回显**：CLI JSON 增加 `data.inputs` 与 `data.limitations`；失败 JSON 增加 `error.limitations`。
- **低层引擎拒绝不适用输入**（不适用 ≠ 缺失）：
  - `SichuanEngine::score` 拒绝 `bonus_tiles > 0` 或 `seat_wind` / `round_wind` 非空。
  - `McrEngine::score` 拒绝 `bonus_tiles > 0`。
- **支付字段**：`WinPayment` 增加 `payer_count` 与 `total_received`；
  `total` 保留旧语义并补清楚注释。
- **进张口径**：`EfficiencyInfo` 与 CLI JSON 标注 `advance_count` 是自家视角上限，
  不扣牌河与对手副露。
- **宝牌数**：增加 `MAX_BONUS_TILES` 上限校验；赤五不自动换算，文档写明调用方负责加总。
- **规则必填项不降级**：川麻定缺是否必填仍由 `structural.requires_lack_suit` 决定，
  必填时缺失仍返回 `LackSuitRequired`，不当作可忽略项。

## Capabilities

### Modified Capabilities

- `hora-scoring`：输入回显、局限说明、缺风仍按不匹配计算。
- `mcr-scoring`：局限说明、起和判定保留、低层引擎拒绝宝牌。
- `sichuan-scoring`：低层引擎拒绝风/宝牌、支付字段语义。
- `cli`：`inputs` / `limitations` / `advance_count_scope` additive 字段与文本「局限」段。
- `shanten-analysis`：进张张数口径。

## Impact

- 公开 API：`WinningHand`、`WinningHandArgs`、`WinPayment`、`EfficiencyInfo` 增加字段；
  旧构造与旧字段保留。用结构体字面量构造 `WinningHand` / `WinPayment` 的下游代码会编译失败，
  需要补新字段。`Error` 新增 `TooManyBonusTiles` 变体；`Error` 未标记 `#[non_exhaustive]`，
  下游 `match` 需补分支。本仓内已逐处迁移。
- CLI：成功 JSON additive 字段；失败 JSON 增加 `error.limitations`；旧字段不改名；文本追加局限提示。
- 不改变日麻/国标/川麻的番值、符数、点数或默认结果；只改变缺失输入时的说明与不适用输入的拒绝。
- 不做牌局状态、宝牌指示牌、结算或风枚举入口。

## Non-Goals

- 不实现 4×4 风组合枚举入口；采用 additive `limitations` 方案。
- 不实现宝牌指示牌、里宝、赤宝、杠宝自动换算。
- 不实现振听、立直宣言、流局、包牌、多家和、血战结算。
- 不改变 `total` 旧字段含义；只补 `total_received` 与 `payer_count`。
- 不把缺风升级为硬错误，也不为了缺风放宽既有 `NoYaku` / `BelowMinimumFan`。

## Verification

- `winning-hand 111z234m567p789s22m --winning-tile 2m --lang zh` 仍返回无役结论，
  同时给出「未提供自风与场风，自风/场风役与连风雀头符未计」的说明。
- `winning-hand 111z222z345m678p99s --winning-tile 9s --variant mcr --lang zh` 保留 7 番与未达起和，
  同时说明可能因圈风刻/门风刻少 4 番而翻转。
- 同上两条加 `--json` 时都有 `limitations` 说明字段。
- 风齐全时旧牌例回归不变；无风手牌不产生局限项。
- 川麻/国标低层引擎对不适用输入返回明确错误。
- `cargo test --workspace`、`cargo fmt --all --check`、`cargo clippy --all-targets -- -D warnings`、
  `openspec validate --all --strict`、`openspec doctor`、`git diff --check` 全绿。
