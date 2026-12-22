# Design: hand-analysis-boundary-fixes

## 1. Decision: additive limitations

采用 **additive result + limitations**，不新增 4×4 风枚举入口，也不把风改成必填。

理由：

- 旧调用方只读 `fan` / `points` / `patterns` 时行为不变。
- 缺参数按「忽略」处理：不推断、不补默认结论、不阻断分析；缺风仍按「不匹配」计算，
  番数、符数、点数与旧实现一致。
- 越界点从「把缺失输入当默认值」改为「缺参却不说明」；因此结果必须列出缺失项与影响方向，
  而不是替调用方挑一个风，也不是取消既有否定性结论。

## 2. 结果模型

```rust
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UnresolvedInput {
    SeatWind,
    RoundWind,
}

impl UnresolvedInput {
    /// 稳定标识：`seat_wind` / `round_wind`。
    pub fn as_str(self) -> &'static str { … }
}

/// 一项缺失输入及其对结论的影响。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AnalysisLimitation {
    pub input: UnresolvedInput,
    /// 影响说明；`static` 文案便于 CLI 与 JSON 复用。
    pub effect: &'static str,
}

#[derive(Clone, Debug)]
pub struct WinningHandInputs {
    pub bonus_tiles: u32,
    pub seat_wind: Option<TileKind>,
    pub round_wind: Option<TileKind>,
    pub extra_patterns: ExtraPatterns,
    pub mcr_context: McrContext,
    pub lack_suit: Option<Suit>,
}

pub struct WinningHand {
    // 旧字段
    pub inputs: WinningHandInputs,
    pub limitations: Vec<AnalysisLimitation>,
}
```

`limitations` 的 JSON 形态为对象数组：

```json
"limitations": [
  { "input": "seat_wind", "effect": "自风未给出，按不匹配计算：日麻自风役、连风雀头符与国标门风刻未计" },
  { "input": "round_wind", "effect": "场风未给出，按不匹配计算：日麻场风役与国标圈风刻未计" }
]
```

旧字段名与语义保持不变；`WinningHand.engine` 注释补 `sichuan`。

## 3. 何时列出局限

- 只看和牌形 `WinningHand.shape.all_tiles()`（含副露）里实际出现的风牌。
- 手牌含风牌且 `seat_wind.is_none()` → 列 `SeatWind`；`round_wind` 同理。
- 无风手牌 `limitations` 为空，不得误标。
- 计算保持旧口径：缺失的风在役种与符数里按「不匹配」处理。
- 否定性结论保留：
  - 日麻没有任何 `fan > 0` 役种时仍返回 `NoYaku`；
  - 国标 `counted_fan < minimum_fan` 时便捷入口仍返回 `BelowMinimumFan`，分析接口仍保留明细。
- 说明与结论必须同时出现：结果对象带 `limitations`；CLI 出错时文本与 JSON 都带同样说明。

## 4. 输入回显与 CLI 输出

`WinningHandInputs` 从 `WinningHandArgs` 复制：`bonus_tiles`、`seat_wind`、`round_wind`、
`extra_patterns`、`mcr_context`、`lack_suit`。

CLI 成功 JSON additive 增加：

```json
"inputs": {
  "bonus_tiles": 0,
  "seat_wind": null,
  "round_wind": null,
  "extra_patterns": { "ready": false, "…": false },
  "mcr_context": { "after_kan": false, "…": false },
  "lack_suit": null
},
"limitations": [ … ]
```

旧字段不改名。文本在末尾追加「局限」段，每项一行，取 `effect`。

失败路径：`CliError` 增加内部字段 `limitations`，`winning-hand` 在调用库前先算出缺失风
（`WinningHandArgs::limitations()`），失败时附带。文本在 `Error: …` 之后输出同样的
「局限」段；JSON 无条件输出 `error.limitations`（无缺失项时为空数组）。
`error.kind` 与退出码不变。

文案口径：文本段标题与国标总结取 `Messages`（按 `--lang` 本地化），影响说明取库里的稳定中文文案，
与其余中文错误消息、番种名保持同一来源；JSON 的 `effect` 与文本使用同一文案。
国标总结只在 `engine = "mcr"` 时追加，避免日麻输出混入国标口径。

## 5. 低层引擎输入校验（不适用 ≠ 缺失）

`SichuanEngine::score`：

- `ctx.bonus_tiles > 0` → `Error::Unsupported("川麻计分不接受宝牌")`
- `ctx.seat_wind.is_some()` 或 `ctx.round_wind.is_some()` → `Error::Unsupported("川麻计分不接受风")`

`McrEngine::score`：

- `ctx.bonus_tiles > 0` → `Error::Unsupported("国标计分不接受宝牌")`

高层入口把风传给川麻引擎，使「高层拒绝」和「低层拒绝」同一语义；
CLI 另在参数层给出明确文案（`--seat-wind` / `--round-wind` 在 sichuan 下不可用）。
国标高层入口本来就使用 `seat_wind` / `round_wind`（圈风刻/门风刻），不属于不适用输入。

## 6. 川麻支付字段

```rust
pub struct WinPayment {
    /// 荣和全额；自摸时是每家应付。
    pub total: u64,
    /// 付款人数：荣和 1，自摸 3。
    pub payer_count: u8,
    /// 实际总收款：荣和等于 total，自摸等于 total × 3。
    pub total_received: u64,
    pub from_discarder: u64,
    pub from_each: u64,
}
```

`payment()` 设置 `payer_count = 1/3` 与 `total_received`（`saturating_mul`）。旧 `total` 不改语义。

## 7. 进张口径

`EfficiencyInfo.advance_count` 的文档注释改为：

> 自家视角的剩余张数上限：只扣自家手牌与副露已用牌，不扣牌河、对手副露和宝牌指示牌。

CLI JSON 增加 `advance_count_scope: "self_view"`；文本不强制增加长说明，但 README/docs 写明。

## 8. 宝牌数

- 新增 `pub const MAX_BONUS_TILES: u32 = 64`。
- `WinningHandArgs::validate_with` 在 `bonus_tiles > MAX_BONUS_TILES` 时返回
  `Error::TooManyBonusTiles { count, max }`。
- 赤五不自动换算；`bonus_tiles` 是调用方加总后的总数。
- 既有对拍用例 `option_without_counted_limit_caps_at_sanbaiman` 使用 `bonus_tiles = 114_514`，
  超过新上限；改为 `64` 后仍断言 `12_000`（三倍满封顶），断言值不变。旧值与新值记录在 `tasks.md`。
- 上限校验位于既有手牌校验之后，因此非日麻变种在 `bonus_tiles > 64` 时先报 `TooManyBonusTiles`，
  而不是「不使用宝牌」；两者都是退出码 2 的输入错误。

## 9. 既有测试的输入补全

旧实现把「没给风」当事实，部分无役回归依赖这一点。新口径下这些用例仍应返回 `NoYaku`，
但必须显式给出风，避免把「缺参」当「无役」：

| 测试 | 旧输入 | 新输入 | 期望 |
| --- | --- | --- | --- |
| `yaku_nashi_is_rejected_by_default` | 无风 | 自风/场风均南 | `NoYaku` 不变 |
| `yaku_nashi_with_dora_is_rejected_by_default` | 无风 | 自风/场风均南 | `NoYaku` 不变 |
| `no_yaku_is_rejected_by_default_and_allowed_by_config` | 无风 | 自风/场风均南 | `NoYaku` 不变 |

这些用例的手牌是 `12323467m11z5m`（东雀头），给出南风后仍无役，期望值不变。
CLI 侧新增用例覆盖「缺参仍报无役，但带局限说明」。

## 10. 风险

| 风险 | 缓解 |
| --- | --- |
| 缺参时仍返回 0 番/未达起和，旧调用方误当确定结论 | `limitations` 必填；CLI 文本与 JSON 都输出 |
| `WinningHand` 新字段破坏结构体字面量 | 只影响本仓测试与下游；编译器逐处迁移，旧字段不变 |
| 风牌扫描过宽，导致无风手牌也带局限 | 只在和牌形 `all_tiles()` 含风牌时列出 |
| 低层引擎拒绝输入破坏旧调用 | 只拒绝非默认值；默认路径不变 |
| `total_received` 溢出 | `saturating_mul` |
| 上限 64 过于武断 | 只防明显错误；文档说明不是规则上限 |
| CLI 提示与库说明分叉 | 影响说明只在库内定义，CLI 复用同一文案 |

## 11. 实施顺序

1. `AnalysisLimitation` / `WinningHandInputs` 类型与 `WinningHand` 字段。
2. 风牌扫描、缺失项与旧口径数值回归。
3. CLI JSON / 文本「局限」段与错误提示。
4. 低层引擎校验。
5. 川麻支付字段。
6. 进张口径与宝牌上限。
7. 规格、文档、回归、归档。
