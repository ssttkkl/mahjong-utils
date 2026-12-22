//! 日麻计分：役种、符与点数。
//!
//! 语义对齐 冻结基线实现：
//! `hora/HoraOptions.kt`（规则选项）、`hanhu/HanHuOptions.kt`（计值选项）、
//! `patterns/Yakus.kt`（役种表与额外役种）、
//! `hora/helpers/{CalcYaku,CalcHan,CalcHu,CalcPoint}.kt`（判定与计值）、
//! `hanhu/PointByHanHu.kt`（番符点数表）。

use mahjong_core::decompose::{Decomposition, Wait, WinningShape};
use mahjong_core::tile::Suit;
use mahjong_core::{Error, PatternHit, Points, ScoreContext, ScoreResult, ScoringEngine};

/// 日麻规则选项，对应 冻结基线 `WinningHandOptions`。
///
/// 每个开关只影响其声明的环节：`unlimited_points` 影响役种复合与点数封顶，
/// `allow_open_all_simples` 影响断幺，`double_wind_pair_four_fu` 只影响符数，
/// `round_up_mangan` / `counted_limit` 只影响点数档位，
/// `multiple_limits` 影响大四喜、四暗刻单骑、国士十三面、纯正九莲的番值，
/// `compound_limits` 影响多役满的合并方式，`ron_winning_pung_open` 只影响荣和双碰完成刻子的明暗与符数。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WinningHandOptions {
    /// 是否为青天井规则：点数不封顶，役满与普通役种复合。
    pub unlimited_points: bool,
    /// 是否允许食断。
    pub allow_open_all_simples: bool,
    /// 连风雀头是否记 4 符（false 时记 2 符）。
    pub double_wind_pair_four_fu: bool,
    /// 是否有切上满贯。
    pub round_up_mangan: bool,
    /// 是否有累计役满（false 时除役满牌型外最高三倍满）。
    pub counted_limit: bool,
    /// 是否有多倍役满。
    pub multiple_limits: bool,
    /// 是否有复合役满（false 时只取单一时值最高的役满）。
    pub compound_limits: bool,
    /// 是否允许无役和牌。默认 `false`，高层入口会返回 `NoYaku`。
    pub allow_no_yaku: bool,
    /// 荣和双碰时，和牌张完成的那副刻子是否按明刻计符（默认 `true`）。
    /// `false` 时该刻子按暗刻计符并计入暗刻；符数与三暗刻/四暗刻读同一开关。
    pub ron_winning_pung_open: bool,
}

impl WinningHandOptions {
    /// 在冻结基线默认值上增加 `allow_no_yaku = false`。
    pub const DEFAULT: WinningHandOptions = WinningHandOptions {
        unlimited_points: false,
        allow_open_all_simples: true,
        double_wind_pair_four_fu: true,
        round_up_mangan: false,
        counted_limit: true,
        multiple_limits: true,
        compound_limits: true,
        allow_no_yaku: false,
        ron_winning_pung_open: true,
    };

    /// 冻结基线 `WinningHandOptions.hanHuOptions`：计值只取这三个开关。
    pub fn point_options(self) -> PointOptions {
        PointOptions {
            unlimited_points: self.unlimited_points,
            round_up_mangan: self.round_up_mangan,
            counted_limit: self.counted_limit,
        }
    }
}

impl Default for WinningHandOptions {
    fn default() -> WinningHandOptions {
        WinningHandOptions::DEFAULT
    }
}

/// 日麻规则配置：承载 [`WinningHandOptions`] 的九个开关，是 `riichi.*` 配置键的实体。
///
/// 默认值与 [`WinningHandOptions::DEFAULT`] 逐字段相等；`to_options` / `from_options`
/// 是双向映射，不改变任何判定语义。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RiichiConfig {
    /// 青天井：点数不封顶，役满与普通役种复合。
    pub unlimited_points: bool,
    /// 是否允许食断。
    pub allow_open_all_simples: bool,
    /// 连风雀头是否记 4 符。
    pub double_wind_pair_four_fu: bool,
    /// 是否有切上满贯。
    pub round_up_mangan: bool,
    /// 是否有累计役满。
    pub counted_limit: bool,
    /// 是否有多倍役满。
    pub multiple_limits: bool,
    /// 是否有复合役满。
    pub compound_limits: bool,
    /// 是否允许无役和牌。
    pub allow_no_yaku: bool,
    /// 荣和双碰完成的刻子是否按明刻计符并排除出暗刻。
    pub ron_winning_pung_open: bool,
}

impl RiichiConfig {
    /// 由现有规则选项构造配置。
    pub fn from_options(options: WinningHandOptions) -> RiichiConfig {
        RiichiConfig {
            unlimited_points: options.unlimited_points,
            allow_open_all_simples: options.allow_open_all_simples,
            double_wind_pair_four_fu: options.double_wind_pair_four_fu,
            round_up_mangan: options.round_up_mangan,
            counted_limit: options.counted_limit,
            multiple_limits: options.multiple_limits,
            compound_limits: options.compound_limits,
            allow_no_yaku: options.allow_no_yaku,
            ron_winning_pung_open: options.ron_winning_pung_open,
        }
    }

    /// 转换回现有规则选项。
    pub fn to_options(self) -> WinningHandOptions {
        WinningHandOptions {
            unlimited_points: self.unlimited_points,
            allow_open_all_simples: self.allow_open_all_simples,
            double_wind_pair_four_fu: self.double_wind_pair_four_fu,
            round_up_mangan: self.round_up_mangan,
            counted_limit: self.counted_limit,
            multiple_limits: self.multiple_limits,
            compound_limits: self.compound_limits,
            allow_no_yaku: self.allow_no_yaku,
            ron_winning_pung_open: self.ron_winning_pung_open,
        }
    }
}

impl Default for RiichiConfig {
    fn default() -> RiichiConfig {
        RiichiConfig::from_options(WinningHandOptions::DEFAULT)
    }
}

/// 计值选项，对应 冻结基线 `PointOptions`。
///
/// 只包含影响点数档位的开关；`WinningHandOptions::point_options` 负责投影。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PointOptions {
    /// 是否为青天井规则：点数不封顶。
    pub unlimited_points: bool,
    /// 是否有切上满贯。
    pub round_up_mangan: bool,
    /// 是否有累计役满。
    pub counted_limit: bool,
}

impl PointOptions {
    /// 冻结基线 `PointOptions.Default`。
    pub const DEFAULT: PointOptions = PointOptions {
        unlimited_points: false,
        round_up_mangan: false,
        counted_limit: true,
    };
}

impl Default for PointOptions {
    fn default() -> PointOptions {
        PointOptions::DEFAULT
    }
}

/// 额外役种，对应 冻结基线 `Yakus.allExtraYaku` 的 9 个与手牌无关的役种。
///
/// 冻结基线 不校验这些役种的合法性，`hora()` 只按开关并入役种集合：
/// 役满（天和、地和）无论门清与否都进入役满集合，其余进入普通役种集合。
/// 副露降低的番数按 冻结基线 `Yaku.furoLoss` 在命中时扣除：
/// 立直 / 一发 / 两立直 / 天和 / 地和的降低值等于番数（副露时为 0 番），
/// 岭上 / 抢杠 / 海底 / 河底不降低。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ExtraPatterns {
    /// 立直。
    pub ready: bool,
    /// 一发。
    pub one_shot: bool,
    /// 岭上自摸。
    pub after_quad: bool,
    /// 抢杠。
    pub robbing_quad: bool,
    /// 海底捞月。
    pub last_draw: bool,
    /// 河底捞鱼。
    pub last_discard: bool,
    /// 两立直。
    pub wready: bool,
    /// 天和。
    pub heavenly_hand: bool,
    /// 地和。
    pub earthly_hand: bool,
}

impl ExtraPatterns {
    /// 全部 9 个额外役种。
    pub const ALL: ExtraPatterns = ExtraPatterns {
        ready: true,
        one_shot: true,
        after_quad: true,
        robbing_quad: true,
        last_draw: true,
        last_discard: true,
        wready: true,
        heavenly_hand: true,
        earthly_hand: true,
    };

    /// 命中的额外役满（冻结基线 `Yakus.allExtraYakuman`：天和、地和）。
    pub fn limit_hits(self, is_concealed: bool) -> Vec<PatternHit> {
        self.hits(is_concealed)
            .into_iter()
            .filter(|hit| is_limit_id(hit.id))
            .collect()
    }

    /// 命中的额外普通役种（`allExtraYaku - allExtraYakuman`）。
    pub fn common_hits(self, is_concealed: bool) -> Vec<PatternHit> {
        self.hits(is_concealed)
            .into_iter()
            .filter(|hit| !is_limit_id(hit.id))
            .collect()
    }

    /// 命中的全部额外役种。`is_concealed` 为 false 时按 冻结基线 `furoLoss` 降低番值。
    pub fn hits(self, is_concealed: bool) -> Vec<PatternHit> {
        let table: [(bool, &'static str, &'static str, u16, u16); 9] = [
            (self.ready, "Richi", "立直", 1, 1),
            (self.one_shot, "Ippatsu", "一发", 1, 1),
            (self.after_quad, "Rinshan", "岭上自摸", 1, 0),
            (self.robbing_quad, "Chankan", "抢杠", 1, 0),
            (self.last_draw, "Haitei", "海底捞月", 1, 0),
            (self.last_discard, "Houtei", "河底捞鱼", 1, 0),
            (self.wready, "WRichi", "两立直", 2, 2),
            (self.heavenly_hand, "Tenhou", "天和", 13, 13),
            (self.earthly_hand, "Chihou", "地和", 13, 13),
        ];

        let mut out = Vec::new();
        for (enabled, id, name, fan, furo_loss) in table {
            if !enabled {
                continue;
            }
            let value = if is_concealed {
                fan
            } else {
                fan.saturating_sub(furo_loss)
            };
            out.push(hit(id, name, value));
        }
        out
    }
}

/// 全部役满役种的稳定 id，对应 冻结基线 `Yakus.allYakuman`（含额外役满天和、地和）。
pub const LIMIT_IDS: [&str; 15] = [
    "Tenhou",
    "Chihou",
    "Kokushi",
    "Suanko",
    "Daisangen",
    "Tsuiso",
    "Shousushi",
    "Lyuiso",
    "Chinroto",
    "Sukantsu",
    "Churen",
    "Daisushi",
    "SuankoTanki",
    "ChurenNineWaiting",
    "KokushiThirteenWaiting",
];

/// 该 id 是否为役满役种（冻结基线 `Yaku.isYakuman`）。
pub fn is_limit_id(id: &str) -> bool {
    LIMIT_IDS.contains(&id)
}

/// 日麻计分引擎：规则选项 + 本次和牌的额外役种。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct RiichiEngine {
    /// 规则选项。
    pub options: WinningHandOptions,
    /// 额外役种（立直、一发、天和等与手牌无关的役种）。
    pub extra_patterns: ExtraPatterns,
}

impl RiichiEngine {
    /// 以规则选项构造引擎，额外役种为空。
    pub fn new(options: WinningHandOptions) -> RiichiEngine {
        RiichiEngine {
            options,
            extra_patterns: ExtraPatterns::default(),
        }
    }

    /// 追加额外役种。
    pub fn with_extra_patterns(mut self, extra_patterns: ExtraPatterns) -> RiichiEngine {
        self.extra_patterns = extra_patterns;
        self
    }
}

fn hit(id: &'static str, name: &'static str, value: u16) -> PatternHit {
    PatternHit::new(id, name, value)
}

impl ScoringEngine for RiichiEngine {
    fn id(&self) -> &'static str {
        "riichi"
    }

    fn score(&self, shape: &WinningShape, ctx: &ScoreContext) -> Result<Vec<ScoreResult>, Error> {
        if ctx.flower_count > 0 {
            return Err(Error::FlowersNotAllowed);
        }
        let options = self.options;
        let is_concealed = shape.is_concealed();

        // 役种判定：冻结基线 `calcYaku`。役满优先；青天井才保留普通役种。
        let mut patterns = detect_yakuman(shape, &options);
        patterns.extend(self.extra_patterns.limit_hits(is_concealed));
        if options.unlimited_points || patterns.is_empty() {
            patterns.extend(detect_common(shape, ctx, is_concealed, &options));
            patterns.extend(self.extra_patterns.common_hits(is_concealed));
        }

        // 番数：冻结基线 `calcHan`。宝牌只在青天井或“无役满且已有番数”时计入。
        let has_limit = patterns.iter().any(|item| is_limit_id(item.id));
        let summed: u32 = patterns.iter().map(|item| u32::from(item.fan)).sum();
        let fan: u32 = if has_limit && !options.unlimited_points && !options.compound_limits {
            u32::from(patterns.iter().map(|item| item.fan).max().unwrap_or(0))
        } else if options.unlimited_points || (!has_limit && summed > 0) {
            summed.saturating_add(ctx.bonus_tiles)
        } else {
            summed
        };
        let total = saturate_fan(fan);

        let minipoints = calc_minipoints(
            shape,
            ctx,
            is_concealed,
            options.double_wind_pair_four_fu,
            options.ron_winning_pung_open,
        );
        let points = calc_points(total, minipoints, options.point_options(), has_limit)?;

        Ok(vec![ScoreResult {
            engine: "riichi",
            patterns,
            fan: total,
            counted_fan: total,
            minimum_fan: None,
            minimum_fan_met: true,
            minipoints: Some(minipoints),
            points: Some(points),
        }])
    }
}

/// 番数超出 `u16` 时饱和（冻结基线侧为 `Int`；档位判定只看是否跨过阈值）。
fn saturate_fan(fan: u32) -> u16 {
    u16::try_from(fan).unwrap_or(u16::MAX)
}

fn detect_yakuman(shape: &WinningShape, options: &WinningHandOptions) -> Vec<PatternHit> {
    let mut out = Vec::new();
    let double = if options.multiple_limits { 26 } else { 13 };

    if let Decomposition::ThirteenOrphans { pair } = &shape.decomposition {
        if pair.kind() == shape.winning_tile.kind() {
            out.push(hit("KokushiThirteenWaiting", "国士无双十三面", double));
        } else {
            out.push(hit("Kokushi", "国士无双", 13));
        }
        return out;
    }

    let tiles = shape.all_tiles();
    let all_honors = tiles.iter().all(|tile| tile.kind().is_honor());
    let all_terminals = tiles.iter().all(|tile| tile.kind().is_terminal());
    let all_green = tiles.iter().all(|tile| {
        let kind = tile.kind();
        (kind.suit() == Suit::Bamboo && matches!(kind.rank(), 2 | 3 | 4 | 6 | 8))
            || (kind.is_honor() && kind.rank() == 6)
    });

    let kotsu = shape.pung_kinds();
    let dragon_kotsu = kotsu.iter().filter(|kind| kind.is_dragon()).count();
    let wind_kotsu = kotsu.iter().filter(|kind| kind.is_wind()).count();
    let concealed = shape.concealed_pung_count_with(options.ron_winning_pung_open);
    let kan = shape.kan_count();

    if concealed == 4 {
        if shape.wait == Wait::Pair {
            out.push(hit("SuankoTanki", "四暗刻单骑", double));
        } else {
            out.push(hit("Suanko", "四暗刻", 13));
        }
    }
    if dragon_kotsu == 3 {
        out.push(hit("Daisangen", "大三元", 13));
    }
    if all_honors {
        out.push(hit("Tsuiso", "字一色", 13));
    }
    if wind_kotsu == 4 {
        out.push(hit("Daisushi", "大四喜", double));
    } else if wind_kotsu == 3 && shape.pair_kind().is_some_and(|pair| pair.is_wind()) {
        out.push(hit("Shousushi", "小四喜", 13));
    }
    if all_green {
        out.push(hit("Lyuiso", "绿一色", 13));
    }
    if all_terminals {
        out.push(hit("Chinroto", "清老头", 13));
    }
    if kan == 4 {
        out.push(hit("Sukantsu", "四杠子", 13));
    }
    if let Some(pure) = chuuren(shape) {
        if pure {
            out.push(hit("ChurenNineWaiting", "纯正九莲宝灯", double));
        } else {
            out.push(hit("Churen", "九莲宝灯", 13));
        }
    }

    out
}

/// 九莲宝灯：门清单花色，1112345678999 + 任意一张。
/// 返回是否纯正（和牌张正好是多余的那一张，即九面听）。
fn chuuren(shape: &WinningShape) -> Option<bool> {
    if !shape.is_concealed() || !shape.decomposition.is_standard() || shape.has_honor() {
        return None;
    }
    let counts = shape.kind_counts();
    let mut used_suit = None;
    for suit in 0..3 {
        let total: u8 = counts[suit * 9..suit * 9 + 9].iter().sum();
        if total == 0 {
            continue;
        }
        if total != 14 || used_suit.is_some() {
            return None;
        }
        used_suit = Some(suit);
    }
    let base = used_suit? * 9;
    let required = [3u8, 1, 1, 1, 1, 1, 1, 1, 3];
    for (offset, need) in required.iter().enumerate() {
        if counts[base + offset] < *need {
            return None;
        }
    }
    let mut rest = counts[base..base + 9].to_vec();
    for (offset, need) in required.iter().enumerate() {
        rest[offset] -= *need;
    }
    let extra = rest.iter().position(|count| *count == 1)?;
    if rest.iter().sum::<u8>() != 1 {
        return None;
    }
    Some(extra == shape.winning_tile.kind().rank() as usize - 1)
}

fn detect_common(
    shape: &WinningShape,
    ctx: &ScoreContext,
    is_concealed: bool,
    options: &WinningHandOptions,
) -> Vec<PatternHit> {
    let mut out = Vec::new();
    let mut push = |id: &'static str, name: &'static str, value: u16| {
        out.push(hit(id, name, value));
    };

    if is_concealed && shape.self_draw {
        push("Tsumo", "自摸", 1);
    }

    if is_concealed && is_pinhu(shape, ctx) {
        push("Pinhu", "平和", 1);
    }

    if shape.is_all_simple() && (is_concealed || options.allow_open_all_simples) {
        push("Tanyao", "断幺", 1);
    }

    if is_concealed {
        match peikou_count(shape) {
            2 => push("Ryanpe", "二杯口", 3),
            1 => push("Ipe", "一杯口", 1),
            _ => {}
        }
    }

    if shape.is_seven_pairs() {
        push("Chitoi", "七对", 2);
    }

    let concealed = shape.concealed_pung_count_with(options.ron_winning_pung_open);
    let suanko = concealed == 4 && shape.wait != Wait::Pair;
    let suanko_tanki = concealed == 4 && shape.wait == Wait::Pair;
    let sukantsu = shape.kan_count() == 4;
    let wind_kotsu = shape
        .pung_kinds()
        .iter()
        .filter(|kind| kind.is_wind())
        .count();
    let daisushi = wind_kotsu == 4;

    // 冻结基线 `Toitoi` 排除四暗刻、四暗刻单骑、四杠子与大四喜。
    if shape.is_all_pungs()
        && !shape.is_seven_pairs()
        && !shape.is_thirteen_orphans()
        && !suanko
        && !suanko_tanki
        && !sukantsu
        && !daisushi
    {
        push("Toitoi", "对对和", 2);
    }

    if concealed == 3 {
        push("Sananko", "三暗刻", 2);
    }

    let all_yaochu = shape
        .all_tiles()
        .iter()
        .all(|tile| tile.kind().is_terminal_or_honor());
    let all_honors = shape.all_tiles().iter().all(|tile| tile.kind().is_honor());
    // 冻结基线 `Honroto`：全幺九且含字牌，并排除字一色；国士不参与。
    if all_yaochu
        && shape.has_honor()
        && !all_honors
        && (shape.decomposition.is_standard() || shape.is_seven_pairs())
    {
        push("Honroto", "混老头", 2);
    }

    if shape.kan_count() == 3 {
        push("Sankantsu", "三杠子", 2);
    }

    // 役牌
    for kind in shape.pung_kinds() {
        if kind.is_dragon() {
            match kind.rank() {
                5 => push("Haku", "白", 1),
                6 => push("Hatsu", "发", 1),
                7 => push("Chun", "中", 1),
                _ => {}
            }
        }
        if Some(kind) == ctx.seat_wind {
            push("SelfWind", "自风", 1);
        }
        if Some(kind) == ctx.round_wind {
            push("RoundWind", "场风", 1);
        }
    }

    if dragon_kotsu(shape) == 2 && shape.pair_kind().is_some_and(|pair| pair.is_dragon()) {
        push("Shosangen", "小三元", 2);
    }

    // 三色同顺
    for rank in 1..=7u8 {
        let mut suits = [false; 3];
        for (suit, start) in shape.chow_starts() {
            if start == rank {
                suits[suit.index() as usize] = true;
            }
        }
        if suits.iter().all(|used| *used) {
            push("Sanshoku", "三色同顺", if is_concealed { 2 } else { 1 });
            break;
        }
    }

    // 一气通贯
    for suit in Suit::SUITED {
        let starts: Vec<u8> = shape
            .chow_starts()
            .into_iter()
            .filter(|(s, _)| *s == suit)
            .map(|(_, rank)| rank)
            .collect();
        if starts.contains(&1) && starts.contains(&4) && starts.contains(&7) {
            push("Ittsu", "一气通贯", if is_concealed { 2 } else { 1 });
            break;
        }
    }

    // 三色同刻
    for rank in 1..=9u8 {
        let mut suits = [false; 3];
        for kind in shape.pung_kinds() {
            if kind.rank() == rank && kind.suit().is_suited() {
                suits[kind.suit().index() as usize] = true;
            }
        }
        if suits.iter().all(|used| *used) {
            push("Sandoko", "三色同刻", 2);
            break;
        }
    }

    // 混一色 / 清一色
    let suits = shape.suits_used();
    let suit_count = suits.iter().filter(|used| **used).count();
    if suit_count == 1 {
        if shape.has_honor() {
            push("Honitsu", "混一色", if is_concealed { 3 } else { 2 });
        } else {
            push("Chinitsu", "清一色", if is_concealed { 6 } else { 5 });
        }
    }

    // 混全带幺九 / 纯全带幺九
    if is_chanta(shape) {
        let junchan = !shape.has_honor();
        if junchan {
            push("Junchan", "纯全带幺九", if is_concealed { 3 } else { 2 });
        } else {
            push("Chanta", "混全带幺九", if is_concealed { 2 } else { 1 });
        }
    }

    out
}

fn is_pinhu(shape: &WinningShape, ctx: &ScoreContext) -> bool {
    if !shape.decomposition.is_standard() {
        return false;
    }
    if shape.wait != Wait::TwoSided {
        return false;
    }
    if !shape.melds().iter().all(|meld| meld.is_chow()) {
        return false;
    }
    let pair = shape.pair_kind().expect("日麻/川麻和牌形必有雀头");
    !(pair.is_dragon() || Some(pair) == ctx.seat_wind || Some(pair) == ctx.round_wind)
}

fn peikou_count(shape: &WinningShape) -> usize {
    let mut starts = shape.chow_starts();
    starts.sort();
    // 按“相同顺子的组数”计数：每个 n 张同顺子贡献 floor(n / 2) 组。
    // 三张同顺子计一杯口，四张同顺子计二杯口；不能使用 C(n, 2)。
    let mut pairs = 0;
    let mut index = 0;
    while index < starts.len() {
        let mut end = index + 1;
        while end < starts.len() && starts[end] == starts[index] {
            end += 1;
        }
        let n = end - index;
        pairs += n / 2;
        index = end;
    }
    pairs.min(2)
}

fn dragon_kotsu(shape: &WinningShape) -> usize {
    shape
        .pung_kinds()
        .iter()
        .filter(|kind| kind.is_dragon())
        .count()
}

fn is_chanta(shape: &WinningShape) -> bool {
    if !shape.decomposition.is_standard() {
        return false;
    }
    // 全幺九由混老头计，不再重复计混全带幺九。
    // 冻结基线 `Chanta` 要求至少一组顺子，而全幺九手牌不可能含顺子（顺子必含中张）。
    if shape
        .all_tiles()
        .iter()
        .all(|tile| tile.kind().is_terminal_or_honor())
    {
        return false;
    }
    shape.melds().iter().all(|meld| {
        WinningShape::meld_is_terminal_or_honor(meld) || WinningShape::is_terminal_sequence(meld)
    }) && shape
        .pair_kind()
        .is_some_and(|pair| pair.is_terminal_or_honor())
}

fn calc_minipoints(
    shape: &WinningShape,
    ctx: &ScoreContext,
    is_concealed: bool,
    renpuu_four: bool,
    ron_winning_pung_open: bool,
) -> u8 {
    match &shape.decomposition {
        Decomposition::SevenPairs { .. } => 25,
        Decomposition::ThirteenOrphans { .. } => 30,
        // 日麻不产生无将形态；即使手工构造也按标准形口径处理。
        Decomposition::NoPair { .. } => 30,
        Decomposition::Standard { melds, pair } => {
            let mut minipoints: u16 = 20;

            if matches!(shape.wait, Wait::Pair | Wait::Edge | Wait::Inside) {
                minipoints += 2;
            }

            for (index, meld) in melds.iter().enumerate() {
                let yaochu = meld.tile.kind().is_terminal_or_honor();
                if meld.is_kong() {
                    let base = if meld.kind == mahjong_core::MeldSlotKind::ConcealedKong {
                        if yaochu {
                            32
                        } else {
                            16
                        }
                    } else if yaochu {
                        16
                    } else {
                        8
                    };
                    minipoints += base;
                } else if meld.is_pung() {
                    let open = shape.is_open_meld_with(index, ron_winning_pung_open);
                    let base = match (open, yaochu) {
                        (true, true) => 4,
                        (true, false) => 2,
                        (false, true) => 8,
                        (false, false) => 4,
                    };
                    minipoints += base;
                }
            }

            if pair.kind().is_dragon() {
                minipoints += 2;
            }
            let mut wind_fu = 0;
            if Some(pair.kind()) == ctx.seat_wind {
                wind_fu += 2;
            }
            if Some(pair.kind()) == ctx.round_wind {
                wind_fu += 2;
            }
            if !renpuu_four && wind_fu == 4 {
                wind_fu = 2;
            }
            minipoints += wind_fu;

            if is_concealed && !shape.self_draw {
                minipoints += 10;
            }
            if minipoints != 20 && shape.self_draw {
                minipoints += 2;
            }
            if !is_concealed && minipoints < 30 {
                minipoints = 30;
            }
            if minipoints % 10 > 0 {
                minipoints += 10 - minipoints % 10;
            }
            minipoints.min(255) as u8
        }
    }
}

/// 向上取整到 100。
fn ceil100(value: u64) -> u64 {
    match value % 100 {
        0 => value,
        rest => value.saturating_add(100 - rest),
    }
}

/// 基础点：冻结基线 `PointByHanHu.kt` 的 `hu × 2^(fan + 2)`。
/// 青天井不封顶；超出 `u64` 表示范围时返回 [`Error::InvalidHan`]。
fn scaled_base(minipoints: u16, fan: u16) -> Result<u64, Error> {
    let shift = u32::from(fan) + 2;
    if shift >= 64 {
        return Err(Error::InvalidHan(fan));
    }
    let value = u128::from(minipoints) << shift;
    u64::try_from(value).map_err(|_| Error::InvalidHan(fan))
}

/// 档位化后的基础点，语义与冻结基线 `getParentPointByHanHu` / `getChildPointByHanHu` 一致。
fn base_point(fan: u16, minipoints: u16, options: PointOptions) -> Result<u64, Error> {
    if options.unlimited_points {
        return scaled_base(minipoints, fan);
    }
    if fan >= 5 {
        return Ok(match fan {
            5 => 2000,
            6..=7 => 3000,
            8..=10 => 4000,
            11..=12 => 6000,
            _ if options.counted_limit => 8000,
            _ => 6000,
        });
    }
    if (fan == 4 && minipoints >= 40) || (fan == 3 && minipoints >= 70) {
        return Ok(2000);
    }
    if options.round_up_mangan && ((fan == 4 && minipoints == 30) || (fan == 3 && minipoints == 60))
    {
        return Ok(2000);
    }
    Ok(scaled_base(minipoints, fan)?.min(2000))
}

/// 由基础点给出全部支付档位，金额向上取整到 100。
fn payout(base: u64) -> Points {
    Points {
        dealer_discard_win: ceil100(base.saturating_mul(6)),
        dealer_self_draw_each: ceil100(base.saturating_mul(2)),
        child_discard_win: ceil100(base.saturating_mul(4)),
        child_self_draw_from_dealer: ceil100(base.saturating_mul(2)),
        child_self_draw_from_child: ceil100(base),
    }
}

/// 和牌点数：冻结基线 `CalcPoint.kt`。
///
/// `has_limit` 且非青天井时，先按单倍役满取点再乘以 `fan / 13`；
/// 其余情况直接按番符表。五个支付档位一次性给出，由调用方按庄闲与和牌方式选取。
fn calc_points(
    fan: u16,
    minipoints: u8,
    options: PointOptions,
    has_limit: bool,
) -> Result<Points, Error> {
    if fan == 0 {
        return Ok(Points::default());
    }
    if has_limit && !options.unlimited_points {
        // 真实役满不受累计役满开关影响；counted_limit 只用于纯番数查询。
        let mut yakuman_options = options;
        yakuman_options.counted_limit = true;
        let one = payout(base_point(13, u16::from(minipoints), yakuman_options)?);
        let times = u64::from(fan / 13);
        return Ok(Points {
            dealer_discard_win: one.dealer_discard_win.saturating_mul(times),
            dealer_self_draw_each: one.dealer_self_draw_each.saturating_mul(times),
            child_discard_win: one.child_discard_win.saturating_mul(times),
            child_self_draw_from_dealer: one.child_self_draw_from_dealer.saturating_mul(times),
            child_self_draw_from_child: one.child_self_draw_from_child.saturating_mul(times),
        });
    }
    Ok(payout(base_point(fan, u16::from(minipoints), options)?))
}

/// 校验符数档位，语义与冻结基线 `validateHanHu` 一致：必须是 20、25 或 10 的倍数。
fn validate_minipoints(minipoints: u8) -> Result<(), Error> {
    if minipoints < 20 || (minipoints != 25 && minipoints % 10 != 0) {
        return Err(Error::InvalidFu(minipoints));
    }
    Ok(())
}

/// 按番符计算点数，等价于 冻结基线 `getParentPointByHanHu` 与 `getChildPointByHanHu`
/// 的合并结果：一次给出庄家荣和、庄家自摸每家、闲家荣和、闲家自摸庄家支付、
/// 闲家自摸闲家支付五个档位。
///
/// 符数必须是 20、25 或 10 的倍数，否则返回 [`Error::InvalidFu`]。
/// 冻结基线侧 `fan < 0` 同样非法；Rust 以 `u16` 表达番数，负数在类型层面已被排除。
pub fn points_by_fan_minipoints(fan: u16, minipoints: u8) -> Result<Points, Error> {
    points_by_fan_minipoints_with(fan, minipoints, PointOptions::default())
}

/// 带计值选项的 [`points_by_fan_minipoints`]。
///
/// 青天井时按 `符 × 2^(番 + 2)` 计算且不封顶（番数过大超出 `u64` 时报
/// [`Error::InvalidHan`]）；非青天井时使用满贯、跳满、倍满、三倍满、累计役满档位，
/// 并应用切上满贯与累计役满开关。
pub fn points_by_fan_minipoints_with(
    fan: u16,
    minipoints: u8,
    options: PointOptions,
) -> Result<Points, Error> {
    validate_minipoints(minipoints)?;
    Ok(payout(base_point(fan, u16::from(minipoints), options)?))
}

/// 带真实役满声明的 [`points_by_fan_minipoints_with`]。
///
/// `has_limit = false` 时等价于旧入口。`has_limit = true` 表示该番数来自真实役满：
/// 忽略 `counted_limit` 开关，按真实役满基础点计值（青天井仍走连续公式）；
/// 此时 `fan < 13` 返回 [`Error::InvalidHan`]，避免 `fan / 13 == 0` 得到零分。
pub fn points_by_fan_minipoints_with_limit(
    fan: u16,
    minipoints: u8,
    options: PointOptions,
    has_limit: bool,
) -> Result<Points, Error> {
    if !has_limit {
        return points_by_fan_minipoints_with(fan, minipoints, options);
    }
    // 符数档位先于番数校验：与旧入口一致，非法符数对任意番数都返回 `InvalidFu`。
    validate_minipoints(minipoints)?;
    if fan < 13 {
        return Err(Error::InvalidHan(fan));
    }
    // 真实役满不受累计役满开关影响；counted_limit 只用于纯番数查询。
    let mut options = options;
    options.counted_limit = true;
    calc_points(fan, minipoints, options, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mahjong_core::{
        Decomposition, MeldSlot, MeldSlotKind, MeldSource, Tile, Wait, WinningShape,
    };

    fn chow(rank: u8) -> MeldSlot {
        MeldSlot {
            kind: MeldSlotKind::Chow,
            tile: Tile::parse(&format!("{rank}m")).expect("测试牌张应合法"),
            source: MeldSource::Concealed,
        }
    }

    fn shape(starts: &[u8]) -> WinningShape {
        let winning_tile = Tile::parse("1m").expect("测试牌张应合法");
        WinningShape {
            decomposition: Decomposition::Standard {
                melds: starts.iter().copied().map(chow).collect(),
                pair: winning_tile,
            },
            winning_tile,
            self_draw: true,
            wait: Wait::TwoSided,
            winning_meld: None,
        }
    }

    #[test]
    fn peikou_counts_three_as_one_and_four_as_two() {
        assert_eq!(peikou_count(&shape(&[1, 1, 1, 7])), 1);
        assert_eq!(peikou_count(&shape(&[1, 1, 1, 1])), 2);
    }

    #[test]
    fn peikou_counts_two_distinct_repeated_chows() {
        assert_eq!(peikou_count(&shape(&[1, 1, 2, 2])), 2);
        assert_eq!(peikou_count(&shape(&[1, 1, 2, 3])), 1);
    }
}
