## 1. 思考

- [x] 1.1 盘点 CLI 与库公开契约面：4 个命令、11 个选项、`efficiency` / `meld_efficiency` / `winning_hand` 入口、结构枚举与计分选项。
- [x] 1.2 区分专有名词与罗马音：保留 Riichi / MCR / Sichuan、牌张编码；`han` / `fu` 改英译为 `fan` / `minipoints`。
- [x] 1.3 确认破坏性改名可接受：crate 未发布，库不提供旧名别名；CLI 只保留 app 英文界面可见的日麻别名。

## 2. 计划

- [x] 2.1 三波映射表写入 `design.md`，覆盖 CLI、JSON、入口类型、结构枚举、视图辅助方法与计分选项。
- [x] 2.2 确认最终策略：CLI canonical 为 `hand-efficiency` / `meld-efficiency` / `winning-hand` / `score`；隐藏别名只取 `shanten` / `--tsumo` / `--ron` / `--dora`。
- [x] 2.3 确认库名与 CLI 对齐：`hand_efficiency()` / `EfficiencyInfo`、`meld_efficiency()` / `MeldEfficiency`、`winning_hand()` / `WinningHand`、`ScoreResult`。

## 3. 任务拆分与一致性

- [x] 3.1 旧名 → 新名替换清单已写入 `design.md`；CLI 第 1 波已实施。
- [x] 3.2 `DOMAIN_GLOSSARY.md`、`cli`、`shanten-analysis`、`hora-scoring` 主规格已先同步到新名词，再改代码与测试。

## 4. 构建

### 第 1 波：CLI 与入口

- [x] 4.1 CLI 命令：`hand-efficiency`、`meld-efficiency`、`winning-hand`、`score`；旧命令不再作为 canonical。
- [x] 4.2 CLI 选项：`--melds`、`--winning-tile`、`--self-draw` / `--discard-win`、`--no-chow`、`--bonus-tiles`、`--seat-wind`、`--dealer`。
- [x] 4.2b 隐藏兼容别名：`shanten`、`--tsumo`、`--ron`、`--dora`；`furo-chance` / `hora` / `--furo` / `--agari` 不设别名。
- [x] 4.3 入口：`shanten()` → `hand_efficiency()`、`furo_chance_shanten()` → `meld_efficiency()`、`hora()` → `winning_hand()`；模块改为 `efficiency` / `meld_efficiency` / `winning_hand`。
- [x] 4.4 结果字段：`shanten` → `distance`、`structural` → `structural_distance`、`ankan_to_advance` → `concealed_quad_to_advance`，同步 `WinningShape` / `WinningHand` / `Points`。
- [x] 4.5 CLI JSON 字段改为 `distance` / `structural_distance` / `advance_count` / `can_discard_win` / `winning_tile` / `self_draw` / `patterns` / `fan` / `minipoints` 等；23 个 CLI 用例通过。

### 第 2 波：结构枚举

- [x] 4.6 `MeldKind` / `Meld` / `MeldSource` 改为 `Chow` / `Pung` / `Kong` / `ConcealedKong` / `Melded`。
- [x] 4.7 `Wait` 改为 `Pair` / `DoublePair` / `TwoSided` / `Inside` / `Edge`。
- [x] 4.8 `Tatsu` → `PartialSet`，`TatsuKind` → `PartialSetKind`；构造器改为 `two_sided` / `inside` / `edge` / `pair`。
- [x] 4.9 `Suit::Man/Pin/Sou` → `Characters/Dots/Bamboo`；`is_yaochu` → `is_terminal_or_honor`。
- [x] 4.9b 视图辅助方法：`kotsu_melds` / `shuntsu_starts` / `is_chowitoi` / `is_kokushi` / `is_ryanmen` 等改为 `pung_melds` / `chow_starts` / `is_seven_pairs` / `is_thirteen_orphans` / `is_two_sided`；`Catalog::yaochu_kinds` → `terminal_or_honor_kinds`。
- [x] 4.9c `Error::AgariNotInHand` → `WinningTileNotInHand`。

### 第 3 波：计分选项

- [x] 4.10 `YakuHit` → `PatternHit`、`ExtraYaku` → `ExtraPatterns`、`YAKUMAN_IDS` → `LIMIT_IDS`。
- [x] 4.11 `HanHuOptions` → `PointOptions`；`HoraOptions` → `WinningHandOptions` 及其字段英文化。
- [x] 4.12 `ExtraPatterns` 字段英文化；`ScoreContext::dora` → `bonus_tiles`；`points_by_han_fu` → `points_by_fan_minipoints`。

## 5. 审查

- [x] 5.1 命名复核：CLI、JSON、库、规格、词表中的距离/番种/面子/待牌同名。
- [x] 5.2 语义复核：改名不改变判定、数值、排序或序列化取值；223 个测试全部通过。
- [x] 5.3 最终 diff 复核：`rust/` 下无遗留旧公开标识符；`docs/` 未被手工编辑；Kotlin 专名只出现在移植说明中。

## 6. 测试与 QA

- [x] 6.1 每波跑受影响 crate 测试；最终 `cargo test` 223/223 通过。
- [x] 6.2 CLI 用例覆盖新命令、新选项、JSON 字段与隐藏别名；23 个用例通过，旧命令报未知命令。
- [x] 6.3 `cargo fmt --all --check`、`cargo clippy --all-targets --all-features -D warnings`、`git diff --check`、`openspec validate --all --strict` 全部通过。

## 7. 发布

- [x] 7.1 `rust/README.md` 与 CLI `--help` 已使用新名词；英文文本标签改为 Patterns / Fan / Minipoints。
- [x] 7.2 库不提供旧名别名；CLI 只保留 app 可见的隐藏别名。版本线仍为未发布的 0.1.0。

## 8. 反思

- [x] 8.1 记录“专有名词 vs 罗马音”的判定标准：规则专名保留，动作/结构/计值单位用英文；面子最终选 `Chow/Pung/Kong`，与 app 及英文规则书一致，不再改回 `Sequence/Triplet/Quad`。
