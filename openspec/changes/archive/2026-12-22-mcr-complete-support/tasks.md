# Tasks: mcr-complete-support

基线：`HEAD 5e2e6d7`，工作树干净；Rust 1.100.1；现有 223 个测试。
所有命令在 `rust/` 下执行，cargo 使用 `~/.cargo/bin/cargo`。
每个构建子任务先写失败测试，再实现，再跑受影响 crate；不得先改实现再补测试。

## 1. 思考

- [x] 1.1 重读 `openspec/specs/{rules-variant,hora-scoring,tile-model,shanten-analysis,cli}`、`DOMAIN_GLOSSARY.md`、`rust/README.md` 与 `mcr.rs`，确认 §3.3 口径与现有行为差异。
- [x] 1.2 用权威来源逐项核对 81 番种、番值、互斥与可复计清单；把来源、检索日期和争议项写入 `design.md` 附录。
- [x] 1.3 盘点现有 MCR 牌例与 223 个测试的基线；记录当前 `cargo test --workspace` 结果与 `HEAD`。
- [x] 1.4 用 `grill-me` 逐条确认 `design.md` §14 的 6 个决策；结论回写 proposal/design/spec。
- [x] 1.5 记录当前已知错误行为的复现：清一色+平和被互斥、推不倒 6p/7p 误计、三色三步高递增 2 误计、全带五字牌 5z 误计、全求人 3 副露误计。

## 2. 计划

- [x] 2.1 完成 proposal/design 与六处 delta：`rules-variant`、`hora-scoring`、`mcr-scoring`、`shanten-analysis`、`cli`、`tile-model`。
- [x] 2.2 写 API 迁移表：`MeldSlotKind`、`Decomposition::NoPair`、`Wait::NoWait`、`pair() -> Option`、`PatternHit.count`、`ScoreResult`/`WinningHand` 字段、`McrContext` 删除字段。
- [x] 2.3 写 81 番种牌例清单：每项至少一个输入、和牌张、自摸/荣和、风位、上下文、期望番种与总番。
- [x] 2.4 写互斥表清单：全局边、按副露来源边、诸刻/诸杠系列边；标出当前 66 条中删除、保留、新增的项。
- [x] 2.5 写 CLI 输出契约样例：MCR 正常、MCR 低于 8 番、MCR 花牌、`score --variant mcr` 拒绝、`--bonus-tiles` 拒绝。
- [x] 2.6 检查 artifacts 一致性：每个 requirement 至少一个 scenario，每个 scenario 至少一个测试或明确不适用理由。

## 3. 任务拆分与一致性

- [x] 3.1 把 §4–§10 拆成可独立编译的提交：核心类型 → 分解 → 番表 → 选番 → 缺失番种/修正 → 起和/花牌 → 高层入口 → CLI → 无将向听 → 文档。
- [x] 3.2 确认每个阶段都有失败测试、实现、受影响测试、完整回归和 `git diff --check`。
- [x] 3.3 确认规格 delta 与主规格不重复、不遗漏；`mcr-scoring` 新能力只写国标行为，通用分解留在 `hora-scoring`。
- [x] 3.4 确认不改变日麻/川麻数值；所有 `WinningHand` 字段迁移是机械的，旧断言数值不变。

## 4. 构建

### 4.1 核心类型与编译迁移

- [x] 4.1.1 先加失败测试：`MeldSlotKind::KnittedChow` 展开 `147m`、`258p`、`369s`；`is_chow()` false、`is_sequence()` true；`Meld` 无法声明组合龙。
- [x] 4.1.2 新增 `MeldSlotKind`，把 `MeldSlot.kind` 迁移过去；实现 `from_meld`、`tile_count`、`tiles`、`is_*`。
- [x] 4.1.3 新增 `Decomposition::NoPair`、`Wait::NoWait`、`KnittedStraight`；`pair()` / `pair_kind()` 改 `Option`；更新所有 match 与调用点。
- [x] 4.1.4 更新 `view.rs`：`all_tiles` 支持无将；`chow_starts` 排除 `KnittedChow`；`is_sequence` 用于平和。
- [x] 4.1.5 跑 `cargo test -p mahjong-core`；记录编译迁移涉及的日麻/川麻调用点。

### 4.2 分解算法

- [x] 4.2.1 先加失败测试：标准组合龙 `147m258p369s + 234m + 55m`（和 5m）产出 3 个 `KnittedChow` + 1 个普通顺子 + 将牌。
- [x] 4.2.2 先加失败测试：同一手牌同时存在普通分解与组合龙分解，二者都保留，番种不同。
- [x] 4.2.3 实现 `enumerate_standard` 的组合龙分支：6 种花色排列、9 张扣减、剩余普通面子、稳定排序、去重。
- [x] 4.2.4 先加失败测试：全不靠 14 张互不重复；13 张 + 和牌张；14 张有重复不产出；缺一门花色不产出；七星不靠产出。
- [x] 4.2.5 实现 `Form::NoPair` 与 `enumerate_no_pair`；`Variant::mcr` 声明 `NoPair` + `supports_knitted_straight`；日麻/川麻不声明。
- [x] 4.2.6 先加失败测试：组合龙听牌在和牌张落在 9 张内时 `Wait::NoWait` 且不计边张/坎张/单钓；落在第 4 面子/将牌时照常计。
- [x] 4.2.7 实现 `wait_interpretations` 的 `KnittedChow` 优先短路与 `NoWait`。
- [x] 4.2.8 跑 `cargo test -p mahjong-core` 与 `cargo test -p mahjong-variants` 的分解相关用例。

### 4.3 番表单一来源

- [x] 4.3.1 先加失败测试：`FAN_TABLE.len() == 81`、id 唯一、按番值分组数量正确、总和 81。
- [x] 4.3.2 建立 81 项 `FanSpec` 表；补齐花牌、全不靠、组合龙、七星不靠；统一 `fan()` 调用从表取番值。
- [x] 4.3.3 先加失败测试：`PatternHit.count` 对日麻/川麻为 1，对国标可复计为 2；`patterns[].fan` 之和等于 `ScoreResult.fan`。
- [x] 4.3.4 扩展 `PatternHit` 与三个引擎的构造；更新 CLI JSON 契约测试。

### 4.4 可复计与互斥选择

- [x] 4.4.0 先加失败测试：七对不因空面子集合计全带幺、全带五、全求人；无将不计碰碰和、平和；七对可计清一色/断幺/推不倒。
- [x] 4.4.0a 实现 `FanSpec.forms` 与 `collect_fans` 的形态分派；标准形专用判定统一检查 `is_standard() && melds.len() == 4`。
- [x] 4.4.0b 先加失败测试：十三幺不因空面子集合计碰碰和、全带幺、混幺九、全求人；只计十三幺与适用和牌方式番种。
- [x] 4.4.1 先加失败测试：一般高 ×2、喜相逢 ×2、连六 ×2、老少副 ×2、幺九刻 ×2、四归一 ×2、双同刻 ×2、明杠 ×2、暗杠 ×2、箭刻 ×2。
- [x] 4.4.2 把探测函数改为产生 `FanUnit { id, count, affected }`；实现按副露来源的幺九刻单位。
- [x] 4.4.3 先加失败测试：清一色+平和保留两项；清一色+碰碰和保留两项；门前清+平和保留两项；碰碰和+门前清保留两项。
- [x] 4.4.4 重写 `CONFLICTS`：删除 §6.5 的错误边，补齐“不计”关系；诸刻/诸杠内部两两互斥。
- [x] 4.4.4a 先加失败测试：花龙 `123m`/`456p`/`789s` + 余牌 `123p`，喜相逢与连六只能选一。
- [x] 4.4.4b 先加失败测试：`234567p + 234567s` 得到喜相逢 ×2、连六 ×1。
- [x] 4.4.4c 实现低番对子家族的链式 DP 与低番牌组使用预算（套算一次/不循环组合），不得用简单最大匹配。
- [x] 4.4.5 先加失败测试：大三元的三副箭刻不计幺九刻，但第 4 副幺九刻仍计；九莲宝灯固定不计 1 副幺九刻，和 2/5/8 保留另一副。
- [x] 4.4.6 实现最大权和独立集：权重降序、上界剪枝、并列比较总番/番值列表/id；删除贪心兜底。
- [x] 4.4.7 加极端候选数测试：不返回低番贪心结果；超预算返回 `Unsupported`；记录候选数与耗时。

### 4.5 缺失番种与判定修正

- [x] 4.5.1 先加失败测试：花牌 1 张/2 张/8 张，番值与 `counted_fan` 分离。
- [x] 4.5.2 先加失败测试：全不靠 12、七星 24 不叠加全不靠、全不靠+组合龙 24、五门齐/不求人/门前清不计。
- [x] 4.5.3 先加失败测试：组合龙基本形 + 平和 + 边张/坎张/单钓；和牌张在 9 张内不计等待番。
- [x] 4.5.4 实现花牌、全不靠、七星不靠、组合龙四个番种与互斥。
- [x] 4.5.5 先加失败测试：平和不要求两面；推不倒 6p/7p 不计；三色三步高递增 2 不计；全双刻字牌不计；全带五 5z 不计；全求人 3 副露不计。
- [x] 4.5.6 实现 §6.6 全部修正；更新受影响的旧期望并在 `tasks.md` 记录旧值/新值与规则依据。

### 4.6 起和、花牌与结果

- [x] 4.6.1 先加失败测试：2 张花牌 + 2 番手牌 → `fan=4`、`counted_fan=2`、`minimum_fan_met=false`。
- [x] 4.6.2 先加失败测试：只有花牌 → 无番和 8 + 花牌；无番和 8 满足起和；低于 8 番的普通手牌不满足。
- [x] 4.6.3 扩展 `ScoreContext.flower_count`、`ScoreResult` 字段与排序键；三个引擎统一填值。
- [x] 4.6.4 实现 `McrEngine` 的花牌单位、无番和判定、起和判定；删除 `McrContext.self_draw`。
- [x] 4.6.5 日麻/川麻引擎在 `flower_count > 0` 时返回 `FlowersNotAllowed`；日麻/川麻 `counted_fan = fan`。
- [x] 4.6.6 接 `mcr-config` 的 `mcr.flower_value`、`mcr.no_fan_hand_value`、可选杠番：改为可用，删除 `UnsupportedOption`，并与本 change 默认值对拍。

### 4.7 高层入口

- [x] 4.7.1 先加失败测试：`winning_hand_with_variant(&Variant::mcr(), ...)` 返回 MCR 番种、总番、起和、花牌，`minipoints/points` 为 `None`。
- [x] 4.7.2 先加失败测试：低于 8 番时便捷入口返回 `BelowMinimumFan`，分析接口保留候选。
- [x] 4.7.3 实现 `winning_hand_with_variant`，`winning_hand` 委托日麻；`WinningHandArgs::validate` 按非花牌计数，拒绝花牌和牌张。
- [x] 4.7.3a 给 `WinningHandArgs` 增加 `mcr_context`；MCR 下 `bonus_tiles`/额外役种/日麻选项非默认时返回 `Unsupported`。
- [x] 4.7.4 扩展 `WinningHand` 字段；迁移日麻 30+ 处 `minipoints/points` 断言为 `Option`，数值不变。
- [x] 4.7.5 先加失败测试：`tiles` 中混入 `1f2f` 时花牌进入 `flowers`，不增加手牌张数，不影响分解。

### 4.8 CLI

- [x] 4.8.1 先加失败测试：`winning-hand --variant mcr` 不再退出 2；文本含番种、次数、总番、计入起和番、起和线、花牌。
- [x] 4.8.2 先加失败测试：MCR JSON 含 `engine/fan/counted_fan/minimum_fan/minimum_fan_met/flowers/patterns[].count`，`minipoints/points` 为 null。
- [x] 4.8.3 先加失败测试：`score --variant mcr` 退出 2；`winning-hand --variant mcr --bonus-tiles 2` 退出 2；`--winning-tile 1f` 退出 2。
- [x] 4.8.4 先加失败测试：低于 8 番的 MCR 手牌退出 0，`ok=true`、`minimum_fan_met=false`，文本说明不能和牌。
- [x] 4.8.5 实现 `common::resolve` 的 MCR winning-hand 分支、花牌拆分、文本与 JSON 渲染、三语文案。
- [x] 4.8.6 更新 CLI 帮助与隐藏别名测试；确认 `score` 行为不变。

### 4.9 无将向听

- [x] 4.9.1 先加失败测试：13 张不同全不靠牌距离 0，进张为池内剩余 3 种；14 张不同全不靠牌距离 -1。
- [x] 4.9.2 先加失败测试：13 张中有一对重复 → 距离 1；14 张中有一对重复 → 距离 0，弃重复后听牌。
- [x] 4.9.3 先加失败测试：花色与 147/258/369 错位 → 不产出无将距离；日麻/川麻不产出。
- [x] 4.9.4 实现 `no_pair_info`：6 种排列、distinct 匹配、进张、弃牌表、结构距离；并入 `hand_efficiency` 并集。
- [x] 4.9.4a 新增公开 `no_pair_distance` / `no_pair_distance_with_options`，与并集子结果一致；未启用无将的规则返回错误。
- [x] 4.9.5 先加失败测试：无将距离低于标准形时顶层取无将；`discard_to_distance` 每张弃牌都有子结果。
- [x] 4.9.6 确认 `meld_efficiency` 不受影响；带副露的手牌不产出无将。

### 4.10 文档与词表

- [x] 4.10.1 更新 `DOMAIN_GLOSSARY.md`：全不靠、七星不靠、组合龙、无将、花牌计分、起和番、可复计、诸刻/诸杠。
- [x] 4.10.2 更新 `rust/README.md`：81/81、支持矩阵、已知限制删除“全不靠/七星/组合龙待补”“互斥表未对齐”。
- [x] 4.10.3 更新根 `README.md` / `README-zh.md` 的能力描述（若有国标限制说明）。
- [x] 4.10.4 检查注释、CLI 文案、错误信息使用中文与统一牌张记法。

## 5. 审查

- [x] 5.1 规则/算法复核：81 番种逐项对照来源；分解完备性；组合龙/无将 wait；起和/花牌；记录 finding 与回写位置。
- [x] 5.2 工程复核：类型迁移、边界、失败模式、候选图规模、无将向听合并、确定性排序。
- [x] 5.3 契约复核：公开 API、CLI 参数、JSON 字段、旧字段兼容、错误码。
- [x] 5.4 最终 diff 复核：artifact 与代码一致；无遗漏测试；无无关改动；`git diff --check`。
- [x] 5.5 复核重跑 81 番种牌例（mcr_fan_corpus）与关键互斥牌例；发现 F-01（step_chows 同花色误判）已修复并回归，记录于 design.md §11.5。
- [x] 5.6 F-01 修复后全量回归 374/374 通过；无阻断性 finding 残留。

## 6. 测试与 QA

- [x] 6.1 `cd rust && ~/.cargo/bin/cargo test --workspace` 全绿；`HEAD ca6a179`，374 passed / 0 failed（基线 223 → 374）。
- [x] 6.2 `mcr_fan_corpus.rs` 81/81 番种牌例通过 + 表唯一性测试；`mcr_complete.rs` 31 个多分解/互斥牌例（>10）；`mcr_no_pair.rs` 无将回归 9 个通过。
- [x] 6.3 `cargo fmt --all --check` 通过。
- [x] 6.4 `cargo clippy --all-targets --all-features -- -D warnings` 退出 0。
- [x] 6.5 `tests/cli.rs` 新增 6 个 MCR 契约测试（正常/低于起和/花牌/score 拒绝/--bonus-tiles 拒绝/--winning-tile 1f 拒绝/JSON 字段），全部通过。
- [x] 6.6 `git diff --check` 干净。
- [x] 6.7 `openspec validate --all --strict`：10 passed / 0 failed；`openspec doctor` 正常。
- [x] 6.8 debug 构建下 MCR winning-hand CLI 单次约 2.2ms（含进程启动），无将 hand-efficiency 约 4.1ms；候选单位数由分支定界控制（MAX_FAN_UNITS=96 超限返回 Unsupported），未见爆炸。
- [x] 6.9 仅在 aarch64-apple-darwin 运行；其他 target 需 `rustup target add` 后补跑 `cargo test --workspace`。残余风险见 design.md §12 与归档报告。

## 7. 发布

- [x] 7.1 记录受影响 crate：`mahjong-core`、`mahjong-variants`、`mahjong-cli`；无 crates.io/容器发布配置。
- [x] 7.2 确认版本仍为 `0.1.0`，不 bump、不复用已发布版本；本 change 不触发 tag/Release。
- [x] 7.3 写回滚方式：回退本 change 的提交；主规格与词表同步回退；无外部状态。
- [x] 7.4 写发布前观察项：CLI JSON 新字段、番种总数、MCR 起和、无将向听性能。

## 8. 反思

- [x] 8.1 记录“布尔检测器 → 可复计单位 + 互斥图”的决策原因与代价。
- [x] 8.2 记录规则争议的处理方式：98 基线、通行修正、赛事惯例另案。
- [x] 8.3 记录可复用的测试基建：81 番种 corpus、互斥表一致性测试、CLI 契约样例。
- [x] 8.4 若出现重复失败或候选图性能问题，沉淀为后续 change（如番种选择缓存/优化）。
- [x] 8.5 主规格已同步（mcr-config 等）；归档见下方 §8.5 归档记录。
