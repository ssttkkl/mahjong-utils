## 1. 思考

- [x] 1.1 确认日麻常量分布：搜索空间 `3 * 9 + 7`、顺子枚举 `begin / 9..2`、进张每种 4 张、校验 14 张 / 4 组 / 每种 4 张。
- [x] 1.2 确认川麻定缺只约束花色与弃牌顺序，不改牌集与手牌张数。

## 2. 计划

- [x] 2.1 从 `multi-variant-support` 迁移 `shanten-analysis` delta 规格与设计决策 D6、D12。
- [x] 2.2 确定属性测试的输入空间与断言形式：3n+1 张 × 0/3 张死牌断言 `shanten = max(structural, dead)` 且进张不含缺门；3n+2 张单独断言顶层向听等于弃牌表最小值。

## 3. 任务拆分与一致性

- [x] 3.1 失败测试先于实现：108 张、无字牌牌集下进张不含字牌；见 `crates/mahjong-core/tests/baseline.rs`。
- [x] 3.2 属性测试登记为 4.14；基准原登记为 4.31 / 4.32，已随范围裁剪移出本 change（性能不设门禁）。

## 4. 构建

### S2 定缺

- [x] 4.11 定缺测试：12 有效 + 1 死 → 结构 0 / 有效 1；3 面子 + 4 死 → 结构 2 / 有效 4；死牌未清空不得和牌。
- [x] 4.12 死牌从计数数组移除，目标面子组数与已摸牌判定按完整张数计算。
- [x] 4.13 有效向听取 `max(结构向听, 死牌数)`；进张排除缺门花色。
- [x] 4.14 属性测试：`tests/lack_suit_property.rs` 覆盖 3n+1 手牌的 0/3 张死牌，断言有效向听 = max(结构向听, 死牌数) 且进张不含缺门；另有 14 张用例断言顶层向听 = 弃牌表最小值。

### S6 性能（不阻塞功能）

- [x] 4.30 记录基线：`cargo run --release --example bench_shanten`（200 轮 × 5 手牌）实测约 5.78 ms/次；全手牌形枚举后未做优化，仅作记录，不设门禁。

### S9 日麻向听公共 API 与测试迁移（Kotlin 基线）

- [x] 4.50 `ShantenWithoutGot`：`advance`、`advance_num`、`good_shape_advance`、`good_shape_advance_num`、
  `improvement`（打牌后的进张与改良）。
- [x] 4.51 `ShantenWithGot`：`discard_to_advance`（每张打牌对应向听与进张）、暗杠候选。
- [x] 4.52 `regular_shanten` / `chitoi_shanten` / `kokushi_shanten` 分项入口，与 `shanten()` 结果一致。
- [x] 4.53 `furo_chance_shanten`：吃（含食替过滤）、碰、明杠及其后续向听，定缺约束生效。
- [x] 4.54 移植 `TestShanten`：33/33 迁入 `tests/parity_shanten.rs`（22 个测试函数），含进张张数、好型进张、改良、打牌表、暗杠候选、国士与七对进张、第五张规则。
- [x] 4.55 移植 `TestFuroChanceShanten`：5/5 迁入 `tests/parity_furo_chance.rs`，另加 2 条定缺用例（缺门手牌与缺门机会牌），并补强 `improvement` / `improvementNum` 的 null 语义断言。
- [x] 4.56 移植 `shanten/TestArgsValidation`：11 条断言迁入 `tests/parity_shanten_args.rs`（Common 6 + FuroChance 5）。

## 5. 审查

- [x] 5.1 算法复核：定缺公式、进张排除缺门、`structural` 与 `shanten` 差异用例齐全。独立复核发现 B1——缺门副露与缺门机会牌被当作有效面子，可返回 -1；已修（`LackSuitInMeld`、机会牌提前返回）并加回归。M1 14 张定缺顶层与弃牌表最小值不一致已按弃牌表最小值统一，并加断言。
- [x] 5.2 工程复核：搜索只访问 `catalog.search_len()` 内牌种；空手牌、副露越界、缺门副露均由校验拦截，无 panic 路径。
- [x] 5.3 最终 diff 复核：`parity_shanten.rs` 22 个函数、`parity_furo_chance.rs` 7 个用例、`parity_shanten_args.rs` 2 个用例全绿，既有日麻向听、进张与弃牌表结果未改变。

## 6. 测试与 QA

- [x] 6.1 `cargo test`：`mahjong-core` 104 个测试通过（含缺字牌集不产生字牌进张、定缺死牌边界、22 个向听对拍函数）；全仓 200 个通过。
- [x] 6.2 `cargo fmt --all --check` 与 `cargo clippy --all-targets --all-features -- -D warnings` 通过。
- [x] 6.3 `git diff --check` 通过；`openspec validate --all --strict` 在归档前执行。

## 7. 发布

- [x] 7.1 crate 尚未发布，随首个 0.1.0 版本线给出；性能数值变化只记录在基准说明中。

## 8. 反思

- [x] 8.1 固化 DFS 枚举缺陷（跨类别传播 `begin` 导致漏解）、`structural == -1` 被死牌下限抬升、缺门副露与缺门机会牌四类回归用例；空手牌与多错校验改为一次返回全部错误项（`Error::Validation`）。
