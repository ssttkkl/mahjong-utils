# Design: english-contract-naming

## Context

`cli` change 已交付四个命令，但命令名与库入口仍沿用日麻罗马音。库同时支持日麻、国标与川麻，
契约面需要一套跨变体的描述性英文。改名只动标识符与字段，不动规则语义。

## Goals / Non-Goals

**Goals:**

- CLI 命令、选项与 JSON 字段使用描述性英文。
- 库公开入口、结果类型、结构枚举与计分选项使用同一套英文名词。
- 保留真正的专有名词（Riichi、MCR、Sichuan）与牌张编码。

**Non-Goals:**

- 不改变数值、判定顺序、分解结果或序列化取值。
- 不重命名番种/役种的显示名与稳定 id。
- 不提供库旧名别名；CLI 只保留 app 英文界面可见的日麻别名。

## 命名原则

1. **描述优先**：能直译的概念直译；`shanten` → `efficiency` / `distance`，`furo` → `meld`，`hora` → `winning hand`。
2. **结构名统一**：面子用 `Chow` / `Pung` / `Kong`（英文麻将规则书通用词），不用 `Sequence` / `Triplet` / `Quad`。
3. **类型后缀固定**：输入 `Args`、配置 `Options`、结果 `Info` / `Result` / 名词。
4. **多变体共享**：公开标识符不带日麻专属罗马音；日麻专有规则名保留。
5. **计值单位英译**：`fan` / `minipoints` 与 CLI JSON 一致；Kotlin 专名只出现在移植说明里。

## 对照：mahjong-utils-app 的英文译名

参考 `ssttkkl/mahjong-utils-app` 的英文资源
`shared/src/commonMain/composeResources/values/strings.xml`：

| 概念 | app 英文 | 本库最终名 | 说明 |
| --- | --- | --- | --- |
| 向听分析 | Hand Efficiency | `hand_efficiency` / `HandEfficiency` | 命令 `hand-efficiency`，数值字段 `distance` |
| 副露机会 | Meld Hand Efficiency | `meld_efficiency` / `MeldEfficiency` | 命令 `meld-efficiency` |
| 和牌分析 | Wining Hand Analyses（原文拼写） | `winning_hand` / `WinningHand` | 命令 `winning-hand` |
| 番符点数 | Score Calculation By Fan and Minipoints | `score` / `ScoreResult` | 命令 `score` |
| 吃 / 碰 / 杠 | Chow / Pung / Kong | `Chow` / `Pung` / `Kong` | 英文规则书通用词 |
| 暗杠 / 明杠 | Concealed-kong / Melded-kong | `ConcealedKong` / `Kong` + `Melded` | 与 Chow/Pung/Kong 同族 |
| 番 / 符 | Fan / Minipoints | `fan` / `minipoints` | 跨变体统一 |
| 副露 | melds | `melds` | 一致 |
| 和牌张 | Winning Tile | `winning_tile` | 一致 |
| 自风 | Seat Wind | `seat_wind` | 一致 |
| 宝牌 | Dora | `bonus_tiles` | 花牌与 dora 统一为加分牌 |
| 自摸 / 荣和 | Tsumo / Ron | `self_draw` / `discard_win` | 跨变体概念 |
| 役 / 番种 | Yaku | `patterns` | `YakuHit` → `PatternHit` |
| 役满 | Yakuman | `limit` | `YAKUMAN_IDS` → `LIMIT_IDS` |
| 进张 | Advancing Tiles | `advance_count` | 数值字段 |
| 改良 | Improvement Tiles | `improvement_count` | 数值字段 |
| 退向 | Backwards | 未建模 | 本 change 不新增能力 |

结论：

- CLI 功能名采用 app 的 `hand-efficiency`、`meld-efficiency`、`winning-hand`、`score`。
- 库内不使用 `Yaku` / `Tsumo` / `Ron` / `Dora` / `Yakuman` 作为公开标识符。
- `Riichi`、`MCR`、`Sichuan` 是规则专名，保留；牌张编码 `m/p/s/z/f` 不变。
- `Chow` / `Pung` / `Kong` 保留：它们是英文麻将规则书的通用术语，不是日麻专属罗马音。

## 第 1 波：CLI 与入口

### CLI 命令

| 现名 | 目标名 | 说明 |
| --- | --- | --- |
| `mahjong shanten` | `mahjong hand-efficiency` | 手牌效率（向听分析） |
| `mahjong furo-chance` | `mahjong meld-efficiency` | 副露后的手牌效率 |
| `mahjong hora` | `mahjong winning-hand` | 和牌分析 |
| `mahjong point` | `mahjong score` | 番符点数 |

### CLI 选项

| 现名 | 目标名 |
| --- | --- |
| `--furo` | `--melds` |
| `--agari` | `--winning-tile` |
| `--tsumo` | `--self-draw` |
| `--ron` | `--discard-win` |
| `--no-chi` | `--no-chow` |
| `--dora` | `--bonus-tiles` |
| `--self-wind` | `--seat-wind` |
| `--parent` | `--dealer` |
| `--round-wind` | 不变 |
| `--lack-suit` | 不变 |
| `--variant` | 不变 |
| `--lang` | 不变 |
| `--json` | 不变 |

### 兼容别名：只覆盖 app 可见的日麻词

别名 MUST 隐藏（不出现在 `--help` 与 `--json`），行为与 canonical 名完全一致。
兼容范围只取 `mahjong-utils-app` 英文界面里实际出现的日麻词：

| 别名 | 指向 | app 依据 |
| --- | --- | --- |
| `shanten` | `hand-efficiency` | `Shanten Num` / `%d-shanten` |
| `--tsumo` | `--self-draw` | `Tsumo` |
| `--ron` | `--discard-win` | `Ron` |
| `--dora` | `--bonus-tiles` | `Dora` / `Number of Dora` |

`furo-chance`、`hora`、`--furo`、`--agari`、`--no-chi`、`--self-wind`、`--parent` 不在 app 英文界面出现，
因此不提供别名；旧命令直接报未知命令。

### 库入口与结果类型

| 现名 | 目标名 |
| --- | --- |
| `shanten`（模块） | `efficiency` |
| `shanten()` | `hand_efficiency()` |
| `shanten_with_options` | `hand_efficiency_with_options` |
| `regular_shanten` | `regular_distance` |
| `regular_shanten_with_options` | `regular_distance_with_options` |
| `chitoi_shanten` | `seven_pairs_distance` |
| `chitoi_shanten_with_options` | `seven_pairs_distance_with_options` |
| `kokushi_shanten` | `thirteen_orphans_distance` |
| `kokushi_shanten_with_options` | `thirteen_orphans_distance_with_options` |
| `ShantenInfo` | `EfficiencyInfo` |
| `ShantenOptions` | `EfficiencyOptions` |
| `ShantenOptions::best_shanten_only` | `best_only` |
| `TileToShanten` | `TileToDistance` |
| `furo_chance`（模块） | `meld_efficiency` |
| `furo_chance_shanten()` | `meld_efficiency()` |
| `FuroChanceShanten` | `MeldEfficiency` |
| `FuroChanceOptions` | `MeldEfficiencyOptions` |
| `FuroChanceOptions::allow_chi` | `allow_chow` |
| `FuroChanceOptions::allow_kuikae` | `allow_swap_calling` |
| `HoraShape` | `WinningShape` |
| `hora_shapes()` | `winning_shapes()` |
| `hora`（模块） | `winning_hand` |
| `Hora` | `WinningHand` |
| `HoraArgs` | `WinningHandArgs` |
| `HoraOptions` | `WinningHandOptions` |
| `hora()` | `winning_hand()` |
| `MAX_FURO` | `MAX_MELDS` |
| `WinningShape::menzen()` | `is_concealed()` |
| `Error::AgariNotInHand` | `Error::WinningTileNotInHand` |

### 结果字段

| 现名 | 目标名 |
| --- | --- |
| `EfficiencyInfo::shanten` | `distance` |
| `EfficiencyInfo::structural` | `structural_distance` |
| `EfficiencyInfo::advance_num` | `advance_count` |
| `EfficiencyInfo::good_shape_advance_num` | `good_shape_advance_count` |
| `EfficiencyInfo::improvement_num` | `improvement_count` |
| `EfficiencyInfo::good_shape_improvement_num` | `good_shape_improvement_count` |
| `EfficiencyInfo::discard_to_advance` | `discard_to_distance` |
| `EfficiencyInfo::ankan_to_advance` | `concealed_quad_to_advance` |
| `MeldEfficiency::shanten` | `distance` |
| `MeldEfficiency::structural` | `structural_distance` |
| `MeldEfficiency::can_ron` | `can_discard_win` |
| `MeldEfficiency::chi` | `chows` |
| `MeldEfficiency::pon` | `pungs` |
| `MeldEfficiency::minkan` | `open_kongs` |
| `MeldEfficiency::chi_of()` | `chow_of()` |
| `WinningShape::agari` | `winning_tile` |
| `WinningShape::tsumo` | `self_draw` |
| `WinningHand::yaku` | `patterns` |
| `WinningHand::has_yakuman` | `has_limit` |
| `WinningHand::han` | `fan` |
| `WinningHand::fu` | `minipoints` |
| `WinningHand::agari()` | `winning_tile()` |
| `WinningHand::tsumo()` | `is_self_draw()` |
| `WinningHand::yaku_ids()` | `pattern_ids()` |
| `WinningHandArgs::furo` | `melds` |
| `WinningHandArgs::agari` | `winning_tile` |
| `WinningHandArgs::tsumo` | `self_draw` |
| `WinningHandArgs::dora` | `bonus_tiles` |
| `WinningHandArgs::extra_yaku` | `extra_patterns` |
| `WinningHandArgs::with_dora()` | `with_bonus_tiles()` |
| `WinningHandArgs::with_extra_yaku()` | `with_extra_patterns()` |
| `ScoreResult::yaku` | `patterns` |
| `ScoreResult::total` | `fan` |
| `ScoreResult::fu` | `minipoints` |
| `Points::dealer_ron` | `dealer_discard_win` |
| `Points::dealer_tsumo_each` | `dealer_self_draw_each` |
| `Points::child_ron` | `child_discard_win` |
| `Points::child_tsumo_from_dealer` | `child_self_draw_from_dealer` |
| `Points::child_tsumo_from_child` | `child_self_draw_from_child` |
| `ScoreContext::dora` | `bonus_tiles` |

### JSON 字段

| 现名 | 目标名 |
| --- | --- |
| `shanten` | `distance` |
| `structural` | `structural_distance` |
| `advance_num` | `advance_count` |
| `good_shape_advance_num` | `good_shape_advance_count` |
| `improvement_num` | `improvement_count` |
| `good_shape_improvement_num` | `good_shape_improvement_count` |
| `ankan_to_advance` | `concealed_quad_to_advance` |
| `can_ron` | `can_discard_win` |
| `chi` | `chows` |
| `pon` | `pungs` |
| `minkan` | `open_kongs` |
| `yaku` | `patterns` |
| `agari` | `winning_tile` |
| `tsumo` | `self_draw` |
| `han` | `fan` |
| `fu` | `minipoints` |
| `dealer_ron` | `dealer_discard_win` |
| `dealer_tsumo_each` | `dealer_self_draw_each` |
| `child_ron` | `child_discard_win` |
| `child_tsumo_from_dealer` | `child_self_draw_from_dealer` |
| `child_tsumo_from_child` | `child_self_draw_from_child` |

`wait` 的取值同步改为：`pair`、`double_pair`、`two_sided`、`inside`、`edge`。

## 第 2 波：结构枚举

| 现名 | 目标名 |
| --- | --- |
| `MeldKind::Chi` | `MeldKind::Chow` |
| `MeldKind::Pon` | `MeldKind::Pung` |
| `MeldKind::Kan` | `MeldKind::Kong` |
| `MeldKind::Ankan` | `MeldKind::ConcealedKong` |
| `Meld::chi()` | `Meld::chow()` |
| `Meld::pon()` | `Meld::pung()` |
| `Meld::kan()` | `Meld::kong()` |
| `Meld::ankan()` | `Meld::concealed_kong()` |
| `Meld::parse_with_ankan` | `Meld::parse_with_concealed_kong` |
| `Meld::from_tiles(..., ankan)` | `Meld::from_tiles(..., concealed_kong)` |
| `Meld::is_chi()` | `Meld::is_chow()` |
| `Meld::is_kotsu()` | `Meld::is_pung()` |
| `Meld::is_kan()` | `Meld::is_kong()` |
| `MeldSource::Furo` | `MeldSource::Melded` |
| `MeldSlot::is_chi()` | `MeldSlot::is_chow()` |
| `MeldSlot::is_kotsu()` | `MeldSlot::is_pung()` |
| `MeldSlot::is_kan()` | `MeldSlot::is_kong()` |
| `WinningShape::is_concealed_kotsu()` | `is_concealed_pung()` |
| `Wait::Tanki` | `Wait::Pair` |
| `Wait::Shanpon` | `Wait::DoublePair` |
| `Wait::Ryanmen` | `Wait::TwoSided` |
| `Wait::Kanchan` | `Wait::Inside` |
| `Wait::Penchan` | `Wait::Edge` |
| `Tatsu` | `PartialSet` |
| `TatsuKind` | `PartialSetKind` |
| `TatsuKind::Ryanmen` | `PartialSetKind::TwoSided` |
| `TatsuKind::Kanchan` | `PartialSetKind::Inside` |
| `TatsuKind::Penchan` | `PartialSetKind::Edge` |
| `TatsuKind::Toitsu` | `PartialSetKind::Pair` |
| `Tatsu::ryanmen()` | `PartialSet::two_sided()` |
| `Tatsu::kanchan()` | `PartialSet::inside()` |
| `Tatsu::penchan()` | `PartialSet::edge()` |
| `Tatsu::toitsu()` | `PartialSet::pair()` |
| `PartialSet::waiting()` | `PartialSet::waiting_tiles()` |
| `Catalog::yaochu_kinds()` | `Catalog::terminal_or_honor_kinds()` |
| `WinView::kotsu_melds()` | `WinView::pung_melds()` |
| `WinView::concealed_kotsu_count()` | `WinView::concealed_pung_count()` |
| `WinView::is_all_kotsu()` | `WinView::is_all_pungs()` |
| `WinView::shuntsu_starts()` | `WinView::chow_starts()` |
| `WinView::kotsu_kinds()` | `WinView::pung_kinds()` |
| `WinView::is_ryanmen()` | `WinView::is_two_sided()` |
| `WinView::is_chowitoi()` | `WinView::is_seven_pairs()` |
| `WinView::is_kokushi()` | `WinView::is_thirteen_orphans()` |
| `WinView::is_yakuhai_pair()` | `WinView::is_dragon_pair()` |
| `WinView::is_seat_wind_kotsu()` | `WinView::is_seat_wind_pung()` |
| `WinView::is_round_wind_kotsu()` | `WinView::is_round_wind_pung()` |
| `WinView::meld_has_yaochu()` | `WinView::meld_has_terminal_or_honor()` |
| `Suit::Man` | `Suit::Characters` |
| `Suit::Pin` | `Suit::Dots` |
| `Suit::Sou` | `Suit::Bamboo` |
| `is_yaochu()` | `is_terminal_or_honor()` |
| `is_terminal_chow()` | `is_terminal_sequence()` |

## 第 3 波：计分选项

| 现名 | 目标名 |
| --- | --- |
| `YakuHit` | `PatternHit` |
| `YakuHit::value` | `PatternHit::fan` |
| `ExtraYaku` | `ExtraPatterns` |
| `YAKUMAN_IDS` | `LIMIT_IDS` |
| `is_yakuman_id()` | `is_limit_id()` |
| `ExtraYaku::yakuman_hits()` | `ExtraPatterns::limit_hits()` |
| `HanHuOptions` | `PointOptions` |
| `HoraOptions` | `WinningHandOptions` |
| `WinningHandOptions::han_hu_options()` | `point_options()` |
| `WinningHandOptions::aotenjou` | `unlimited_points` |
| `WinningHandOptions::allow_kuitan` | `allow_open_all_simples` |
| `WinningHandOptions::renpuu_pair_four_fu` | `double_wind_pair_four_fu` |
| `WinningHandOptions::kiriage_mangan` | `round_up_mangan` |
| `WinningHandOptions::kazoe_yakuman` | `counted_limit` |
| `WinningHandOptions::multiple_yakuman` | `multiple_limits` |
| `WinningHandOptions::complex_yakuman` | `compound_limits` |
| `PointOptions::aotenjou` | `unlimited_points` |
| `PointOptions::kiriage_mangan` | `round_up_mangan` |
| `PointOptions::kazoe_yakuman` | `counted_limit` |
| `ExtraPatterns::richi` | `ready` |
| `ExtraPatterns::ippatsu` | `one_shot` |
| `ExtraPatterns::rinshan` | `after_quad` |
| `ExtraPatterns::chankan` | `robbing_quad` |
| `ExtraPatterns::haitei` | `last_draw` |
| `ExtraPatterns::houtei` | `last_discard` |
| `ExtraPatterns::wrichi` | `double_ready` |
| `ExtraPatterns::tenhou` | `heavenly_hand` |
| `ExtraPatterns::chihou` | `earthly_hand` |
| `points_by_han_fu` | `points_by_fan_minipoints` |
| `points_by_han_fu_with` | `points_by_fan_minipoints_with` |

## 保留的专有名词

| 名称 | 理由 |
| --- | --- |
| `Variant::riichi()` / `riichi` | 规则专名，英文文献通用 |
| `Variant::mcr()` / `mcr` | 国标英文缩写 |
| `Variant::sichuan()` / `sichuan` | 地名与规则专名 |
| 番种/役种显示名与稳定 id | 属于规则数据，不是 API 命名 |
| 牌张编码 `m/p/s/z/f` | 序列化契约，保持不变 |
| `Form::Standard` / `SevenPairs` / `ThirteenOrphans` | 已是描述性英文 |

## 迁移顺序

1. 第 1 波：CLI 命令/选项/JSON 与库入口、结果类型。
2. 第 2 波：结构枚举；用编译器错误驱动，更新 core/variants 的全部测试。
3. 第 3 波：计分类型与选项；更新 `hora-scoring` 规格与对拍测试。
4. 同步 `DOMAIN_GLOSSARY.md`、`rust/README.md`、`openspec/specs/*`，跑全量测试与 `openspec validate`。

## Risks / Trade-offs

- **大范围机械改名**：以编译器与测试为清单，按波次推进，避免一次 diff 无法审查。
- **JSON schema 断裂**：CLI 尚未发布，直接改；不保留旧字段。
- **`distance` 的歧义**：单看 `distance` 可能不知是“离和牌距离”；`--help` 与 README 必须写明。
- **`WinningHand` 与 `Score` 的边界**：`WinningHand` 负责和牌形/番种/番符，`Score` 只做番符到点数查表；
  README 与 `--help` 要明确分工。
- **`Suit::Characters/Dots/Bamboo` 较长**：公开 API 可读性优先；内部仍用 `m/p/s` 编码。

## Alternatives

| 方案 | 结论 |
| --- | --- |
| 保留 `shanten` / `hora` 作为日麻专名 | 与“跨变体、少罗马音”的目标冲突 |
| 只改 CLI，不改库 | 契约面不一致，CLI 仍需调用罗马音函数 |
| 提供旧名别名过渡 | crate 未发布，别名只会增加维护面 |
| 用 `Sequence` / `Triplet` / `Quad` | 描述性强，但与 app 及英文规则书脱节；最终选 Chow/Pung/Kong |
