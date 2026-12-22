# Design: hand-analysis-boundary-fixes

## 1. Decision: additive assumptions

采用 **additive result + assumptions**，不新增 4×4 风枚举入口。

理由：

- 旧调用方只读 `fan` / `points` / `patterns` 时行为不变。
- 缺风时不强行挑一个风，也不把结论硬否定；调用方可以读取 `unresolved_inputs` 后补输入重算。
- 4×4 枚举会让 `WinningHand` 变成结果矩阵，CLI 与旧 JSON 兼容成本更高。

## 2. 结果模型

```rust
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UnresolvedInput {
    SeatWind,
    RoundWind,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct AnalysisAssumptions {
    pub conditional: bool,
    pub unresolved_inputs: Vec<UnresolvedInput>,
    pub notes: Vec<String>,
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
    pub assumptions: AnalysisAssumptions,
    pub inputs: WinningHandInputs,
}
```

`unresolved_inputs` 的 JSON 形态为字符串数组：`"seat_wind"` / `"round_wind"`。
`notes` 为可选的人类可读说明，CLI 文本使用。

## 3. 何时标记 conditional

### 日麻

- 扫描 `WinningHand.shape.all_tiles()` 是否含风牌。
- 若含风牌且 `seat_wind.is_none()`，加入 `SeatWind`；`round_wind` 同理。
- 计算完成后：
  - 若 `patterns` 没有任何 `fan > 0`，且 `unresolved_inputs` 非空，MUST NOT 返回 `NoYaku`；
    返回 0 番结果并标记 `conditional`。
  - 若 `unresolved_inputs` 为空，保持旧 `NoYaku`。
- 风雀头符与自风/场风役在缺风时按「不匹配」计算当前候选值，但不得据此做硬否定。

### 国标

- 同样扫描是否含风牌；缺风时标记。
- `counted_fan < minimum_fan` 且 `unresolved_inputs` 非空时，便捷入口 MUST NOT 返回
  `BelowMinimumFan`；返回结果、`minimum_fan_met = false`、`conditional = true`。
- 风齐全时保持旧行为。

### 川麻

- 川麻牌集无风牌，不产生风条件。
- 缺定缺且 `requires_lack_suit = true` 仍返回 `LackSuitRequired`（输入必需，不是条件）。
- `requires_lack_suit = false` 时不标记条件。

## 4. 输入回显

`WinningHandInputs` 从 `WinningHandArgs` 复制：

- `bonus_tiles`；
- `seat_wind` / `round_wind`；
- `extra_patterns`；
- `mcr_context`；
- `lack_suit`。

CLI JSON：

```json
"inputs": {
  "bonus_tiles": 0,
  "seat_wind": null,
  "round_wind": null,
  "extra_patterns": { "ready": false, "...": false },
  "mcr_context": { "after_kan": false, "...": false },
  "lack_suit": null
},
"assumptions": {
  "conditional": true,
  "unresolved_inputs": ["seat_wind", "round_wind"],
  "notes": ["缺少自风/场风，结果按已知信息计算"]
}
```

旧字段不改名。文本输出在末尾追加条件提示。

## 5. 低层引擎输入校验

`SichuanEngine::score`：

- `ctx.bonus_tiles > 0` → `Error::Unsupported("川麻计分不接受宝牌")`
- `ctx.seat_wind.is_some()` 或 `ctx.round_wind.is_some()` → `Error::Unsupported("川麻计分不接受风")`

`McrEngine::score`：

- `ctx.bonus_tiles > 0` → `Error::Unsupported("国标计分不接受宝牌")`

高层入口在这些字段非默认时已经拒绝；低层引擎补同等保护。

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

`payment()` 设置 `payer_count = 1/3` 与 `total_received`。旧 `total` 不改语义，避免破坏现有调用方。

## 7. 进张口径

`EfficiencyInfo.advance_count` 的文档注释改为：

> 自家视角的剩余张数上限：只扣自家手牌与副露已用牌，不扣牌河、对手副露和宝牌指示牌。

CLI JSON 增加 `advance_count_scope: "self_view"`；文本不强制增加长说明，但 README/docs 写明。

## 8. 宝牌数

- 新增 `pub const MAX_BONUS_TILES: u32 = 64`。
- `WinningHandArgs::validate_with` 在 `bonus_tiles > MAX_BONUS_TILES` 时返回
  `Error::TooManyBonusTiles { count, max }`。
- 赤五不自动换算；`bonus_tiles` 是调用方加总后的总数。
- `WinningHand.engine` 注释补 `sichuan`。

## 9. 风险

| 风险 | 缓解 |
| --- | --- |
| 缺风时返回 0 番结果，旧调用方误当确定结论 | `assumptions.conditional` 与 `unresolved_inputs` 必填；CLI 文本明确提示 |
| `WinningHand` 新字段破坏结构体字面量 | 只影响本仓测试与下游；编译器逐处迁移，旧字段不变 |
| 风牌扫描过宽，导致无风手牌也 conditional | 只在 `all_tiles()` 含风牌时标记 |
| 低层引擎拒绝输入破坏旧调用 | 只拒绝非默认值；默认路径不变 |
| `total_received` 溢出 | `saturating_mul` |
| 上限 64 过于武断 | 只防明显错误；文档说明不是规则上限 |

## 10. 实施顺序

1. `AnalysisAssumptions` / `WinningHandInputs` 类型与 `WinningHand` 字段。
2. 日麻缺风条件与 `NoYaku` 门禁。
3. 国标缺风条件与 `BelowMinimumFan` 门禁。
4. CLI JSON / 文本回显。
5. 低层引擎校验。
6. 川麻支付字段。
7. 进张口径与宝牌上限。
8. 规格、文档、回归、归档。
