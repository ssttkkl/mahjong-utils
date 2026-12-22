# Proposal: riichi-standard-support

## Why

日麻计分已经覆盖 Kotlin 冻结基线的大部分能力，但按标准日麻默认口径仍有几处会改变结果的缺口：
真实役满在关闭累计役满时被按三倍满支付、日麻七对接受四张同牌、四张同顺子不计二杯口、
切上满贯缺少 3 番 60 符；同时 CLI 没有暴露库已有的额外役与规则选项，无法直接计算立直、一发、
岭上、天和等常见和牌。

本变更把日麻默认行为收敛到标准规则，并把现有日麻能力完整接到唯一可执行入口 `mahjong`。
`mcr-complete-support` 尚未实施；本变更先落实共用 `Variant` 七对口径，MCR 实施时必须保持
`seven_pairs_allows_quad = true`。

## What Changes

- **BREAKING** `Variant` 新增 `seven_pairs_allows_quad: bool`：
  日麻为 `false`，川麻与国标为 `true`。`winning_shapes` 与七对向听都读取该字段，不再按规则名分支。
- 日麻七对默认只接受 7 个不同牌种的对子；`1111m22334455p66s` 不再判定为七对。
- 一杯口/二杯口改为按相同顺子的“对数”分组计数：
  3 张同顺子计一杯口，4 张同顺子计二杯口；不再使用 `C(n,2)` 导致两者都失效。
- 真实役满在 `counted_limit = false` 时仍按役满支付；该选项只限制累计役满。
- 切上满贯同时覆盖 4 番 30 符与 3 番 60 符。
- 新增 `WinningHandOptions::allow_no_yaku`，默认 `false`：
  高层 `winning_hand` 默认拒绝无役和牌并返回 `Error::NoYaku`；
  低层 `RiichiEngine` / `analyze` 仍保留 0 番分析结果。
- CLI `winning-hand` 增加 9 个额外役开关、7 个规则选项和 `--allow-no-yaku`；
  CLI `score` 增加 `--round-up-mangan`、`--no-counted-limit`、`--unlimited-points`。
- 补齐标准规则回归测试与 CLI 集成测试；完成 Kotlin 测试迁移审计，明确 API 形态不适用项。

## Capabilities

### New Capabilities

无。

### Modified Capabilities

- `hora-scoring`：七对四张同牌口径、真实役满计值、切上满贯 3 番 60 符、无役和牌、一杯口/二杯口计数。
- `rules-variant`：七对四张同牌口径由 `Variant` 数据声明。
- `shanten-analysis`：七对向听读取 `Variant` 的同一口径。
- `cli`：日麻额外役、规则选项、无役和牌与 `score` 点数选项。

## Impact

- 受影响 crate：`mahjong-core`、`mahjong-variants`、`mahjong-cli`。
- 公开 Rust API：
  - `Variant` 新增字段，构造 `Variant { .. }` 的调用方需要补字段；
  - `WinningHandOptions` 新增 `allow_no_yaku` 字段；
  - `Error` 新增 `NoYaku`。
- CLI：只增加参数，不删除或改名现有参数；成功 JSON 结构不变，额外役仍通过 `patterns` 输出。
- 牌张记法、`Meld` 文本编码、JSON 判别字段、依赖和已声明目标不变。
- 不包含完整宝牌指示牌/里宝牌/赤宝牌自动换算；继续使用 `--bonus-tiles` 数量输入。
- 不包含人和、流局满贯、开立直、三麻、本场/立直棒等可选规则或牌局结算。

## Compatibility and Migration

- 日麻默认行为从 Kotlin 冻结基线的两个非标准口径改为标准口径：
  `TestHora.test9`（四张同顺子）与 `TestHora.test4`（无役和牌）的旧断言保留为
  `allow_no_yaku = true` / 显式兼容用例；标准默认用例新增相反断言。
- 川麻与国标继续允许四张同牌计两对；MCR 实施时必须设置 `seven_pairs_allows_quad = true`，
  否则七对 + 四归一与连七对等行为会被破坏。
- 没有版本号变更或发布动作；破坏性 API 变更在 Rust 工作区内同步完成。

## Verification

- `cargo test --workspace`
- `cargo fmt --all --check`
- `cargo clippy --all-targets -- -D warnings`
- `openspec validate --all --strict`
- `openspec doctor`
- `git diff --check`
- 日麻牌例：国士 + `counted_limit = false` 点数为 48000/32000；四张同顺子为二杯口；
  3 番 60 符切上为满贯；无役和牌默认返回 `NoYaku`，显式选项返回 0。
- CLI 牌例：`winning-hand --riichi --ippatsu`、`--no-counted-limit`、`--unlimited-points`、
  `score 3 60 --round-up-mangan`。

## Kotlin Test Migration Audit

Kotlin 核心模块共有 78 个 `@Test`：72 个已有 Rust 对应；6 个只存在于
`hora` 的 `shantenResult` 输入形态（`testBothNull` 与 `testWithShantenResult1..5`），
Rust 已移除该入口，标记为不适用。`TestHora.test11` 的 `shantenResult` 分支用等价 `tiles`
用例覆盖。

旧 `mahjong-utils-cli` 的 17 个测试与 `mahjong-utils-entry` 的 23 个测试属于已删除的
旧 CLI 宽松解析器和 RPC/JS 入口；不强行复制旧 API，按现有 Rust CLI/库契约补等价文案、
解析和入口场景测试。详细映射记录在 `design.md` 与 `tasks.md`。
