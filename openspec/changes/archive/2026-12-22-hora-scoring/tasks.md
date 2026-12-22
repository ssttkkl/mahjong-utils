## 1. 思考

- [x] 1.1 确认日麻计分假设的分布：`Yaku` 携带 `han` / `furoLoss` / `isYakuman`，`CalcYaku` 直接读取具体和牌形，`Hora.kt` 用 `maxBy { han * 1000 + hu }` 只保留一个解。
- [x] 1.2 确认国标需要“不重复原则下取最大权和”，川麻需要翻倍制与根，二者都无法在日麻路径上加分支。

## 2. 计划

- [x] 2.1 从 `multi-variant-support` 迁移 `hora-scoring` 与 `rules-variant`（计分引擎契约）delta 规格。
- [x] 2.2 迁移设计决策 D7、D8、D9、D11。

## 3. 任务拆分与一致性

- [x] 3.1 确认番种数据化、分解全候选与三套引擎在同一 change 内闭合。
- [x] 3.2 建立 parity 基线：以 Kotlin 冻结测试为来源，按 crate 落在 `rust/crates/*/tests/parity_*.rs`，每文件头注明来源用例路径。

## 4. 构建

### S3 番种数据化与手牌视图

- [x] 4.15 `HoraShape` + `view` 助手，判定不再依赖具体和牌形实现。
- [x] 4.16 番种以稳定 id、显示名与取值表达；日麻 44 役种、国标 78 番种已落地。
- [x] 4.17 日麻判定改由视图驱动，README 基线牌例与冻结实现结果一致。
- [x] 4.18 Kotlin `Yakus` 兼容外观不再需要；以 `YakuHit` 稳定 id 取代。

### S4 和牌分解与全候选

- [x] 4.19 `hora_shapes` 枚举标准形全分解、七对、十三幺，并解释单骑/双碰/两面/嵌张/边张。
- [x] 4.20 支持 13 张 + 和牌张与 14 张两种输入形态；定缺未清空时拒绝和牌。
- [x] 4.21 `ScoringEngine` 契约与 `ScoreResult`，返回候选列表而非单一结果。
- [x] 4.22 `analyze` 按主计值、次计值排序；并列候选保留。

### S5 规则实现

- [x] 4.24 日麻：44 役种、符构成、点数表；README 基线（6 番 30 符）按自摸口径断言跳满支付（庄每家 6000、闲自摸庄 6000 / 闲 3000），荣和档位仅由 `Points` 一并给出、不再误作断言。
- [x] 4.25 国标：78 个形状番种、8 番起和、无番和兜底、互斥图上的最大权和求解。
- [x] 4.28 川麻：单局番型（平胡/对对胡/清一色/七对/龙七对/清对/将对/幺九/带幺九/金钩钓/十八罗汉）、根、自摸、支付与杠分。

### S9 日麻公共 API 与测试迁移（Kotlin 基线）

- [x] 4.50 `Meld` 文本解析与输出：`Meld::parse` / `parse_with_ankan` / `from_tiles` / `Display`，吃 `123m`、碰 `111z`、明杠 `1111z`、暗杠 `0550m`，非法组合返回 `InvalidMeld`。
- [x] 4.51 `hora()` 入口：`tiles` / `furo` / `agari` / `tsumo` / `dora` / 自风 / 场风 / `extra_yaku` / `options`，
  返回和牌形、役种集合、番、符、庄家与闲家点数。
- [x] 4.52 `HoraOptions`：`aotenjou`、`allow_kuitan`、`renpuu_pair_four_fu`、`kiriage_mangan`、`kazoe_yakuman`、
  `multiple_yakuman`、`complex_yakuman`。
- [x] 4.53 `points_by_han_fu` / `points_by_han_fu_with`：复用既有 `Points` 的五个支付档位，不新增 `ParentPoint` / `ChildPoint`；非法番符返回 `InvalidHan` / `InvalidFu`。
- [x] 4.54 移植 `TestPointByHanHu`：`tests/parity_points.rs` 11 个用例，覆盖庄闲、满贯档位、三倍满、切上满贯、青天井与非法符档；负数番数由 `u16` 类型排除。
- [x] 4.55 移植 `TestYaku`：15 条全部迁入 `tests/parity_yaku.rs`。
- [x] 4.56 移植 `TestYakuman`：12 条全部迁入，含暗杠计入暗刻、役满互斥与多倍役满。
- [x] 4.57 移植 `TestHora`：`tests/parity_hora.rs` 38 个用例，覆盖 test1–test14、非青天井选项 6 条、`testAotenjou` 10 组、参数校验 7 条；`extraYaku` 3 条与 `hasKazoeYakuman` 大宝牌 1 条已含，另加副露不得充当和牌面子的回归 1 条。
- [x] 4.58 移植 `hora/TestArgsValidation` 的 `tiles` 分支 7 条；`shantenResult` 分支与 `bothTilesAndShantenResultAreNull` 不适用（Rust 入口必带 `tiles`）。
- [x] 4.59 移植 `TestTile`：4/5 条迁入 `tests/parity_tile.rs`；`testGetByCode` 依赖 Kotlin 的 `code = type*10 + num` 编码，未建。

- [x] 4.60 `extra_yaku` 入参：立直、一发、岭上、抢杠、海底、河底、双立直、天和、地和，共 9 个与手牌无关的役种。
- [x] 4.61 `HoraOptions.aotenjou`：不封顶点数，且役满时保留普通役种。
- [x] 4.62 `hora()` 高层入口与 `HoraArgs` 校验：空手牌、副露超过 4 组、规范化张数、和牌张不在手牌、单种超过 4 张逐条对齐。
- [x] 4.63 `Meld` 文本解析与输出（`Furo` / `Mentsu` 记法），与 4.50 同一实现。

## 5. 审查

- [x] 5.1 算法复核：分解完备性、国标互斥最大权和、日麻番符逐牌例对拍均已复核。独立复核发现 B1——`wait_interpretations` 把副露面子当成和牌张完成的面子，虚增和牌形与符数；已修复并加回归（`furo_chi_never_forms_winning_meld`：两面听只保留 1 形，2 番 40 符、庄 3900）。M1 双碰荣和幺九刻符数 Kotlin 6 vs Rust 4 按主规格保留，风险记入 design。
- [x] 5.2 契约复核：`ScoreResult` 字段与 `YakuHit` id 稳定；`mahjong-core` 不出现规则名称。
- [x] 5.3 最终 diff 复核：番种表为单一来源（`riichi.rs` / `guobiao.rs` / `sichuan.rs`），测试只引用稳定 id，未复制独立常量表。

## 6. 测试与 QA

- [x] 6.1 `cargo test`：`mahjong-variants` 96 个、`mahjong-core` 104 个，共 200 个通过（含全部 Kotlin 对拍与回归）。
- [x] 6.3 `cargo fmt --all --check`、`cargo clippy --all-targets --all-features -- -D warnings` 均通过；`openspec validate --all --strict` 在归档前执行。

## 7. 发布

- [x] 7.1 crate 尚未发布，`hora()` / `HoraArgs` / `Points` 的破坏性调整随首个 0.1.0 版本线一次性给出；发布时在 CHANGELOG 记录番种取值与 API 变化。

## 8. 反思

- [x] 8.1 记录国标选番的分支界限与退化策略：无番和兜底、互斥图最大权和已由对拍覆盖；番种权威校正（原 4.27）与全不靠 / 组合龙（原 4.26）已移出本 change，避免以未冻结口径收尾。
