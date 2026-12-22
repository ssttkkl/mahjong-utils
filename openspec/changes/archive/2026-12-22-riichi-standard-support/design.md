# Design: riichi-standard-support

## Context

日麻引擎目前与 Kotlin 冻结基线保持强对拍，但冻结基线本身有两处与标准日麻不一致：
七对把四张同牌拆成两对，以及四张同顺子不计二杯口。另有真实役满与累计役满开关耦合、
切上满贯只覆盖 4 番 30 符、无役和牌静默返回 0 的问题。

七对口径不能简单全局改为严格：川麻的龙七对和国标“七对 + 四归一”都需要四张同牌计两对。
当前 `seven_pairs(..., true)` 与 `chitoi_pattern` 的严格计数正好在日麻和川麻/国标之间相反，
必须由规则数据统一声明。

CLI 目前只接收手牌、副露、和牌张、自摸、宝牌数、风位；库中的 `ExtraPatterns` 与
`WinningHandOptions` 没有入口。本变更只补齐现有能力，不新增宝牌指示牌模型。

## Goals / Non-Goals

**Goals:**

- 日麻默认行为符合标准规则：严格七对、四张同顺二杯口、真实役满不被累计役满开关降级、
  切上满贯覆盖 3 番 60 符、无役和牌默认拒绝。
- 川麻/国标通过同一 `Variant` 字段保留四张同牌两对。
- CLI 能输入日麻额外役和全部现有计值选项，并给出与库一致的数值。
- 保留低层分析能力：`RiichiEngine` / `analyze` 对无役手牌仍可返回 0 番。
- 完成 Kotlin 测试迁移审计，区分已迁移、等价适配和 API 形态不适用。

**Non-Goals:**

- 不实现完整宝牌指示牌、里宝牌、赤宝牌自动换算；继续使用 `--bonus-tiles` 数量。
- 不实现人和、流局满贯、开立直、八连庄、三麻、本场/立直棒/供托结算。
- 不改变 `mcr-complete-support` 的 81 番种、花牌、无将分解范围。
- 不新增绑定、网络、RPC 或发布配置。

## Decisions

### 1. 七对口径由 `Variant` 数据声明

在 `mahjong-core::Variant` 增加：

```rust
pub seven_pairs_allows_quad: bool,
```

- `Variant::riichi()`：`false`
- `Variant::sichuan()`：`true`（龙七对）
- `Variant::mcr()`：`true`（七对 + 四归一）

`winning_shapes` 调用 `seven_pairs(..., variant.seven_pairs_allows_quad)`。
向听侧 `chitoi_info` 接收同一字段，`ChitoiPattern.pairs` 由 `BTreeSet<usize>` 改为
`Vec<usize>`，允许同一种牌出现两次对子。

替代方案是使用 `Form::SevenPairs { allows_quad: bool }` 或按规则名分支；前者让 `Form`
的简单值语义变复杂，后者违反项目上下文的“规则差异用数据表达”。采用 `Variant` 字段。

### 2. 七对向听的两套计数

- `allows_quad = false`：沿用现有“不同牌种的对子 + 浮牌”口径，保留 Kotlin 对拍。
- `allows_quad = true`：`pairs` 统计每种牌 `count / 2` 的和，允许四张贡献 2 对；
  13 张形态的距离为 `6 - pairs`，14 张形态允许 `-1` 和牌。
  进张为所有尚未用满 4 张的奇数张牌种；抽到后对子数增加 1。

`ChitoiPattern.pairs` 使用 `Vec` 而不是 `Set`，因为同一牌种可以贡献两个对子。
结构向听、死牌和有效向听逻辑不变。

### 3. 一杯口/二杯口按组计数

`peikou_count` 不再累加 `C(n,2)`，而是对每个相同顺子组取 `n / 2`，再求和并上限 2：

- `n = 2`：1 组
- `n = 3`：1 组
- `n = 4`：2 组
- 两个不同的相同顺子组：各 1 组，合计 2 组

这样 3 张同顺子可计一杯口，4 张同顺子可计二杯口；标准日麻仍按高点法选择最优分解。
现有冻结测试改为标准期望，另加单元测试直接覆盖 `peikou_count` 的 3/4 张边界。

### 4. 真实役满与累计役满分离

`calc_points` 在 `has_limit && !unlimited_points` 时不再把原始 `counted_limit` 传给
`base_point(13, ...)`；实际役满固定使用 `counted_limit = true` 的单倍役满基础点。
`points_by_fan_minipoints_with` 仍保留 `counted_limit` 语义：它只接收番数，无法区分
真实役满与累计役满，因此 13 番以上在关闭累计役满时继续按三倍满。

### 5. 切上满贯 3 番 60 符

`base_point` 的切上条件改为：

```rust
options.round_up_mangan
    && ((fan == 4 && minipoints == 30) || (fan == 3 && minipoints == 60))
```

4 番 40 符以上、3 番 70 符以上的既有满贯判定不变。

### 6. 无役和牌的双层行为

新增 `WinningHandOptions::allow_no_yaku: bool`，默认 `false`，以及 `Error::NoYaku`。

- `winning_hand` 在最优结果 `fan == 0` 且未允许无役时返回 `Error::NoYaku`。
- `RiichiEngine::score` / `analyze` 不拒绝，继续返回 0 番 0 点，供分析接口使用。
- CLI `winning-hand` 默认返回 `usage` 错误，退出码 2；`--allow-no-yaku` 保留旧输出。

选择在高层拒绝而不是在引擎拒绝，是因为现有 `TestHora.test4` 与 CLI 旧行为依赖 0 番分析；
两层分离同时满足标准规则与低层分析。

### 7. CLI 参数

`winning-hand` 增加：

- 额外役：`--riichi`、`--double-riichi`、`--ippatsu`、`--rinshan`、`--chankan`、
  `--haitei`、`--houtei`、`--tenhou`、`--chiihou`
- 规则选项：`--no-open-all-simples`（别名 `--no-kuitan`）、
  `--double-wind-pair-two-fu`、`--round-up-mangan`、`--no-counted-limit`、
  `--no-multiple-limits`、`--no-compound-limits`、`--unlimited-points`、
  `--allow-no-yaku`

`score` 增加 `--round-up-mangan`、`--no-counted-limit`、`--unlimited-points`。

CLI 只做参数解析、互斥校验和库调用，不复制计分逻辑。`--riichi`/`--double-riichi` 与
`--tenhou`/`--chiihou` 互斥；`--ippatsu` 要求立直或两立直；开副露时立直类参数拒绝。
JSON 结构不变，额外役继续在 `patterns` 中输出。

### 8. Kotlin 测试迁移策略

核心 78 个测试：

| Kotlin 文件 | 数量 | Rust 对应 |
| --- | ---: | --- |
| `hanhu/TestPointByHanHu.kt` | 5 | `parity_points.rs` 5 个基础场景 + 青天井/边界/错误扩展 |
| `hora/TestArgsValidation.kt` | 7 | 1 个 `tiles` 场景迁移；6 个 `shantenResult` 形态不适用 |
| `hora/TestHora.kt` | 21 | `parity_hora.rs` 21 个场景；青天井 1 个拆成 10 个子用例 |
| `models/TestTile.kt` | 5 | `parity_tile.rs` 5 个 |
| `shanten/TestArgsValidation.kt` | 2 | `parity_shanten_args.rs` 2 个 |
| `shanten/TestFuroChanceShanten.kt` | 5 | `parity_furo_chance.rs` 5 个 + 1 个定缺扩展 |
| `shanten/TestShanten.kt` | 6 | `parity_shanten.rs` 6 个场景 + 更细粒度拆分 |
| `yaku/TestYaku.kt` | 15 | `parity_yaku.rs` 15 个 |
| `yaku/TestYakuman.kt` | 12 | `parity_yaku.rs` 12 个 |

旧 `mahjong-utils-cli` 17 个与 `mahjong-utils-entry` 23 个测试属于已删除的入口/宽松解析器：
- `MessagesTest` 的精确文案被新的三语字段名替换，补 `Messages` 表和语言检测的等价测试；
- `TileCodeParserTest` 的空串/纯数字/纯花色宽松语义与 Rust 严格解析器冲突，补仍然成立的
  合法牌张、赤五、多副露和空白裁剪测试；
- `TestEntry` 的 RPC 方法不存在/参数错误/内部错误不适用于纯 Rust CLI，底层 shanten/hora/
  points 场景已由核心 parity 测试覆盖。

审计结论：核心 78 个中 72 个直接迁移、6 个因 `shantenResult` 入口删除标记不适用；
CLI 17 个用 `Messages` 单元测试、三语集成测试、合法/赤五/多副露/空白解析测试和严格解析反例覆盖，
其中空串、纯花色、纯数字在旧解析器返回空列表，在 Rust 解析器按输入非法拒绝；
entry 23 个均为 RPC/JS 入口形态，Rust 无对应入口，底层牌例已由核心 parity 测试覆盖。
本变更不为了测试数量复制旧 API；在 `tasks.md` 记录审计结论。

## Risks / Trade-offs

- [`Variant` 增加字段破坏结构体字面量] → 同步所有工作区调用方、README 和主规格；用户已授权破坏 API。
- [日麻与 Kotlin 对拍出现两处有意分歧] → 保留 `allow_no_yaku` 兼容用例，显式注释标准依据；
  川麻/国标继续使用允许四张的路径。
- [七对向听改造引入性能回退] → 仍为 34 种牌的常数级计数，不新增搜索；基准只记录。
- [CLI 参数组合非法导致误算] → 在 CLI 层做互斥/前置校验，库层继续接受显式 `ExtraPatterns`。
- [MCR 实施时把七对字段设为 `false`] → 在新 change 与 MCR design 的依赖说明中固定
  `Variant::mcr().seven_pairs_allows_quad == true`。
- [完整宝牌模型未完成] → 明确列为 Non-Goal；`--bonus-tiles` 仍可表达已数好的宝牌数。

## Migration Plan

1. 先在 `Variant` 和七对分解/向听加失败测试。
2. 再改日麻计值和高层无役行为，更新两处冻结基线期望。
3. 最后加 CLI 参数和集成测试。
4. 回滚时按 commit 粒度撤回：核心规则、CLI、文档分开；`Variant` 字段删除会恢复旧 API，
   但需要同时恢复 `seven_pairs(..., true)` 与严格向听的旧行为。

## Open Questions

无。用户已确认标准口径、无役默认拒绝、宝牌延后和单 change 方案。
