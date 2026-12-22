//! 国标（MCR）计分：81 番种、8 番起和、不重复原则下的最大权和。

use mahjong_core::decompose::{Decomposition, Wait, WinningShape};
use mahjong_core::tile::{Suit, TileKind};
use mahjong_core::{Error, PatternHit, ScoreContext, ScoreResult, ScoringEngine};

/// 需要局面信息的番种开关。
#[derive(Clone, Copy, Default, Debug)]
pub struct McrContext {
    /// 自摸。
    pub self_draw: bool,
    /// 杠上开花。
    pub after_kan: bool,
    /// 抢杠和。
    pub robbing_kan: bool,
    /// 海底捞月 / 妙手回春。
    pub last_tile: bool,
    /// 和绝张。
    pub last_copy: bool,
}

/// 国标规则选项。
#[derive(Clone, Copy, Debug)]
pub struct McrEngine {
    pub minimum_fan: u16,
    pub context: McrContext,
}

impl Default for McrEngine {
    fn default() -> Self {
        McrEngine {
            minimum_fan: 8,
            context: McrContext::default(),
        }
    }
}

/// 国标规则配置：`mcr.*` 配置键的契约。
///
/// 当前只有 `structural.min_fan` 接入 [`McrEngine::minimum_fan`]；其余三项在
/// MCR 引擎补上花牌、无番和与可选杠番计分前标记为不可用，覆盖时返回
/// `ConfigErrorKind::UnsupportedOption`，不会修改引擎行为。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct McrConfig {
    /// 每张花牌的番值。现有 MCR 计分未读花牌，暂不可用。
    pub flower_value: u16,
    /// 无番和的兜底番值。现有回退写死为 8，暂不可用。
    pub no_fan_hand_value: u16,
    /// “一明杠一暗杠计 5 番”的可选地方口径。番表尚无对应项，暂不可用。
    pub one_open_one_concealed_kong_five_fan: bool,
}

impl Default for McrConfig {
    fn default() -> Self {
        McrConfig {
            flower_value: 1,
            no_fan_hand_value: 8,
            one_open_one_concealed_kong_five_fan: false,
        }
    }
}

impl McrConfig {
    /// 以起和番构造现有国标引擎。`minimum_fan` 与 `structural.min_fan` 使用同一来源。
    pub fn engine(&self, minimum_fan: u16) -> McrEngine {
        McrEngine {
            minimum_fan,
            context: McrContext::default(),
        }
    }
}

/// 国标番种表的一项：稳定标识、显示名与番值。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FanSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub value: u16,
}

const fn fan(id: &'static str, name: &'static str, value: u16) -> FanSpec {
    FanSpec { id, name, value }
}

/// 国标 81 番种表：番值的单一来源，判定函数不得内联另一份番值常量。
pub const FAN_TABLE: &[FanSpec] = &[
    // 88 番
    fan("BigFourWinds", "大四喜", 88),
    fan("BigThreeDragons", "大三元", 88),
    fan("AllGreen", "绿一色", 88),
    fan("NineGates", "九莲宝灯", 88),
    fan("FourKongs", "四杠", 88),
    fan("SevenConsecutivePairs", "连七对", 88),
    fan("ThirteenOrphans", "十三幺", 88),
    // 64 番
    fan("AllTerminals", "清幺九", 64),
    fan("SmallFourWinds", "小四喜", 64),
    fan("SmallThreeDragons", "小三元", 64),
    fan("AllHonors", "字一色", 64),
    fan("FourConcealedPungs", "四暗刻", 64),
    fan("OneSuitDoubleDragon", "一色双龙会", 64),
    // 48 番
    fan("QuadrupleChow", "一色四同顺", 48),
    fan("FourConsecutivePungs", "一色四节高", 48),
    // 32 番
    fan("FourStepChow", "一色四步高", 32),
    fan("ThreeKongs", "三杠", 32),
    fan("AllTerminalsHonors", "混幺九", 32),
    // 24 番
    fan("SevenPairs", "七对", 24),
    fan("SevenHonors", "七星不靠", 24),
    fan("AllEvenPungs", "全双刻", 24),
    fan("FullFlush", "清一色", 24),
    fan("PureTripleChow", "一色三同顺", 24),
    fan("PureShiftedPungs", "一色三节高", 24),
    fan("UpperTiles", "全大", 24),
    fan("MiddleTiles", "全中", 24),
    fan("LowerTiles", "全小", 24),
    // 16 番
    fan("PureStraight", "清龙", 16),
    fan("ThreeSuitDoubleDragon", "三色双龙会", 16),
    fan("PureShiftedChows", "一色三步高", 16),
    fan("AllFives", "全带五", 16),
    fan("TriplePung", "三同刻", 16),
    fan("ThreeConcealedPungs", "三暗刻", 16),
    // 12 番
    fan("LesserHonorsKnitted", "全不靠", 12),
    fan("KnittedStraight", "组合龙", 12),
    fan("BiggerThanFive", "大于五", 12),
    fan("SmallerThanFive", "小于五", 12),
    fan("ThreeWindPungs", "三风刻", 12),
    // 8 番
    fan("MixedStraight", "花龙", 8),
    fan("ReversibleTiles", "推不倒", 8),
    fan("MixedTripleChow", "三色三同顺", 8),
    fan("MixedShiftedPungs", "三色三节高", 8),
    fan("NoFan", "无番和", 8),
    fan("LastTileDraw", "妙手回春", 8),
    fan("LastTileDiscard", "海底捞月", 8),
    fan("KongBlossom", "杠上开花", 8),
    fan("RobbingKong", "抢杠和", 8),
    // 6 番
    fan("AllPungs", "碰碰和", 6),
    fan("HalfFlush", "混一色", 6),
    fan("MixedShiftedChows", "三色三步高", 6),
    fan("FiveGates", "五门齐", 6),
    fan("AllClaims", "全求人", 6),
    fan("TwoConcealedKongs", "双暗杠", 6),
    fan("TwoDragonPungs", "双箭刻", 6),
    // 4 番
    fan("TerminalHonorsEachSet", "全带幺", 4),
    fan("FullyConcealedSelfDraw", "不求人", 4),
    fan("TwoOpenKongs", "双明杠", 4),
    fan("LastTile", "和绝张", 4),
    // 2 番
    fan("DragonPung", "箭刻", 2),
    fan("SeatWind", "门风刻", 2),
    fan("RoundWind", "圈风刻", 2),
    fan("ConcealedHand", "门前清", 2),
    fan("AllChows", "平和", 2),
    fan("TileHog", "四归一", 2),
    fan("DoublePung", "双同刻", 2),
    fan("TwoConcealedPungs", "双暗刻", 2),
    fan("ConcealedKong", "暗杠", 2),
    fan("AllSimples", "断幺", 2),
    // 1 番
    fan("PureDoubleChow", "一般高", 1),
    fan("MixedDoubleChow", "喜相逢", 1),
    fan("ShortStraight", "连六", 1),
    fan("TwoTerminalChows", "老少副", 1),
    fan("TerminalPung", "幺九刻", 1),
    fan("OpenKong", "明杠", 1),
    fan("OneVoidedSuit", "缺一门", 1),
    fan("NoHonors", "无字", 1),
    fan("EdgeWait", "边张", 1),
    fan("ClosedWait", "坎张", 1),
    fan("SingleWait", "单钓将", 1),
    fan("SelfDrawn", "自摸", 1),
    fan("Flower", "花牌", 1),
];

/// 按 id 从番表取番种；判定函数不得内联番值。
fn spec(id: &str) -> FanSpec {
    FAN_TABLE
        .iter()
        .find(|item| item.id == id)
        .copied()
        .unwrap_or_else(|| panic!("番表缺少番种：{id}"))
}

#[derive(Clone, PartialEq, Eq, Debug)]
struct Fan {
    id: &'static str,
    name: &'static str,
    value: u16,
}

fn fan_of(id: &'static str) -> Fan {
    let spec = spec(id);
    Fan {
        id: spec.id,
        name: spec.name,
        value: spec.value,
    }
}

impl ScoringEngine for McrEngine {
    fn id(&self) -> &'static str {
        "mcr"
    }

    fn score(
        &self,
        shape: &WinningShape,
        score_ctx: &ScoreContext,
    ) -> Result<Vec<ScoreResult>, Error> {
        let mcr_ctx = McrContext {
            self_draw: shape.self_draw,
            ..self.context
        };
        let fans = collect_fans(shape, mcr_ctx, score_ctx);
        let mut selected = select_max_weight(fans);
        if selected.is_empty() {
            selected.push(fan_of("NoFan"));
        }
        let total: u16 = selected.iter().map(|item| item.value).sum();

        Ok(vec![ScoreResult {
            engine: "mcr",
            patterns: selected
                .into_iter()
                .map(|item| PatternHit::new(item.id, item.name, item.value))
                .collect(),
            fan: total,
            minipoints: None,
            points: None,
        }])
    }
}

fn collect_fans(shape: &WinningShape, ctx: McrContext, score: &ScoreContext) -> Vec<Fan> {
    let mut fans = Vec::new();
    let tiles = shape.all_tiles();
    let suits = shape.suits_used();
    let suit_count = suits.iter().filter(|used| **used).count();
    let melds = shape.melds();
    let kotsu = shape.pung_kinds();
    let kans = shape.kan_count();
    let concealed_kotsu = shape.concealed_pung_count();
    let is_seven_pairs = shape.is_seven_pairs();
    let is_thirteen_orphans = shape.is_thirteen_orphans();
    let is_concealed = shape.is_concealed();
    let all_tiles =
        |predicate: &dyn Fn(TileKind) -> bool| tiles.iter().all(|tile| predicate(tile.kind()));
    let mut push = |item: Fan| fans.push(item);

    // ===== 88 番 =====
    if kotsu.iter().filter(|kind| kind.is_wind()).count() == 4 {
        push(fan_of("BigFourWinds"));
    }
    if kotsu.iter().filter(|kind| kind.is_dragon()).count() == 3 {
        push(fan_of("BigThreeDragons"));
    }
    if all_tiles(&|kind| {
        (kind.suit() == Suit::Bamboo && matches!(kind.rank(), 2 | 3 | 4 | 6 | 8))
            || (kind.is_honor() && kind.rank() == 6)
    }) {
        push(fan_of("AllGreen"));
    }
    if is_pure_nine_gates(shape) {
        push(fan_of("NineGates"));
    }
    if kans == 4 {
        push(fan_of("FourKongs"));
    }
    if is_seven_consecutive_pairs(shape) {
        push(fan_of("SevenConsecutivePairs"));
    }
    if is_thirteen_orphans {
        push(fan_of("ThirteenOrphans"));
    }

    // ===== 64 番 =====
    if all_tiles(&|kind| kind.is_terminal()) {
        push(fan_of("AllTerminals"));
    }
    let wind_kotsu = kotsu.iter().filter(|kind| kind.is_wind()).count();
    if wind_kotsu == 3 && shape.pair_kind().is_some_and(|kind| kind.is_wind()) {
        push(fan_of("SmallFourWinds"));
    }
    let dragon_kotsu = kotsu.iter().filter(|kind| kind.is_dragon()).count();
    if dragon_kotsu == 2 && shape.pair_kind().is_some_and(|kind| kind.is_dragon()) {
        push(fan_of("SmallThreeDragons"));
    }
    if all_tiles(&|kind| kind.is_honor()) {
        push(fan_of("AllHonors"));
    }
    if concealed_kotsu == 4 {
        push(fan_of("FourConcealedPungs"));
    }
    if is_one_suit_double_dragon(shape) {
        push(fan_of("OneSuitDoubleDragon"));
    }

    // ===== 48 番 =====
    if is_four_identical_chows(shape) {
        push(fan_of("QuadrupleChow"));
    }
    if is_four_consecutive_pungs(shape) {
        push(fan_of("FourConsecutivePungs"));
    }

    // ===== 32 番 =====
    if is_four_step_chows(shape) {
        push(fan_of("FourStepChow"));
    }
    if kans == 3 {
        push(fan_of("ThreeKongs"));
    }
    if all_tiles(&|kind| kind.is_terminal_or_honor()) && !all_tiles(&|kind| kind.is_terminal()) {
        push(fan_of("AllTerminalsHonors"));
    }

    // ===== 24 番 =====
    if is_seven_pairs {
        push(fan_of("SevenPairs"));
    }
    if !is_seven_pairs && shape.is_all_pungs() && all_tiles(&|kind| kind.rank() % 2 == 0) {
        push(fan_of("AllEvenPungs"));
    }
    if suit_count == 1 && !shape.has_honor() && !is_thirteen_orphans {
        push(fan_of("FullFlush"));
    }
    if is_three_identical_chows(shape) {
        push(fan_of("PureTripleChow"));
    }
    if is_three_consecutive_pungs(shape) {
        push(fan_of("PureShiftedPungs"));
    }
    if all_tiles(&|kind| kind.rank() >= 7 && !kind.is_honor()) && !shape.has_honor() {
        push(fan_of("UpperTiles"));
    }
    if all_tiles(&|kind| matches!(kind.rank(), 4..=6) && !kind.is_honor()) && !shape.has_honor() {
        push(fan_of("MiddleTiles"));
    }
    if all_tiles(&|kind| kind.rank() <= 3 && !kind.is_honor()) && !shape.has_honor() {
        push(fan_of("LowerTiles"));
    }

    // ===== 16 番 =====
    if is_pure_straight(shape) {
        push(fan_of("PureStraight"));
    }
    if is_three_suit_double_dragon(shape) {
        push(fan_of("ThreeSuitDoubleDragon"));
    }
    if is_three_step_chows(shape) {
        push(fan_of("PureShiftedChows"));
    }
    if melds
        .iter()
        .all(|meld| meld.tiles().iter().any(|tile| tile.kind().rank() == 5))
        && shape.pair_kind().is_some_and(|kind| kind.rank() == 5)
    {
        push(fan_of("AllFives"));
    }
    if is_three_suited_pungs(shape) {
        push(fan_of("TriplePung"));
    }
    if concealed_kotsu == 3 {
        push(fan_of("ThreeConcealedPungs"));
    }

    // ===== 12 番 =====
    if all_tiles(&|kind| kind.rank() >= 6 && !kind.is_honor()) && !shape.has_honor() {
        push(fan_of("BiggerThanFive"));
    }
    if all_tiles(&|kind| kind.rank() <= 4 && !kind.is_honor()) && !shape.has_honor() {
        push(fan_of("SmallerThanFive"));
    }
    if wind_kotsu == 3 {
        push(fan_of("ThreeWindPungs"));
    }

    // ===== 8 番 =====
    if is_mixed_straight(shape) {
        push(fan_of("MixedStraight"));
    }
    if all_tiles(&is_reversible_tile) {
        push(fan_of("ReversibleTiles"));
    }
    if is_three_suited_chows(shape) {
        push(fan_of("MixedTripleChow"));
    }
    if is_mixed_shifted_pungs(shape) {
        push(fan_of("MixedShiftedPungs"));
    }
    if ctx.after_kan {
        push(fan_of("KongBlossom"));
    }
    if ctx.robbing_kan {
        push(fan_of("RobbingKong"));
    }
    if ctx.last_tile {
        if ctx.self_draw {
            push(fan_of("LastTileDraw"));
        } else {
            push(fan_of("LastTileDiscard"));
        }
    }

    // ===== 6 番 =====
    if !is_seven_pairs && shape.is_all_pungs() && !is_thirteen_orphans {
        push(fan_of("AllPungs"));
    }
    if suit_count == 1 && shape.has_honor() {
        push(fan_of("HalfFlush"));
    }
    if is_mixed_shifted_chows(shape) {
        push(fan_of("MixedShiftedChows"));
    }
    if has_five_gates(shape) {
        push(fan_of("FiveGates"));
    }
    if melds.iter().all(|meld| !meld.tiles().is_empty())
        && !shape.self_draw
        && shape.wait == Wait::Pair
        && melds
            .iter()
            .all(|meld| meld.source == mahjong_core::MeldSource::Melded)
    {
        push(fan_of("AllClaims"));
    }
    let double_ankan = melds
        .iter()
        .filter(|meld| meld.kind == mahjong_core::MeldSlotKind::ConcealedKong)
        .count();
    if double_ankan == 2 {
        push(fan_of("TwoConcealedKongs"));
    }
    if dragon_kotsu == 2 {
        push(fan_of("TwoDragonPungs"));
    }

    // ===== 4 番 =====
    if melds.iter().all(|meld| {
        meld.tiles()
            .iter()
            .any(|tile| tile.kind().is_terminal_or_honor())
    }) && shape
        .pair_kind()
        .is_some_and(|kind| kind.is_terminal_or_honor())
    {
        push(fan_of("TerminalHonorsEachSet"));
    }
    if is_concealed && ctx.self_draw {
        push(fan_of("FullyConcealedSelfDraw"));
    }
    let open_kans = melds
        .iter()
        .filter(|meld| meld.kind == mahjong_core::MeldSlotKind::Kong)
        .count();
    if open_kans == 2 {
        push(fan_of("TwoOpenKongs"));
    }
    if ctx.last_copy {
        push(fan_of("LastTile"));
    }

    // ===== 2 番 =====
    if dragon_kotsu == 1 {
        push(fan_of("DragonPung"));
    }
    if let Some(seat) = score.seat_wind {
        if kotsu.contains(&seat) {
            push(fan_of("SeatWind"));
        }
    }
    if let Some(round) = score.round_wind {
        if kotsu.contains(&round) {
            push(fan_of("RoundWind"));
        }
    }
    if is_concealed && !ctx.self_draw {
        push(fan_of("ConcealedHand"));
    }
    if is_pinfu_mcr(shape) {
        push(fan_of("AllChows"));
    }
    if is_four_of_a_kind(shape) {
        push(fan_of("TileHog"));
    }
    if is_two_suited_pungs(shape) {
        push(fan_of("DoublePung"));
    }
    if concealed_kotsu >= 2 {
        push(fan_of("TwoConcealedPungs"));
    }
    let ankan = melds
        .iter()
        .filter(|meld| meld.kind == mahjong_core::MeldSlotKind::ConcealedKong)
        .count();
    if ankan == 1 {
        push(fan_of("ConcealedKong"));
    }
    if shape.is_all_simple() {
        push(fan_of("AllSimples"));
    }

    // ===== 1 番 =====
    if has_identical_chows(shape, 2) {
        push(fan_of("PureDoubleChow"));
    }
    if is_mixed_double_chow(shape) {
        push(fan_of("MixedDoubleChow"));
    }
    if is_short_straight(shape) {
        push(fan_of("ShortStraight"));
    }
    if is_two_terminal_chows(shape) {
        push(fan_of("TwoTerminalChows"));
    }
    if kotsu.iter().any(|kind| kind.is_terminal_or_honor()) {
        push(fan_of("TerminalPung"));
    }
    if open_kans >= 1 {
        push(fan_of("OpenKong"));
    }
    if suit_count <= 2 {
        push(fan_of("OneVoidedSuit"));
    }
    if !shape.has_honor() {
        push(fan_of("NoHonors"));
    }
    match shape.wait {
        Wait::Edge => push(fan_of("EdgeWait")),
        Wait::Inside => push(fan_of("ClosedWait")),
        Wait::Pair => push(fan_of("SingleWait")),
        _ => {}
    }
    if ctx.self_draw {
        push(fan_of("SelfDrawn"));
    }

    fans
}

// ===== 形状判定辅助 =====

fn is_pure_nine_gates(shape: &WinningShape) -> bool {
    if !shape.is_concealed() || !shape.decomposition.is_standard() || shape.has_honor() {
        return false;
    }
    let counts = shape.kind_counts();
    let mut used_suit = None;
    for suit in 0..3 {
        let total: u8 = counts[suit * 9..suit * 9 + 9].iter().sum();
        if total == 0 {
            continue;
        }
        if total != 14 || used_suit.is_some() {
            return false;
        }
        used_suit = Some(suit);
    }
    let Some(base) = used_suit.map(|suit| suit * 9) else {
        return false;
    };
    counts[base] >= 3 && counts[base + 8] >= 3 && (1..8).all(|offset| counts[base + offset] >= 1)
}

fn is_seven_consecutive_pairs(shape: &WinningShape) -> bool {
    let Decomposition::SevenPairs { pairs } = &shape.decomposition else {
        return false;
    };
    if pairs.len() != 7 || pairs.iter().any(|tile| tile.kind().is_honor()) {
        return false;
    }
    let suit = pairs[0].kind().suit();
    if pairs.iter().any(|tile| tile.kind().suit() != suit) {
        return false;
    }
    let mut ranks: Vec<u8> = pairs.iter().map(|tile| tile.kind().rank()).collect();
    ranks.sort_unstable();
    ranks.windows(2).all(|window| window[1] == window[0] + 1)
}

fn is_one_suit_double_dragon(shape: &WinningShape) -> bool {
    if !shape.decomposition.is_standard() || shape.has_honor() {
        return false;
    }
    let chows = shape.chow_starts();
    if chows.len() != 4 {
        return false;
    }
    let suit = chows[0].0;
    if chows.iter().any(|(other, _)| *other != suit) {
        return false;
    }
    let mut ranks: Vec<u8> = chows.iter().map(|(_, rank)| *rank).collect();
    ranks.sort_unstable();
    ranks == vec![1, 1, 7, 7]
        && shape
            .pair_kind()
            .is_some_and(|kind| kind.rank() == 5 && kind.suit() == suit)
}

fn is_four_identical_chows(shape: &WinningShape) -> bool {
    has_identical_chows(shape, 4)
}

fn has_identical_chows(shape: &WinningShape, need: usize) -> bool {
    let mut counts: Vec<((Suit, u8), usize)> = Vec::new();
    for key in shape.chow_starts() {
        if let Some(entry) = counts.iter_mut().find(|(existing, _)| *existing == key) {
            entry.1 += 1;
        } else {
            counts.push((key, 1));
        }
    }
    counts.iter().any(|(_, count)| *count >= need)
}

fn is_four_consecutive_pungs(shape: &WinningShape) -> bool {
    consecutive_pungs(shape, 4, 1)
}

fn is_three_consecutive_pungs(shape: &WinningShape) -> bool {
    consecutive_pungs(shape, 3, 1)
}

fn consecutive_pungs(shape: &WinningShape, need: usize, step: u8) -> bool {
    let kotsu = shape.pung_kinds();
    if kotsu.len() < need || kotsu.iter().any(|kind| !kind.suit().is_suited()) {
        return false;
    }
    let suit = kotsu[0].suit();
    if kotsu.iter().any(|kind| kind.suit() != suit) {
        return false;
    }
    let mut ranks: Vec<u8> = kotsu.iter().map(|kind| kind.rank()).collect();
    ranks.sort_unstable();
    ranks
        .windows(need)
        .any(|window| window.windows(2).all(|pair| pair[1] == pair[0] + step))
}

fn is_four_step_chows(shape: &WinningShape) -> bool {
    step_chows(shape, 4)
}

fn is_three_step_chows(shape: &WinningShape) -> bool {
    step_chows(shape, 3)
}

fn step_chows(shape: &WinningShape, need: usize) -> bool {
    let chows = shape.chow_starts();
    if chows.len() < need {
        return false;
    }
    let suit = chows[0].0;
    if chows.iter().any(|(other, _)| *other != suit) {
        return false;
    }
    let mut ranks: Vec<u8> = chows.iter().map(|(_, rank)| *rank).collect();
    ranks.sort_unstable();
    for step in [1u8, 2u8] {
        if ranks
            .windows(need)
            .any(|window| window.windows(2).all(|pair| pair[1] == pair[0] + step))
        {
            return true;
        }
    }
    false
}

fn is_pure_straight(shape: &WinningShape) -> bool {
    for suit in Suit::SUITED {
        let starts: Vec<u8> = shape
            .chow_starts()
            .into_iter()
            .filter(|(other, _)| *other == suit)
            .map(|(_, rank)| rank)
            .collect();
        if starts.contains(&1) && starts.contains(&4) && starts.contains(&7) {
            return true;
        }
    }
    false
}

fn is_mixed_straight(shape: &WinningShape) -> bool {
    let chows = shape.chow_starts();
    for first in Suit::SUITED {
        for second in Suit::SUITED {
            for third in Suit::SUITED {
                if first == second || second == third || first == third {
                    continue;
                }
                if chows.contains(&(first, 1))
                    && chows.contains(&(second, 4))
                    && chows.contains(&(third, 7))
                {
                    return true;
                }
            }
        }
    }
    false
}

fn is_three_suit_double_dragon(shape: &WinningShape) -> bool {
    let chows = shape.chow_starts();
    if chows.len() != 4 || shape.has_honor() {
        return false;
    }
    for pair_suit in Suit::SUITED {
        let others = Suit::SUITED
            .into_iter()
            .filter(|suit| *suit != pair_suit)
            .collect::<Vec<_>>();
        if others.len() != 2 {
            continue;
        }
        let pair_ok = shape
            .pair_kind()
            .is_some_and(|kind| kind.rank() == 5 && kind.suit() == pair_suit);
        if !pair_ok {
            continue;
        }
        if others
            .iter()
            .all(|suit| chows.contains(&(*suit, 1)) && chows.contains(&(*suit, 7)))
        {
            return true;
        }
    }
    false
}

fn is_three_identical_chows(shape: &WinningShape) -> bool {
    has_identical_chows(shape, 3)
}

fn is_three_suited_chows(shape: &WinningShape) -> bool {
    for rank in 1..=7u8 {
        let mut suits = [false; 3];
        for (suit, start) in shape.chow_starts() {
            if start == rank {
                suits[suit.index() as usize] = true;
            }
        }
        if suits.iter().all(|used| *used) {
            return true;
        }
    }
    false
}

fn is_mixed_shifted_chows(shape: &WinningShape) -> bool {
    let chows = shape.chow_starts();
    for step in [1u8, 2u8] {
        for start in 1..=7u8 {
            if start + 2 * step > 7 {
                continue;
            }
            for a in Suit::SUITED {
                for b in Suit::SUITED {
                    for c in Suit::SUITED {
                        if a == b || b == c || a == c {
                            continue;
                        }
                        if chows.contains(&(a, start))
                            && chows.contains(&(b, start + step))
                            && chows.contains(&(c, start + 2 * step))
                        {
                            return true;
                        }
                    }
                }
            }
        }
    }
    false
}

fn is_three_suited_pungs(shape: &WinningShape) -> bool {
    for rank in 1..=9u8 {
        let mut suits = [false; 3];
        for kind in shape.pung_kinds() {
            if kind.rank() == rank && kind.suit().is_suited() {
                suits[kind.suit().index() as usize] = true;
            }
        }
        if suits.iter().all(|used| *used) {
            return true;
        }
    }
    false
}

fn is_two_suited_pungs(shape: &WinningShape) -> bool {
    for rank in 1..=9u8 {
        let mut count = 0;
        for kind in shape.pung_kinds() {
            if kind.rank() == rank && kind.suit().is_suited() {
                count += 1;
            }
        }
        if count >= 2 {
            return true;
        }
    }
    false
}

fn is_mixed_shifted_pungs(shape: &WinningShape) -> bool {
    let kotsu = shape.pung_kinds();
    for start in 1..=7u8 {
        for a in Suit::SUITED {
            for b in Suit::SUITED {
                for c in Suit::SUITED {
                    if a == b || b == c || a == c {
                        continue;
                    }
                    if kotsu.contains(&TileKind::from_parts(a, start).unwrap())
                        && kotsu.contains(&TileKind::from_parts(b, start + 1).unwrap())
                        && kotsu.contains(&TileKind::from_parts(c, start + 2).unwrap())
                    {
                        return true;
                    }
                }
            }
        }
    }
    false
}

fn has_five_gates(shape: &WinningShape) -> bool {
    let mut winds = false;
    let mut dragons = false;
    for tile in shape.all_tiles() {
        if tile.kind().is_wind() {
            winds = true;
        }
        if tile.kind().is_dragon() {
            dragons = true;
        }
    }
    let suits = shape.suits_used();
    suits.iter().all(|used| *used) && winds && dragons
}

fn is_pinfu_mcr(shape: &WinningShape) -> bool {
    if !shape.decomposition.is_standard()
        || !shape.melds().iter().all(|meld| meld.is_chow())
        || shape.wait != Wait::TwoSided
    {
        return false;
    }
    let Some(pair) = shape.pair_kind() else {
        return false;
    };
    !pair.is_dragon() && !pair.is_wind()
}

fn is_four_of_a_kind(shape: &WinningShape) -> bool {
    let counts = shape.kind_counts();
    let kan_kinds: Vec<TileKind> = shape
        .melds()
        .iter()
        .filter(|meld| meld.is_kong())
        .map(|meld| meld.tile.kind())
        .collect();
    (0..34).any(|index| {
        counts[index] == 4 && !kan_kinds.contains(&TileKind::from_index(index as u8).unwrap())
    })
}

fn is_mixed_double_chow(shape: &WinningShape) -> bool {
    let chows = shape.chow_starts();
    for rank in 1..=7u8 {
        let mut suits = 0;
        for suit in Suit::SUITED {
            if chows.contains(&(suit, rank)) {
                suits += 1;
            }
        }
        if suits >= 2 {
            return true;
        }
    }
    false
}

fn is_short_straight(shape: &WinningShape) -> bool {
    for suit in Suit::SUITED {
        let starts: Vec<u8> = shape
            .chow_starts()
            .into_iter()
            .filter(|(other, _)| *other == suit)
            .map(|(_, rank)| rank)
            .collect();
        if (starts.contains(&1) && starts.contains(&4))
            || (starts.contains(&4) && starts.contains(&7))
        {
            return true;
        }
    }
    false
}

fn is_two_terminal_chows(shape: &WinningShape) -> bool {
    for suit in Suit::SUITED {
        let starts: Vec<u8> = shape
            .chow_starts()
            .into_iter()
            .filter(|(other, _)| *other == suit)
            .map(|(_, rank)| rank)
            .collect();
        if starts.contains(&1) && starts.contains(&7) {
            return true;
        }
    }
    false
}

fn is_reversible_tile(kind: TileKind) -> bool {
    match kind.suit() {
        Suit::Dots => true,
        Suit::Bamboo => matches!(kind.rank(), 2 | 4 | 5 | 6 | 8 | 9),
        Suit::Honor => kind.rank() == 7,
        _ => false,
    }
}

/// 不重复原则：互斥番种不能同时计入。
const CONFLICTS: &[(&str, &str)] = &[
    ("BigFourWinds", "ThreeWindPungs"),
    ("BigFourWinds", "SeatWind"),
    ("BigFourWinds", "TerminalPung"),
    ("BigThreeDragons", "TwoDragonPungs"),
    ("BigThreeDragons", "DragonPung"),
    ("SmallThreeDragons", "TwoDragonPungs"),
    ("SmallThreeDragons", "DragonPung"),
    ("SmallFourWinds", "ThreeWindPungs"),
    ("AllGreen", "HalfFlush"),
    ("NineGates", "FullFlush"),
    ("NineGates", "NoHonors"),
    ("NineGates", "ConcealedHand"),
    ("FullFlush", "NoHonors"),
    ("FullFlush", "OneVoidedSuit"),
    ("HalfFlush", "OneVoidedSuit"),
    ("AllTerminals", "AllTerminalsHonors"),
    ("AllTerminals", "AllPungs"),
    ("AllTerminals", "TerminalPung"),
    ("QuadrupleChow", "PureTripleChow"),
    ("QuadrupleChow", "PureDoubleChow"),
    ("FourConsecutivePungs", "PureShiftedPungs"),
    ("PureTripleChow", "PureDoubleChow"),
    ("PureShiftedPungs", "PureDoubleChow"),
    ("FourKongs", "ThreeKongs"),
    ("FourKongs", "TwoConcealedKongs"),
    ("FourKongs", "TwoOpenKongs"),
    ("ThreeKongs", "TwoConcealedKongs"),
    ("ThreeKongs", "TwoOpenKongs"),
    ("ThreeKongs", "ConcealedKong"),
    ("ThreeKongs", "OpenKong"),
    ("TwoConcealedKongs", "ConcealedKong"),
    ("TwoOpenKongs", "OpenKong"),
    ("SevenPairs", "AllPungs"),
    ("SevenPairs", "ConcealedHand"),
    ("SevenPairs", "AllChows"),
    ("AllPungs", "AllChows"),
    ("AllPungs", "ConcealedHand"),
    ("FullFlush", "AllChows"),
    ("FullFlush", "AllPungs"),
    ("AllTerminalsHonors", "AllPungs"),
    ("AllTerminalsHonors", "TerminalPung"),
    ("AllHonors", "AllPungs"),
    ("AllHonors", "TerminalPung"),
    ("AllHonors", "HalfFlush"),
    ("AllHonors", "NoHonors"),
    ("AllTerminalsHonors", "AllHonors"),
    ("LesserHonorsKnitted", "AllChows"),
    ("SevenHonors", "LesserHonorsKnitted"),
    ("KnittedStraight", "AllChows"),
    ("BiggerThanFive", "AllSimples"),
    ("SmallerThanFive", "AllSimples"),
    ("UpperTiles", "AllSimples"),
    ("MiddleTiles", "AllSimples"),
    ("LowerTiles", "AllSimples"),
    ("AllFives", "AllSimples"),
    ("FullFlush", "BiggerThanFive"),
    ("FullFlush", "SmallerThanFive"),
    ("FullFlush", "UpperTiles"),
    ("FullFlush", "MiddleTiles"),
    ("FullFlush", "LowerTiles"),
    ("FullFlush", "AllFives"),
    ("FullFlush", "TileHog"),
    ("ConcealedHand", "AllChows"),
    ("ConcealedHand", "FullyConcealedSelfDraw"),
    ("SelfDrawn", "FullyConcealedSelfDraw"),
    ("AllChows", "TerminalPung"),
];

fn select_max_weight(fans: Vec<Fan>) -> Vec<Fan> {
    let mut fans = fans;
    fans.sort_by_key(|item| std::cmp::Reverse(item.value));
    fans.dedup_by_key(|item| item.id);

    let n = fans.len();
    if n > 20 {
        // 防御性兜底：按价值贪心，避免指数爆炸。
        let mut selected: Vec<Fan> = Vec::new();
        for item in fans {
            if !selected.iter().any(|chosen| conflicts(chosen.id, item.id)) {
                selected.push(item);
            }
        }
        return selected;
    }

    let mut best: Vec<Fan> = Vec::new();
    let mut best_value = 0;
    let mut current: Vec<Fan> = Vec::new();

    fn dfs(
        index: usize,
        fans: &[Fan],
        current: &mut Vec<Fan>,
        best: &mut Vec<Fan>,
        best_value: &mut u16,
    ) {
        if index == fans.len() {
            let value: u16 = current.iter().map(|item| item.value).sum();
            if value > *best_value {
                *best_value = value;
                *best = current.clone();
            }
            return;
        }
        let item = &fans[index];
        let upper: u16 = current.iter().map(|entry| entry.value).sum::<u16>()
            + fans[index..].iter().map(|entry| entry.value).sum::<u16>();
        if upper <= *best_value {
            return;
        }
        if !current.iter().any(|chosen| conflicts(chosen.id, item.id)) {
            current.push(item.clone());
            dfs(index + 1, fans, current, best, best_value);
            current.pop();
        }
        dfs(index + 1, fans, current, best, best_value);
    }

    dfs(0, &fans, &mut current, &mut best, &mut best_value);
    best
}

fn conflicts(left: &str, right: &str) -> bool {
    CONFLICTS
        .iter()
        .any(|(a, b)| (*a == left && *b == right) || (*a == right && *b == left))
}
