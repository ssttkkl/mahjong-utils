# Tasks: riichi-standard-support

## 1. 思考

- [x] 1.1 阅读 `AGENTS.md`、`openspec/project-context.md`、主规格、`mcr-complete-support` 与 `DOMAIN_GLOSSARY.md`
- [x] 1.2 只读审计当前日麻实现与测试，记录七对、二杯口、真实役满、切上满贯、无役和 CLI 缺口
- [x] 1.3 完成 Kotlin 核心 78、CLI 17、entry 24 个测试的迁移盘点
- [x] 1.4 与用户确认标准口径、无役默认拒绝、宝牌延后、单 change 方案

## 2. 计划

- [x] 2.1 写 `proposal.md`、`design.md`、四个 delta spec 与验证计划
- [x] 2.2 明确 `Variant`、`WinningHandOptions`、`Error` 的破坏性 API 变更与 MCR 依赖
- [x] 2.3 明确非目标：完整宝牌指示牌、里宝、赤宝自动换算、可选地方役、牌局结算
- [x] 2.4 记录 Kotlin `shantenResult`、旧 CLI/entry 测试的 API 不适用结论

## 3. 任务拆分与一致性

- [x] 3.1 检查每个需求都有 WHEN/THEN 场景与可执行测试
- [x] 3.2 检查 `hora-scoring`、`rules-variant`、`shanten-analysis`、`cli` delta 与 proposal 范围一致
- [x] 3.3 检查 `seven_pairs_allows_quad` 同时覆盖和牌分解与向听，不按规则名分支
- [x] 3.4 检查 CLI 新参数全部映射到库能力，不复制计分逻辑

## 4. 构建

- [x] 4.1 先写失败测试：日麻四张同牌七对拒绝、川麻/国标四张同牌七对接受
- [x] 4.2 先写失败测试：日麻 `1111m22334455p6m` 为二向听、川麻同牌为听牌
- [x] 4.3 先写失败测试：三张/四张同顺子的一杯口与二杯口
- [x] 4.4 先写失败测试：真实国士 + `counted_limit = false` 为 48000/32000
- [x] 4.5 先写失败测试：3 番 60 符切上为满贯
- [x] 4.6 先写失败测试：无役和牌默认 `NoYaku`，`allow_no_yaku = true` 为 0 番
- [x] 4.7 实现 `Variant::seven_pairs_allows_quad` 与 `winning_shapes` 接入
- [x] 4.8 实现七对向听 `ChitoiPattern` 的对子向量与两套计数
- [x] 4.9 实现一杯口/二杯口分组计数
- [x] 4.10 实现真实役满基础点分离与 3 番 60 符切上
- [x] 4.11 实现 `WinningHandOptions::allow_no_yaku`、`Error::NoYaku` 与高层检查
- [x] 4.12 实现 `winning-hand` 额外役/规则选项与参数互斥
- [x] 4.13 实现 `score` 点数选项
- [x] 4.14 补 Rust CLI 三语文案、解析与错误分类测试

## 5. 审查

- [x] 5.1 规则/算法复核：七对两套口径、二杯口边界、役满与切上数值、无役双层行为
- [x] 5.2 工程复核：`ChitoiPattern` 数据结构、进张/改良/弃牌路径、CLI 参数解析
- [x] 5.3 契约复核：`Variant`/`WinningHandOptions`/`Error` 公共 API、CLI 参数和 JSON
- [x] 5.4 最终 diff 复核：规格、词表、README、测试与代码一致

## 审查记录

- [x] 独立复核（reviewer 子代理）首轮发现 1 个阻断项：无役门禁按总番判断，
  宝牌 + 青天井可让 `patterns = []` 的无役手牌返回成功。已改为按 `fan > 0` 的役种命中判断，
  并补 `bonus_tiles`、`unlimited_points` 回归与 CLI 用例；二轮复核确认无剩余阻断项。
- [x] 采纳的 P2/P3：七对向听规格改为二向听；`winning_shapes` 错误语义按层次写明；
  CLI 额外役和牌方式校验；`Variant` 字段断言；三张同顺子端到端一杯口；
  已用满四张与奇数张进张断言；`score` 与 `winning_hand` 役满差异写入 README。
- [x] 延期项：CLI JSON 增加机器可读错误码、`score` 显式真实役满入参；当前规格已记录语义，
  不阻塞本变更。

## 6. 测试与 QA

- [x] 6.1 `cargo test --workspace`
- [x] 6.2 `cargo fmt --all --check`
- [x] 6.3 `cargo clippy --all-targets -- -D warnings`
- [x] 6.4 `openspec validate --all --strict`
- [x] 6.5 `openspec doctor`
- [x] 6.6 `git diff --check`
- [x] 6.7 CLI 手工/集成：立直一发、无役拒绝/允许、真实役满、切上 3/60、非法参数组合
- [x] 6.8 记录当前 `HEAD`、命令、结果、时间和残余风险

## 验证记录

- 基线 `HEAD`：`0f0a2a4`；执行时间：`2026-12-22T09:02:52Z`（UTC）。
- `cargo test --workspace`：18 个测试目标，250 个测试全部通过，0 失败。
- `cargo fmt --all --check`：通过。
- `cargo clippy --all-targets -- -D warnings`：通过。
- `openspec validate --all --strict`：7/7 通过。
- `openspec doctor`：通过。
- `git diff --check`：通过。
- CLI 集成覆盖：额外役全量、额外役和牌方式冲突、无役默认拒绝/允许、宝牌+青天井无役、
  真实国士 + `--no-counted-limit`、切上 3 番 60 符、青天井、三语文案、严格解析和副露空白。
- 残余风险：完整宝牌指示牌/里宝/赤宝仍未实现；CLI JSON 无机器可读错误码；
  `score` 只接收番符，无法表达真实役满与累计役满差异；仅验证 `aarch64-apple-darwin`。

## 7. 发布

- [x] 7.1 记录版本影响：本次不发布、不触发 Release；破坏性 API 在下次版本说明
- [x] 7.2 记录回滚顺序：CLI 参数 → 高层无役 → 计值 → 七对建模
- [x] 7.3 检查未取得授权的 push/Release 不执行

## 8. 反思

- [x] 8.1 记录 Kotlin 对拍与标准口径分歧的防复发测试：标准七对、二杯口、真实役满、切上满贯、无役默认拒绝均有独立回归用例
- [x] 8.2 记录 `Variant` 规则开关对 MCR/川麻的复用方式：`seven_pairs_allows_quad` 同时驱动分解与向听，MCR/川麻固定为 `true`
- [x] 8.3 复盘是否需要单独 `riichi-dora-support` 承接完整宝牌模型：需要，指示牌、里宝、赤宝自动换算另开 change


## 期望变更记录

- [x] `four_identical_shuntsu` 牌例从“无二杯口、3 番 40 符、庄 7700 / 闲 5200”改为
  “二杯口 + 纯全带幺九、6 番 40 符、庄 18000 / 闲 12000”。
- [x] 无役牌例 `test4` 保留低层 0 番分析；高层默认从“成功返回 0 番”改为 `NoYaku`，
  显式 `allow_no_yaku = true` 仍返回 0 番 0 点。
- [x] 七对严格化只改变日麻；川麻/国标 `1111m...` 牌例仍接受四张同牌两对。

## Kotlin 测试迁移审计

- [x] 核心 `mahjong-utils` 78 个 `@Test`：72 个有 Rust 直接对应；6 个
  `hora/TestArgsValidation` 的 `shantenResult` 输入形态因 Rust 移除该入口不适用；
  `TestHora.test11` 的对应分支改用等价 `tiles` 入参覆盖。
- [x] 旧 `mahjong-utils-cli` 17 个 `@Test`：`MessagesTest` 6 个由三语文案单元测试与
  `score --lang en|ja` 集成测试覆盖；`TileCodeParserTest` 11 个由合法牌组、赤五、
  空/单/多副露、空白裁剪和严格解析反例覆盖。空串、纯花色、纯数字三项按新契约拒绝，
  不再返回空列表。
- [x] 旧 `mahjong-utils-entry` 23 个 `@Test`：RPC/JS 入口已删除，全部不适用；
  其中的向听、和牌、番符点数牌例已由核心 parity 测试覆盖。
- [x] 未为对齐旧测试数量复制旧 API；严格解析与标准日麻口径作为新契约保留。

## 归档后复验

- [x] `openspec archive riichi-standard-support --yes`：成功，主规格同步 4 个 capability。
- [x] 归档后 `openspec validate --all --strict`：6/6 通过；`openspec doctor` 通过；
  `git diff --check` 通过。
