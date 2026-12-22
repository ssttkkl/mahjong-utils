# Tasks: hand-analysis-boundary-fixes

> 边界口径以 `bc105b9` 的 `docs/README.md`「分析边界 / 缺参处理」为准：
> 缺失参数按「忽略」处理，不推断、不阻断，结果与错误都必须说明局限；
> 不适用输入仍拒绝。原「缺风不返回 `NoYaku` / `BelowMinimumFan`」的要求已删除。

## 1. 思考

- [x] 1.1 阅读 `docs/README.md` 的「分析边界」「缺参处理」、`AGENTS.md`、`openspec/project-context.md`、
  `hora-scoring`、`mcr-scoring`、`sichuan-scoring`、`cli`、`shanten-analysis`
- [x] 1.2 复现 P0-1：`winning-hand 111z234m567p789s22m --winning-tile 2m --lang zh` 退出码 2，
  仅输出「无役不能和牌」，未说明缺自风/场风
- [x] 1.3 复现 P0-2：`winning-hand 111z222z345m678p99s --winning-tile 9s --variant mcr --lang zh`
  保留 7 番与未达起和（CLI 走分析接口），但没有说明缺风可能少计圈风刻/门风刻；
  库便捷入口 `winning_hand_with_variant` 返回 `BelowMinimumFan`
- [x] 1.4 记录现状：`WinningHand` 11 字段、`WinningHandArgs` 11 字段、`WinPayment` 3 字段、
  `EfficiencyInfo` 16 字段；`WinningHand` 结构体字面量仅 `winning_hand.rs` 1 处，
  `WinPayment` 字面量仅 `sichuan.rs::payment` 2 处
- [x] 1.5 确认采用 additive `inputs` + `limitations`，不新增 4×4 风枚举入口，不把风改为必填
- [x] 1.6 按 `bc105b9` 更新 `proposal.md`、`design.md` 与本文件：删除「缺风不返回否定结论」，
  改为「保留结论/错误 + 说明局限」

## 2. 计划

- [x] 2.1 写 `UnresolvedInput`、`AnalysisLimitation`、`WinningHandInputs`
- [x] 2.2 定义 JSON 字段名：`data.inputs`、`data.limitations`、`error.limitations`；
  `limitations[]` 为 `{ input, effect }`
- [x] 2.3 定义缺风口径：仍按「不匹配」计算，`NoYaku` / `BelowMinimumFan` 保留，必须与说明同时出现
- [x] 2.4 定义低层引擎拒绝输入的错误文案
- [x] 2.5 定义 `WinPayment` 新字段和旧 `total` 语义
- [x] 2.6 定义 `advance_count_scope` 与 `MAX_BONUS_TILES`
- [x] 2.7 检查每个 requirement 都有可执行场景与对应测试
- [x] 2.8 记录既有测试的输入补全：三个无役回归补自风/场风（仍断言 `NoYaku`）；
  `option_without_counted_limit_caps_at_sanbaiman` 的 `bonus_tiles` 由 `114_514` 改为 `64`，
  断言 `12_000` 不变（`design.md` §9）

## 3. 构建：结果与输入回显

- [x] 3.1.1 先写失败测试：日麻缺风仍返回 `NoYaku`，同时 `args.limitations()` 列出缺自风/场风
- [x] 3.1.2 先写失败测试：国标缺风仍返回 `BelowMinimumFan`；分析接口保留 7 番并列出局限
- [x] 3.1.3 给 `WinningHand` 增加 `inputs` 与 `limitations`
- [x] 3.1.4 在日麻/国标/川麻分析路径填充 `inputs`
- [x] 3.1.5 扫描和牌形风牌并填充 `limitations`
- [x] 3.1.6 无风手牌不产生局限项；风齐全时不产生局限项
- [x] 3.1.7 风齐全时旧牌例回归不变（补风后仍 `NoYaku`）
- [x] 3.1.8 跑 `mahjong-variants` 受影响测试

## 4. 构建：CLI 输出

- [x] 4.1.1 先写失败测试：成功 JSON 含 `data.inputs` 与 `data.limitations`
- [x] 4.1.2 先写失败测试：缺风无役失败 JSON 含 `error.limitations`，`error.kind` 与退出码不变
- [x] 4.1.3 先写失败测试：缺风国标文本含 7 番、未达起和与「局限」说明
- [x] 4.1.4 JSON 增加 `inputs` / `limitations`，旧字段不改名
- [x] 4.1.5 文本追加「局限」段；错误文本同样追加
- [x] 4.1.6 `WinningHand.engine` 注释补 `sichuan`
- [x] 4.1.7 旧 JSON 字段与退出码回归

## 5. 构建：低层引擎校验

- [x] 5.1.1 先写失败测试：`SichuanEngine::score` 拒绝 `bonus_tiles > 0`
- [x] 5.1.2 先写失败测试：`SichuanEngine::score` 拒绝自风/场风
- [x] 5.1.3 先写失败测试：`McrEngine::score` 拒绝 `bonus_tiles > 0`
- [x] 5.1.4 实现拒绝逻辑与稳定错误文案
- [x] 5.1.5 高层入口默认路径不受影响

## 6. 构建：川麻支付字段

- [x] 6.1.1 先写失败测试：荣和 `payer_count=1`、`total_received=total`
- [x] 6.1.2 先写失败测试：自摸 `payer_count=3`、`total_received=total×3`
- [x] 6.1.3 给 `WinPayment` 增加 `payer_count` / `total_received`
- [x] 6.1.4 更新 `payment()` 与文档注释
- [x] 6.1.5 旧 `total` / `from_discarder` / `from_each` 数值不变

## 7. 构建：进张与宝牌

- [x] 7.1.1 给 `advance_count` 补自家视角注释
- [x] 7.1.2 CLI JSON 增加 `advance_count_scope: "self_view"`
- [x] 7.1.3 新增 `MAX_BONUS_TILES = 64`
- [x] 7.1.4 `WinningHandArgs::validate_with` 拒绝超上限
- [x] 7.1.5 补赤五不自动换算的文档说明
- [x] 7.1.6 加边界测试：0、64、65

## 8. 规格与文档

- [x] 8.1 更新 `hora-scoring` delta：`inputs`、`limitations`、缺风仍按不匹配、`NoYaku` 保留
- [x] 8.2 更新 `mcr-scoring` delta：`limitations`、`BelowMinimumFan` 保留、低层拒绝宝牌
- [x] 8.3 更新 `sichuan-scoring` delta：低层拒绝风/宝牌、支付字段
- [x] 8.4 更新 `cli` delta：`inputs` / `limitations` / `error.limitations` / `advance_count_scope`
- [x] 8.5 更新 `shanten-analysis` delta：进张张数口径
- [x] 8.6 更新 `rust/README.md`、根 README、`docs/README.md` 的边界说明
- [x] 8.7 不修改 `docs/riichi.md`、`docs/sichuan.md`、`docs/mcr.md`；需要同步时告知文档维护方

## 9. 审查、测试与归档

- [x] 9.1 规则复核：缺风按不匹配、风牌扫描范围、`NoYaku` / `BelowMinimumFan` 与说明同时出现
- [x] 9.2 工程复核：公共 API、JSON additive、低层错误、支付字段
- [x] 9.3 契约复核：旧字段、旧退出码、旧牌例
- [x] 9.4 `cargo test --workspace`
- [x] 9.5 `cargo fmt --all --check`
- [x] 9.6 `cargo clippy --all-targets -- -D warnings`
- [x] 9.7 `openspec validate --all --strict`
- [x] 9.8 `openspec doctor`
- [x] 9.9 `git diff --check`
- [x] 9.10 记录 `HEAD`、命令、结果、残余风险
- [x] 9.11 全部完成后 `openspec archive hand-analysis-boundary-fixes --yes`
- [x] 9.12 归档后提交并推送

## 10. QA 证据

- 执行时间：2026-12-22T13:55:40Z（UTC），工作树 `HEAD = 13a221e`，基线 `bc105b9`（420 passed）。
- `cd rust && ~/.cargo/bin/cargo test --workspace`：452 passed / 0 failed。
  其中新增 `winning_hand_boundary` 14 条、`engine_input_guard` 7 条、`sichuan_payment` 3 条、
  CLI 新增 8 条；既有 `parity_hora` 40 条、`parity_points` 11 条、`parity_yaku` 27 条、
  `mcr_*` 与 `sichuan_*` 全部通过。
- `~/.cargo/bin/cargo fmt --all --check`：通过（无输出）。
- `~/.cargo/bin/cargo clippy --all-targets -- -D warnings`：退出 0，`Finished dev profile`。
- `openspec validate --all --strict`：12 passed / 0 failed（含 change 与 delta 目标规格）。
- `openspec doctor`：`OpenSpec root: ok`，无 error/warning。
- `git diff --check`：干净。
- 验收牌例（`target/debug/mahjong`）：
  - `winning-hand 111z234m567p789s22m --winning-tile 2m --lang zh`：退出码 2，
    `无役不能和牌`＋「局限」段列出未提供自风/场风、2 番未计、结论可能偏低与国标可能翻转。
  - 同命令 `--json`：`error.kind = "usage"`、`error.limitations` 含 `seat_wind` / `round_wind`。
  - `winning-hand 111z222z345m678p99s --winning-tile 9s --variant mcr --lang zh`：退出码 0，
    7 番、未达起和，附局限段与「最多少计圈风刻、门风刻共 4 番，起和判定可能翻转」。
  - 同命令 `--json`：`data.counted_fan = 7`、`data.minimum_fan_met = false`、
    `data.inputs` 与 `data.limitations` 齐全。
  - 无风无役 `--json`：`error.limitations` 为空数组，旧字段与退出码不变。
  - `--variant sichuan --seat-wind E`：退出码 2，「川麻不使用风牌：--seat-wind / --round-wind 在
    sichuan 下不可用」。
- 既有牌例回归：未放宽断言。三处无役回归显式补南风后仍断言 `NoYaku`；
  `option_without_counted_limit_caps_at_sanbaiman` 的 `bonus_tiles` 由 `114_514` 改为 `64`，
  仍断言 `12_000`（`design.md` §9）。

### 10.1 独立复核处置

复核范围 `bc105b9..5cb2d17`，finding 与处置：

| ID | 级别 | 处置 |
| --- | --- | --- |
| M1 | 中 | **已修**：失败 JSON 无条件输出 `error.limitations`（无缺失项时为空数组），并补 CLI 测试。 |
| M2 | 中 | **已修**：CLI 对 `sichuan` + `--seat-wind`/`--round-wind` 给出专门 usage 文案；README 与 cli delta 写明高层入口和 CLI 同样拒绝。 |
| M3 | 中 | **已修**：`effect` 补「番数与点数可能偏低，国标起和判定可能翻转」，并加断言；JSON 单独可读。 |
| M4 | 中 | **已修**：`hora-scoring` delta 增加「宝牌数上限」requirement 与 0/64/65 场景。 |
| L1 | 低 | **记录口径**：`meld-efficiency` 顶层 `advance_count_scope` 是 cli delta 的显式要求；嵌套 `info` 各自带同一字段，冗余但 additive，保留。 |
| L2 | 低 | **已修文档**：design 改为「段标题与国标总结按 `--lang` 本地化，effect 取库内中文文案」；国标总结只在 mcr 输出。effect 与错误消息、番种名一样保持中文，属于既有约定。 |
| L3 | 低 | **已修**：只在缺少空行时补分隔，MCR 不再出现连续两个空行。 |
| L4 | 低 | **已修**：design 的 `missing_wind_inputs` 改为 `WinningHandArgs::limitations()`。 |
| L5 | 低 | **已修**：测试注明非日麻先报 `TooManyBonusTiles`，并补国标断言；design §8 记录优先级。 |
| L6 | 低 | **记录**：对拍用例注释已写明输入偏离基线、期望值不变；保留低层 114514 覆盖不在本 change 范围。 |
| L7 | 低 | **已修**：sichuan delta 注明 `payment()` 是独立辅助函数，不进入 `score` 结果。 |

### 10.2 残余风险

- `WinningHand` / `WinPayment` 新增字段会让下游结构体字面量编译失败；`Error` 新增
  `TooManyBonusTiles`，未标记 `#[non_exhaustive]`，下游 `match` 需补分支。已在 proposal 声明。
- `limitations.effect` 是中文稳定文案；`--lang en|ja` 的文本标签本地化，但 effect 仍是中文，
  与既有中文错误消息、番种名一致。
- 风局限按「手牌/副露含风牌」判断；和牌形要含风牌，手牌或副露必已有同种风牌，两者等价。
- 宝牌上限 64 是输入保护，不是规则上限；赤五仍需调用方加总。
- `docs/riichi.md`、`docs/sichuan.md`、`docs/mcr.md` 由文档维护方同步，本 change 未改。
