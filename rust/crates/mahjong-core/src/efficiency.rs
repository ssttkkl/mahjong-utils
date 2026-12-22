//! 向听分析：牌集参数化 + 定缺约束。
//!
//! 标准形搜索移植自既有日麻实现 `RegularHandPatternSearcher`：枚举
//! 刻子 → 顺子 → 雀头 → 搭子 的全部手牌形，保留向听最小的一批手牌形，
//! 再逐形推导进张、好型进张与改良。公式为
//! `2 × (目标面子组数 − 面子数) − 搭子数 − 雀头`。
//!
//! 七对与国士按 `ChitoiShanten.kt`、`KokushiShanten.kt` 的口径直接计算，
//! 其余张数一律按牌集给出的剩余张数折算。
//!
//! 入口：
//! - [`distance`]：三种和牌形取最小，等价于 [`regular_distance`]、
//!   [`seven_pairs_distance`] 与 [`thirteen_orphans_distance`] 的并集；
//! - [`regular_distance`]、[`seven_pairs_distance`]、[`thirteen_orphans_distance`]：分项入口；
//! - 需要 `bestShantenOnly` 时使用对应的 `_with_options` 版本。
//!
//! 门清张数为 `3n + 1` 时给出进张、好型进张与改良；为 `3n + 2` 时给出
//! 每种弃牌与每种暗杠候选后的子结果。所有集合与映射按牌张排序，
//! 相同输入必然得到相同输出。

use std::collections::{BTreeMap, BTreeSet};

use crate::catalog::Catalog;
use crate::error::Error;
use crate::hand::Hand;
use crate::meld::Meld;
use crate::tile::{Suit, Tile, TileKind};
use crate::variant::{Form, Variant};

/// 单次分析的上下文。`lack_suit` 用于川麻定缺。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HandContext {
    pub lack_suit: Option<Suit>,
}

/// 向听分析选项。对齐 冻结基线 `CommonShantenArgs.bestShantenOnly`。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EfficiencyOptions {
    /// 仅保留最优向听的打法，不计算退向打法。
    ///
    /// 关闭时，已摸牌手牌会为每张可弃牌给出结果；开启时只保留最优打法。
    pub best_only: bool,
}

/// 搭子种类。判别顺序与冻结基线 `TatsuType` 一致。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum PartialSetKind {
    TwoSided,
    Inside,
    Edge,
    Pair,
}

/// 搭子：种类 + 第一张牌。对齐 冻结基线 `Tatsu`。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct PartialSet {
    kind: PartialSetKind,
    first: Tile,
}

impl PartialSet {
    pub fn new(kind: PartialSetKind, first: Tile) -> PartialSet {
        PartialSet { kind, first }
    }

    pub fn two_sided(first: Tile) -> PartialSet {
        PartialSet::new(PartialSetKind::TwoSided, first)
    }

    pub fn inside(first: Tile) -> PartialSet {
        PartialSet::new(PartialSetKind::Inside, first)
    }

    pub fn edge(first: Tile) -> PartialSet {
        PartialSet::new(PartialSetKind::Edge, first)
    }

    pub fn pair(first: Tile) -> PartialSet {
        PartialSet::new(PartialSetKind::Pair, first)
    }

    /// 按两张牌构造搭子；非法组合返回 `None`（冻结基线 抛异常）。
    pub fn parse(first: Tile, second: Tile) -> Option<PartialSet> {
        let (low, high) = if first <= second {
            (first, second)
        } else {
            (second, first)
        };
        if low.kind() == high.kind() {
            return Some(PartialSet::pair(low));
        }
        if !low.kind().suit().is_suited() || !high.kind().suit().is_suited() {
            return None;
        }
        if low.kind().suit() != high.kind().suit() {
            return None;
        }
        match high.real_rank() as i32 - low.real_rank() as i32 {
            1 => {
                if matches!(low.real_rank(), 1 | 8) {
                    Some(PartialSet::edge(low))
                } else {
                    Some(PartialSet::two_sided(low))
                }
            }
            2 => Some(PartialSet::inside(low)),
            _ => None,
        }
    }

    pub fn kind(self) -> PartialSetKind {
        self.kind
    }

    pub fn first(self) -> Tile {
        self.first
    }

    /// 第二张牌；越出花色边界时返回 `None`。
    pub fn second(self) -> Option<Tile> {
        match self.kind {
            PartialSetKind::TwoSided | PartialSetKind::Edge => shift(self.first, 1),
            PartialSetKind::Inside => shift(self.first, 2),
            PartialSetKind::Pair => Some(self.first),
        }
    }

    /// 进张。越界项自动跳过。
    pub fn waiting_tiles(self) -> Vec<Tile> {
        match self.kind {
            PartialSetKind::TwoSided => shift(self.first, -1)
                .into_iter()
                .chain(shift(self.first, 2))
                .collect(),
            PartialSetKind::Inside => shift(self.first, 1).into_iter().collect(),
            PartialSetKind::Edge => {
                if self.first.real_rank() == 1 {
                    shift(self.first, 2).into_iter().collect()
                } else {
                    shift(self.first, -1).into_iter().collect()
                }
            }
            PartialSetKind::Pair => vec![self.first],
        }
    }

    /// 进张后形成的顺子；非顺子类搭子或该张不是进张时返回 `None`。
    pub fn with_waiting(self, tile: Tile) -> Option<Meld> {
        match self.kind {
            PartialSetKind::TwoSided => {
                if shift(self.first, -1) == Some(tile) {
                    Some(Meld::chow(tile))
                } else if shift(self.first, 2) == Some(tile) {
                    Some(Meld::chow(self.first))
                } else {
                    None
                }
            }
            PartialSetKind::Inside => {
                if shift(self.first, 1) == Some(tile) {
                    Some(Meld::chow(self.first))
                } else {
                    None
                }
            }
            PartialSetKind::Edge => {
                if self.first.real_rank() == 1 && shift(self.first, 2) == Some(tile) {
                    Some(Meld::chow(self.first))
                } else if self.first.real_rank() == 8 && shift(self.first, -1) == Some(tile) {
                    Some(Meld::chow(tile))
                } else {
                    None
                }
            }
            PartialSetKind::Pair => None,
        }
    }
}

/// 同花色内相对位移；越界或字牌返回 `None`。
pub(crate) fn shift(tile: Tile, delta: i32) -> Option<Tile> {
    let kind = tile.kind();
    if !kind.suit().is_suited() {
        return None;
    }
    let rank = tile.real_rank() as i32 + delta;
    if !(1..=9).contains(&rank) {
        return None;
    }
    TileKind::from_parts(kind.suit(), rank as u8).map(Tile::new)
}

/// 改良：摸上改良张并弃牌后的进张。对齐 冻结基线 `Improvement`。
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Improvement {
    /// 摸上改良张后的弃牌。
    pub discard: Tile,
    /// 摸上改良张且弃牌后的进张。
    pub advance: Vec<Tile>,
    /// 摸上改良张且弃牌后的进张数，口径同 [`EfficiencyInfo::advance_count`]。
    pub advance_count: u32,
}

/// 打牌（或暗杠）后的子结果。对齐 冻结基线 `Map<Tile, ShantenWithoutGot>`。
pub type TileToDistance = Vec<(Tile, EfficiencyInfo)>;

/// 改良张及其对应打法。对齐 冻结基线 `Map<Tile, List<Improvement>>`。
pub type ImprovementMap = Vec<(Tile, Vec<Improvement>)>;

/// 向听分析结果。
///
/// 门清张数为 `3n + 1` 时填 [`EfficiencyInfo::advance`] 一族字段；
/// 门清张数为 `3n + 2` 时填 [`EfficiencyInfo::discard_to_distance`] 与
/// [`EfficiencyInfo::concealed_quad_to_advance`]。两者互斥，未使用的一侧为空或 `None`。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EfficiencyInfo {
    /// 有效向听数，已考虑定缺死牌与四张用满。
    pub distance: i8,
    /// 结构向听数，只按面子、搭子与雀头计算。
    pub structural_distance: i8,
    /// 定缺产生的死牌张数。
    pub dead_tiles: u8,
    /// 进张（能降低结构向听数的牌）。
    pub advance: Vec<Tile>,
    /// 自家视角的剩余张数上限：只扣自家手牌与副露已用牌，
    /// 不扣牌河、对手副露和宝牌指示牌。
    pub advance_count: u32,
    /// 好型进张；仅向听数为 1 时计算。
    pub good_shape_advance: Option<Vec<Tile>>,
    /// 好型进张张数。
    pub good_shape_advance_count: Option<u32>,
    /// 改良张及其对应打法；仅听牌时计算。
    pub improvement: Option<Vec<(Tile, Vec<Improvement>)>>,
    /// 改良张数。
    pub improvement_count: Option<u32>,
    /// 好型改良张及其对应打法；仅听牌时计算。
    pub good_shape_improvement: Option<Vec<(Tile, Vec<Improvement>)>>,
    /// 好型改良张数。
    pub good_shape_improvement_count: Option<u32>,
    /// 每种弃牌后的向听信息；仅已摸牌手牌有值。
    pub discard_to_distance: Option<TileToDistance>,
    /// 每种暗杠后的向听信息；仅已摸牌手牌有值。
    pub concealed_quad_to_advance: Option<TileToDistance>,
}

impl EfficiencyInfo {
    /// 补齐 冻结基线 `ShantenWithoutGot` 构造参数的默认值：
    /// 一向听默认空的好型进张，听牌默认空的改良。
    fn with_without_got_defaults(mut self) -> EfficiencyInfo {
        if self.distance == 1 {
            if self.good_shape_advance.is_none() {
                self.good_shape_advance = Some(Vec::new());
            }
            if self.good_shape_advance_count.is_none() {
                self.good_shape_advance_count = Some(0);
            }
        }
        if self.distance == 0 {
            if self.improvement.is_none() {
                self.improvement = Some(Vec::new());
            }
            if self.improvement_count.is_none() {
                self.improvement_count = Some(0);
            }
            if self.good_shape_improvement.is_none() {
                self.good_shape_improvement = Some(Vec::new());
            }
            if self.good_shape_improvement_count.is_none() {
                self.good_shape_improvement_count = Some(0);
            }
        }
        self
    }

    fn empty(distance: i8, structural_distance: i8) -> EfficiencyInfo {
        EfficiencyInfo {
            distance,
            structural_distance,
            dead_tiles: 0,
            advance: Vec::new(),
            advance_count: 0,
            good_shape_advance: None,
            good_shape_advance_count: None,
            improvement: None,
            improvement_count: None,
            good_shape_improvement: None,
            good_shape_improvement_count: None,
            discard_to_distance: None,
            concealed_quad_to_advance: None,
        }
    }
}

/// 计算向听数、结构向听数、死牌数、进张，以及已摸牌形态的弃牌与暗杠候选。
///
/// 三种和牌形同时参与，取最小值；手牌不足以构成 4 组面子时只返回标准形结果。
pub fn hand_efficiency(
    hand: &Hand,
    variant: &Variant,
    ctx: &HandContext,
) -> Result<EfficiencyInfo, Error> {
    hand_efficiency_with_options(hand, variant, ctx, EfficiencyOptions::default())
}

/// [`distance`] 的可配置版本。
pub fn hand_efficiency_with_options(
    hand: &Hand,
    variant: &Variant,
    ctx: &HandContext,
    options: EfficiencyOptions,
) -> Result<EfficiencyInfo, Error> {
    variant.validate(hand)?;
    variant.validate_lack_suit(ctx.lack_suit)?;

    let catalog = &variant.catalog;
    let pos = Position::from_hand(hand, catalog, ctx.lack_suit)?;
    let used = pos.used();

    let mut results: Vec<EfficiencyInfo> = Vec::new();
    // 并集内部不折算张数，由并集统一折算，避免重复计算。
    let inner = CalcOptions {
        calc_good_shape_advance: true,
        calc_improvement: true,
        best_only: options.best_only,
        allow_ankan: true,
    };

    let regular = regular_info(&pos, catalog, inner);
    results.push(regular.clone());

    // 只有 13/14 张门清手牌才按 4 组面子考虑七对与国士。
    let four_groups = pos.melds_total == 0 && pos.concealed_len / 3 == 4;
    if four_groups && variant.forms.contains(&Form::SevenPairs) {
        results.push(chitoi_info(
            &pos,
            catalog,
            variant.seven_pairs_allows_quad,
            inner,
        ));
    }
    if four_groups && variant.forms.contains(&Form::ThirteenOrphans) {
        results.push(kokushi_info(&pos, catalog, inner));
    }
    if four_groups && variant.forms.contains(&Form::NoPair) {
        if let Some(info) = no_pair_info(&pos, catalog, inner) {
            results.push(info);
        }
    }

    let target = results.iter().map(|info| info.distance).min().unwrap_or(8);
    let target_structural = results
        .iter()
        .map(|info| info.structural_distance)
        .min()
        .unwrap_or(8);

    let mut info = if pos.concealed_len % 3 == 2 {
        // 已摸牌：合并每种弃牌后的进张。
        let mut merged: BTreeMap<usize, EfficiencyInfo> = BTreeMap::new();
        for sub in &results {
            let Some(source) = sub.discard_to_distance.as_ref() else {
                continue;
            };
            merge_with_got(&mut merged, target, source, catalog, options.best_only);
        }
        let mut info = EfficiencyInfo {
            discard_to_distance: Some(
                merged
                    .into_iter()
                    .map(|(dense, sub)| (Tile::new(catalog.kind(dense)), sub))
                    .collect(),
            ),
            ..EfficiencyInfo::empty(target, target_structural)
        };
        // 暗杠候选只来自标准形。
        info.concealed_quad_to_advance = regular.concealed_quad_to_advance.clone();
        info
    } else {
        let mut advance: BTreeSet<usize> = BTreeSet::new();
        let mut good_shape: BTreeSet<usize> = BTreeSet::new();
        for sub in &results {
            if sub.distance != target {
                continue;
            }
            advance.extend(dense_of_set(catalog, &sub.advance));
            if let Some(good) = &sub.good_shape_advance {
                good_shape.extend(dense_of_set(catalog, good));
            }
        }

        let mut info = EfficiencyInfo {
            advance: to_tiles(catalog, &advance),
            good_shape_advance: if target == 1 {
                Some(to_tiles(catalog, &good_shape))
            } else {
                None
            },
            good_shape_advance_count: if target == 1 { Some(0) } else { None },
            improvement: regular.improvement.clone().or(if target == 0 {
                Some(Vec::new())
            } else {
                None
            }),
            good_shape_improvement: regular.good_shape_improvement.clone().or(if target == 0 {
                Some(Vec::new())
            } else {
                None
            }),
            ..EfficiencyInfo::empty(target, target_structural)
        };
        if target == 0 {
            info.improvement_count = Some(0);
            info.good_shape_improvement_count = Some(0);
        }
        info
    };

    info = fill_num(info, &used, catalog);
    info.dead_tiles = pos.dead;
    if pos.concealed_len % 3 == 2 {
        // 已摸牌：顶层向听取各弃牌结果的最小值（与冻结实现一致），子结果已各自应用死牌。
        if let Some(entries) = &info.discard_to_distance {
            if info.distance > -1 && !entries.is_empty() {
                if let Some(min) = entries.iter().map(|(_, sub)| sub.distance).min() {
                    info.distance = min;
                }
                if let Some(min) = entries.iter().map(|(_, sub)| sub.structural_distance).min() {
                    info.structural_distance = min;
                }
            }
        }
    } else {
        info = apply_dead(info, pos.dead);
    }
    Ok(info)
}

/// 标准形向听分析。
pub fn regular_distance(
    hand: &Hand,
    variant: &Variant,
    ctx: &HandContext,
) -> Result<EfficiencyInfo, Error> {
    regular_distance_with_options(hand, variant, ctx, EfficiencyOptions::default())
}

/// 标准形向听分析的可配置版本。
pub fn regular_distance_with_options(
    hand: &Hand,
    variant: &Variant,
    ctx: &HandContext,
    options: EfficiencyOptions,
) -> Result<EfficiencyInfo, Error> {
    variant.validate(hand)?;
    variant.validate_lack_suit(ctx.lack_suit)?;

    let catalog = &variant.catalog;
    let pos = Position::from_hand(hand, catalog, ctx.lack_suit)?;
    let info = regular_info(
        &pos,
        catalog,
        CalcOptions {
            best_only: options.best_only,
            ..CalcOptions::default()
        },
    );
    Ok(apply_dead(fill_num(info, &pos.used(), catalog), pos.dead))
}

/// 七对子向听分析。副露不参与计算。
pub fn seven_pairs_distance(
    hand: &Hand,
    variant: &Variant,
    ctx: &HandContext,
) -> Result<EfficiencyInfo, Error> {
    seven_pairs_distance_with_options(hand, variant, ctx, EfficiencyOptions::default())
}

/// 七对子向听分析的可配置版本。
pub fn seven_pairs_distance_with_options(
    hand: &Hand,
    variant: &Variant,
    ctx: &HandContext,
    options: EfficiencyOptions,
) -> Result<EfficiencyInfo, Error> {
    variant.validate(hand)?;
    variant.validate_lack_suit(ctx.lack_suit)?;

    let catalog = &variant.catalog;
    let pos = Position::from_hand(hand, catalog, ctx.lack_suit)?;
    let info = chitoi_info(
        &pos,
        catalog,
        variant.seven_pairs_allows_quad,
        CalcOptions {
            best_only: options.best_only,
            ..CalcOptions::default()
        },
    );
    // 七对只看门清牌，副露不计入张数。
    Ok(apply_dead(
        fill_num(info, &pos.concealed_used(), catalog),
        pos.dead,
    ))
}

/// 国士无双向听分析。副露不参与计算。
pub fn thirteen_orphans_distance(
    hand: &Hand,
    variant: &Variant,
    ctx: &HandContext,
) -> Result<EfficiencyInfo, Error> {
    thirteen_orphans_distance_with_options(hand, variant, ctx, EfficiencyOptions::default())
}

/// 国士无双向听分析的可配置版本。
pub fn thirteen_orphans_distance_with_options(
    hand: &Hand,
    variant: &Variant,
    ctx: &HandContext,
    options: EfficiencyOptions,
) -> Result<EfficiencyInfo, Error> {
    variant.validate(hand)?;
    variant.validate_lack_suit(ctx.lack_suit)?;

    let catalog = &variant.catalog;
    let pos = Position::from_hand(hand, catalog, ctx.lack_suit)?;
    let info = kokushi_info(
        &pos,
        catalog,
        CalcOptions {
            best_only: options.best_only,
            ..CalcOptions::default()
        },
    );
    Ok(apply_dead(
        fill_num(info, &pos.concealed_used(), catalog),
        pos.dead,
    ))
}

/// 无将（全不靠/七星不靠）向听分析。副露不参与计算；未启用无将形态的规则返回错误。
pub fn no_pair_distance(
    hand: &Hand,
    variant: &Variant,
    ctx: &HandContext,
) -> Result<EfficiencyInfo, Error> {
    no_pair_distance_with_options(hand, variant, ctx, EfficiencyOptions::default())
}

/// 无将向听分析的可配置版本。
///
/// 规则未声明 [`Form::NoPair`] 时返回 [`Error::Unsupported`]；手牌花色与
/// `147` / `258` / `369` 错位（不存在兼容排列）时同样返回 [`Error::Unsupported`]，
/// 与并集入口“不产出无将子结果”一致。
pub fn no_pair_distance_with_options(
    hand: &Hand,
    variant: &Variant,
    ctx: &HandContext,
    options: EfficiencyOptions,
) -> Result<EfficiencyInfo, Error> {
    variant.validate(hand)?;
    variant.validate_lack_suit(ctx.lack_suit)?;
    if !variant.forms.contains(&Form::NoPair) {
        return Err(Error::Unsupported(format!(
            "规则 {} 未启用无将形态",
            variant.name
        )));
    }

    let catalog = &variant.catalog;
    let pos = Position::from_hand(hand, catalog, ctx.lack_suit)?;
    let info = no_pair_info(
        &pos,
        catalog,
        CalcOptions {
            best_only: options.best_only,
            ..CalcOptions::default()
        },
    )
    .ok_or_else(|| Error::Unsupported("手牌不满足无将候选条件（花色错位或含副露）".to_owned()))?;
    Ok(apply_dead(
        fill_num(info, &pos.concealed_used(), catalog),
        pos.dead,
    ))
}

// ---------------------------------------------------------------------------
// 分析位置：门清计数、副露张数、定缺死牌
// ---------------------------------------------------------------------------

/// 一手待分析的牌。门清计数同时保留“参与搜索”和“全部”两种口径。
#[derive(Clone, Debug)]
pub(crate) struct Position {
    /// 门清全部牌（含定缺死牌）。
    pub(crate) concealed: Vec<u8>,
    /// 参与搜索的门清计数（去掉定缺花色）。
    pub(crate) search: Vec<u8>,
    /// 副露占用的物理张数，杠计 4 张。
    pub(crate) meld: Vec<u16>,
    /// 各稠密索引的花色。
    pub(crate) suits: Vec<Suit>,
    /// 门清张数（含死牌）。
    pub(crate) concealed_len: usize,
    /// 目标面子组数，等于门清张数 / 3。
    pub(crate) groups: usize,
    /// 定缺产生的死牌张数。
    pub(crate) dead: u8,
    /// 定缺花色。
    pub(crate) lack: Option<Suit>,
    /// 副露组数。
    pub(crate) melds_total: usize,
}

impl Position {
    pub(crate) fn from_hand(
        hand: &Hand,
        catalog: &Catalog,
        lack: Option<Suit>,
    ) -> Result<Position, Error> {
        let mut concealed = vec![0u8; catalog.search_len()];
        let mut meld = vec![0u16; catalog.search_len()];
        let mut concealed_len = 0usize;
        let mut dead = 0u8;

        for tile in hand.tiles() {
            let dense = dense_of(catalog, *tile).ok_or(Error::TileNotInPlay(*tile))?;
            concealed[dense] = concealed[dense].saturating_add(1);
            concealed_len += 1;
            if lack == Some(catalog.suit_of(dense)) {
                dead = dead.saturating_add(1);
            }
        }

        for group in hand.melds() {
            for tile in group.tiles()? {
                let dense = dense_of(catalog, tile).ok_or(Error::TileNotInPlay(tile))?;
                if lack == Some(catalog.suit_of(dense)) {
                    return Err(Error::LackSuitInMeld(catalog.suit_of(dense)));
                }
                meld[dense] = meld[dense].saturating_add(1);
            }
        }

        let suits = (0..catalog.search_len())
            .map(|dense| catalog.suit_of(dense))
            .collect::<Vec<_>>();
        let search = concealed
            .iter()
            .enumerate()
            .map(|(dense, count)| {
                if Some(suits[dense]) == lack {
                    0
                } else {
                    *count
                }
            })
            .collect::<Vec<_>>();

        Ok(Position {
            concealed,
            search,
            meld,
            suits,
            concealed_len,
            groups: concealed_len / 3,
            dead,
            lack,
            melds_total: hand.melds().len(),
        })
    }

    /// 门清已用张数。
    pub(crate) fn concealed_used(&self) -> Vec<u16> {
        self.concealed
            .iter()
            .map(|count| u16::from(*count))
            .collect()
    }

    /// 门清 + 副露的已用张数。
    pub(crate) fn used(&self) -> Vec<u16> {
        self.concealed
            .iter()
            .zip(self.meld.iter())
            .map(|(concealed, meld)| u16::from(*concealed).saturating_add(*meld))
            .collect()
    }

    /// 各牌种的剩余张数；已用超过牌集张数时可能为负。
    pub(crate) fn remaining(&self, catalog: &Catalog) -> Vec<i32> {
        let used = self.used();
        (0..catalog.search_len())
            .map(|dense| i32::from(catalog.copies(dense)) - i32::from(used[dense]))
            .collect()
    }

    /// 加入一张门清牌。
    pub(crate) fn with_tile(&self, dense: usize) -> Position {
        let mut next = self.clone();
        next.concealed[dense] = next.concealed[dense].saturating_add(1);
        next.concealed_len += 1;
        next.groups = next.concealed_len / 3;
        if next.lack == Some(next.suits[dense]) {
            next.dead = next.dead.saturating_add(1);
        } else {
            next.search[dense] = next.search[dense].saturating_add(1);
        }
        next
    }

    /// 打出一张门清牌；牌不存在时返回 `None`。
    pub(crate) fn without_tile(&self, dense: usize) -> Option<Position> {
        if self.concealed.get(dense).copied().unwrap_or(0) == 0 {
            return None;
        }
        let mut next = self.clone();
        next.concealed[dense] -= 1;
        next.concealed_len -= 1;
        next.groups = next.concealed_len / 3;
        if next.lack == Some(next.suits[dense]) {
            next.dead = next.dead.saturating_sub(1);
        } else {
            next.search[dense] -= 1;
        }
        Some(next)
    }

    /// 追加副露占用的物理张数。
    pub(crate) fn add_meld(&mut self, dense: usize, count: u16) {
        self.meld[dense] = self.meld[dense].saturating_add(count);
    }

    /// 追加一组副露的组数。
    pub(crate) fn add_meld_group(&mut self) {
        self.melds_total += 1;
    }

    /// 该牌种是否属于定缺花色。
    pub(crate) fn is_lack(&self, dense: usize) -> bool {
        self.suits
            .get(dense)
            .map(|suit| Some(*suit) == self.lack)
            .unwrap_or(false)
    }
}

/// 标准形向听分析选项。
#[derive(Clone, Copy, Debug)]
pub(crate) struct CalcOptions {
    pub(crate) calc_good_shape_advance: bool,
    pub(crate) calc_improvement: bool,
    pub(crate) best_only: bool,
    pub(crate) allow_ankan: bool,
}

impl Default for CalcOptions {
    fn default() -> Self {
        CalcOptions {
            calc_good_shape_advance: true,
            calc_improvement: true,
            best_only: false,
            allow_ankan: true,
        }
    }
}

// ---------------------------------------------------------------------------
// 手牌形搜索
// ---------------------------------------------------------------------------

/// 一种手牌形：面子数、搭子、雀头与浮牌。
#[derive(Clone, Debug)]
struct Pattern {
    menzen: usize,
    partial_set: Vec<(PartialSetKind, usize)>,
    jyantou: Option<usize>,
    remaining: Vec<usize>,
}

/// 搜索结果：最优向听数与取到该向听的全部手牌形。
#[derive(Clone, Debug)]
struct RegularSearch {
    best: i8,
    patterns: Vec<Pattern>,
}

/// 枚举标准形手牌形，只保留向听最小的一批。
fn search_regular(catalog: &Catalog, counts: &[u8], groups: usize) -> RegularSearch {
    let mut searcher = Searcher {
        catalog,
        cnt: counts.to_vec(),
        n: counts.iter().map(|count| *count as usize).sum(),
        groups,
        menzen: 0,
        partial_set: Vec::new(),
        jyantou: None,
        best: 8,
        patterns: Vec::new(),
    };
    searcher.dfs_kotsu(0);
    RegularSearch {
        best: searcher.best,
        patterns: searcher.patterns,
    }
}

struct Searcher<'a> {
    catalog: &'a Catalog,
    cnt: Vec<u8>,
    n: usize,
    groups: usize,
    menzen: usize,
    partial_set: Vec<(PartialSetKind, usize)>,
    jyantou: Option<usize>,
    best: i8,
    patterns: Vec<Pattern>,
}

impl Searcher<'_> {
    fn value(&self) -> i8 {
        2 * (self.groups as i8 - self.menzen as i8)
            - self.partial_set.len() as i8
            - i8::from(self.jyantou.is_some())
    }

    fn record(&mut self) {
        let value = self.value();
        if value < self.best {
            self.best = value;
            self.patterns.clear();
        }
        if value == self.best {
            let mut remaining = Vec::new();
            for (dense, count) in self.cnt.iter().enumerate() {
                for _ in 0..*count {
                    remaining.push(dense);
                }
            }
            self.patterns.push(Pattern {
                menzen: self.menzen,
                partial_set: self.partial_set.clone(),
                jyantou: self.jyantou,
                remaining,
            });
        }
    }

    fn dfs_kotsu(&mut self, begin: usize) {
        if self.n >= 3 {
            for i in begin..self.cnt.len() {
                if self.cnt[i] >= 3 {
                    self.n -= 3;
                    self.cnt[i] -= 3;
                    self.menzen += 1;

                    self.dfs_kotsu(i);

                    self.menzen -= 1;
                    self.cnt[i] += 3;
                    self.n += 3;
                }
            }
        }
        self.dfs_shuntsu(0);
    }

    fn dfs_shuntsu(&mut self, begin: usize) {
        if self.n >= 3 {
            for suit in Suit::SUITED {
                let Some((start, len)) = self.catalog.suit_range(suit) else {
                    continue;
                };
                if len < 3 {
                    continue;
                }
                for offset in 0..(len as usize - 2) {
                    let x = start + offset;
                    if x < begin {
                        continue;
                    }
                    if self.cnt[x] > 0 && self.cnt[x + 1] > 0 && self.cnt[x + 2] > 0 {
                        self.n -= 3;
                        self.cnt[x] -= 1;
                        self.cnt[x + 1] -= 1;
                        self.cnt[x + 2] -= 1;
                        self.menzen += 1;

                        self.dfs_shuntsu(x);

                        self.menzen -= 1;
                        self.cnt[x] += 1;
                        self.cnt[x + 1] += 1;
                        self.cnt[x + 2] += 1;
                        self.n += 3;
                    }
                }
            }
        }
        self.dfs_jyantou(0);
    }

    fn dfs_jyantou(&mut self, begin: usize) {
        if self.n >= 2 {
            for i in begin..self.cnt.len() {
                if self.cnt[i] >= 2 {
                    self.n -= 2;
                    self.cnt[i] -= 2;
                    self.jyantou = Some(i);

                    self.dfs_tatsu(0, 0);

                    self.jyantou = None;
                    self.cnt[i] += 2;
                    self.n += 2;
                }
            }
        }
        self.dfs_tatsu(0, 0);
    }

    /// 搭子枚举。稠密索引按花色连续排列（每门数牌 9 张），
    /// 因此 `i + 1`、`i + 2` 在 `rank` 边界判断之后就落在同一花色内。
    fn dfs_tatsu(&mut self, begin: usize, limit: u8) {
        let mut taken = false;
        let mut limit = limit;

        if self.menzen + self.partial_set.len() < self.groups && self.n >= 2 {
            for i in begin..self.cnt.len() {
                let kind = self.catalog.kind(i);
                let suited = kind.suit().is_suited();
                let rank = kind.rank();

                if limit == 0 && self.cnt[i] >= 2 {
                    self.take_tatsu(i, PartialSetKind::Pair, limit, 0);
                    taken = true;
                }

                if limit <= 1 && suited && rank + 2 <= 9 && self.cnt[i] > 0 && self.cnt[i + 2] > 0 {
                    self.take_tatsu(i, PartialSetKind::Inside, limit, 2);
                    taken = true;
                }

                if limit <= 2
                    && suited
                    && (2..=7).contains(&rank)
                    && self.cnt[i] > 0
                    && self.cnt[i + 1] > 0
                {
                    self.take_tatsu(i, PartialSetKind::TwoSided, limit, 1);
                    taken = true;
                }

                if limit <= 3
                    && suited
                    && (rank == 1 || rank == 8)
                    && self.cnt[i] > 0
                    && self.cnt[i + 1] > 0
                {
                    self.take_tatsu(i, PartialSetKind::Edge, limit, 1);
                    taken = true;
                }

                limit = 0;
            }
        }

        if !taken {
            self.record();
        }
    }

    fn take_tatsu(&mut self, first: usize, kind: PartialSetKind, limit: u8, span: usize) {
        self.n -= 2;
        self.cnt[first] -= 1;
        self.cnt[first + span] -= 1;
        self.partial_set.push((kind, first));

        self.dfs_tatsu(first, limit + 1);

        self.partial_set.pop();
        self.cnt[first] += 1;
        self.cnt[first + span] += 1;
        self.n += 2;
    }
}

/// 某个手牌形的进张，对齐 冻结基线 `RegularHandPattern.calcAdvance`。
fn pattern_advance(catalog: &Catalog, groups: usize, pattern: &Pattern) -> BTreeSet<usize> {
    let mut advance = BTreeSet::new();

    // 搭子的进张
    for (kind, first) in &pattern.partial_set {
        for dense in waiting_of(catalog, *kind, *first) {
            advance.insert(dense);
        }
    }

    // 浮张的靠张
    if pattern.menzen + pattern.partial_set.len() < groups {
        for dense in &pattern.remaining {
            for cling in cling_of(catalog, *dense) {
                advance.insert(cling);
            }
        }
    }

    // 无雀头
    if pattern.jyantou.is_none() {
        for dense in &pattern.remaining {
            advance.insert(*dense);
        }
    }

    advance
}

/// 搭子的进张（稠密索引）。
fn waiting_of(catalog: &Catalog, kind: PartialSetKind, first: usize) -> Vec<usize> {
    match kind {
        PartialSetKind::TwoSided => shift_dense(catalog, first, -1)
            .into_iter()
            .chain(shift_dense(catalog, first, 2))
            .collect(),
        PartialSetKind::Inside => shift_dense(catalog, first, 1).into_iter().collect(),
        PartialSetKind::Edge => {
            if catalog.kind(first).rank() == 1 {
                shift_dense(catalog, first, 2).into_iter().collect()
            } else {
                shift_dense(catalog, first, -1).into_iter().collect()
            }
        }
        PartialSetKind::Pair => vec![first],
    }
}

/// 靠张：同花色上下两张以内，字牌只有自己。对齐 冻结基线 `TILE_CLING`。
fn cling_of(catalog: &Catalog, dense: usize) -> Vec<usize> {
    let kind = catalog.kind(dense);
    if !kind.suit().is_suited() {
        return vec![dense];
    }
    (-2..=2)
        .filter_map(|delta| {
            let rank = kind.rank() as i32 + delta;
            if !(1..=9).contains(&rank) {
                return None;
            }
            dense_of_kind(catalog, TileKind::from_parts(kind.suit(), rank as u8)?)
        })
        .collect()
}

/// 同花色内相对位移（稠密索引）。
pub(crate) fn shift_dense(catalog: &Catalog, dense: usize, delta: i32) -> Option<usize> {
    let kind = catalog.kind(dense);
    if !kind.suit().is_suited() {
        return None;
    }
    let rank = kind.rank() as i32 + delta;
    if !(1..=9).contains(&rank) {
        return None;
    }
    let shifted = TileKind::from_parts(kind.suit(), rank as u8)?;
    dense_of_kind(catalog, shifted)
}

// ---------------------------------------------------------------------------
// 标准形：未摸牌与已摸牌
// ---------------------------------------------------------------------------

/// 标准形向听分析（不折算张数）。
pub(crate) fn regular_info(
    pos: &Position,
    catalog: &Catalog,
    options: CalcOptions,
) -> EfficiencyInfo {
    let mut info = if pos.concealed_len % 3 == 2 {
        regular_with_got(pos, catalog, options)
    } else {
        regular_without_got(pos, catalog, options)
    };
    info.dead_tiles = pos.dead;
    info
}

fn regular_without_got(pos: &Position, catalog: &Catalog, options: CalcOptions) -> EfficiencyInfo {
    let search = search_regular(catalog, &pos.search, pos.groups);
    let best = search.best;
    let remaining = pos.remaining(catalog);

    let mut advance: BTreeSet<usize> = BTreeSet::new();
    for pattern in &search.patterns {
        for dense in pattern_advance(catalog, pos.groups, pattern) {
            if remaining[dense] > 0 {
                advance.insert(dense);
            }
        }
    }

    // 结构听牌但等待的牌已被自己用满时，向听数上抬一级。
    let distance = if best == 0 && advance.is_empty() {
        1
    } else {
        best
    };

    let good_shape = if options.calc_good_shape_advance && best == 1 {
        Some(get_good_shape_advance(pos, catalog, &remaining, &advance))
    } else if best == 0 && distance == 1 {
        Some(Vec::new())
    } else {
        None
    };

    let mut info = EfficiencyInfo {
        distance,
        structural_distance: best,
        advance: to_tiles(catalog, &advance),
        good_shape_advance: good_shape.map(|list| to_tiles(catalog, &list.into_iter().collect())),
        good_shape_advance_count: if distance == 1 { Some(0) } else { None },
        ..EfficiencyInfo::empty(distance, best)
    };

    if distance == 0 {
        if options.calc_improvement {
            let advance_count = sum_advance(&advance, &remaining);
            let try_all_tile = search
                .patterns
                .iter()
                .any(|pattern| !pattern.remaining.is_empty());
            let (improvement, good_shape_improvement) =
                fill_improvement(pos, catalog, &remaining, best, advance_count, try_all_tile);
            info.improvement = Some(improvement);
            info.good_shape_improvement = Some(good_shape_improvement);
            info.improvement_count = Some(0);
            info.good_shape_improvement_count = Some(0);
        } else {
            info.improvement = None;
            info.improvement_count = None;
            info.good_shape_improvement = None;
            info.good_shape_improvement_count = None;
        }
    }

    info
}

fn regular_with_got(pos: &Position, catalog: &Catalog, options: CalcOptions) -> EfficiencyInfo {
    let search = search_regular(catalog, &pos.search, pos.groups);
    let best = search.best;
    let remaining = pos.remaining(catalog);
    let used = pos.used();

    // 先算不退向的打法：打出手牌形里的浮牌。
    let mut discard_advance: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
    for pattern in &search.patterns {
        for skip in 0..pattern.remaining.len() {
            let discard = pattern.remaining[skip];
            let mut rest = pattern.remaining.clone();
            rest.remove(skip);
            let after = Pattern {
                menzen: pattern.menzen,
                partial_set: pattern.partial_set.clone(),
                jyantou: pattern.jyantou,
                remaining: rest,
            };
            // 打出的牌视为已经进入自己的河，不再按剩余张数放开。
            for dense in pattern_advance(catalog, pos.groups, &after) {
                if used[dense] < u16::from(catalog.copies(dense)) {
                    discard_advance.entry(discard).or_default().insert(dense);
                }
            }
        }
    }

    let mut discard_to: Vec<(usize, EfficiencyInfo)> = Vec::new();
    for (discard, advance) in discard_advance {
        let structural_distance = best;
        let distance = if structural_distance == 0 && advance.is_empty() {
            1
        } else {
            structural_distance
        };

        let good_shape = if options.calc_good_shape_advance && structural_distance == 1 {
            pos.without_tile(discard)
                .map(|sub| get_good_shape_advance(&sub, catalog, &remaining, &advance))
        } else if structural_distance == 0 && distance == 1 {
            Some(Vec::new())
        } else {
            None
        };

        let mut info = EfficiencyInfo {
            distance,
            structural_distance,
            advance: to_tiles(catalog, &advance),
            good_shape_advance: good_shape
                .map(|list| to_tiles(catalog, &list.into_iter().collect())),
            good_shape_advance_count: if distance == 1 { Some(0) } else { None },
            ..EfficiencyInfo::empty(distance, structural_distance)
        };

        if distance == 0 {
            if options.calc_improvement {
                let advance_count = sum_advance(&advance, &remaining);
                let try_all_tile = search
                    .patterns
                    .iter()
                    .any(|pattern| pattern.remaining.iter().any(|tile| *tile != discard));
                if let Some(sub) = pos.without_tile(discard) {
                    let (improvement, good_shape_improvement) = fill_improvement(
                        &sub,
                        catalog,
                        &remaining,
                        best,
                        advance_count,
                        try_all_tile,
                    );
                    info.improvement = Some(improvement);
                    info.good_shape_improvement = Some(good_shape_improvement);
                    info.improvement_count = Some(0);
                    info.good_shape_improvement_count = Some(0);
                }
            } else {
                info.improvement = None;
                info.improvement_count = None;
                info.good_shape_improvement = None;
                info.good_shape_improvement_count = None;
            }
        }

        if let Some(sub) = pos.without_tile(discard) {
            info.dead_tiles = sub.dead;
            info = apply_dead(info, sub.dead);
        }
        discard_to.push((discard, info));
    }

    // 再算退向的打法：打出不属于任何最优手牌形的牌。
    if !options.best_only {
        for discard in 0..catalog.search_len() {
            if pos.concealed[discard] == 0 {
                continue;
            }
            if discard_to.iter().any(|(dense, _)| *dense == discard) {
                continue;
            }
            let Some(sub) = pos.without_tile(discard) else {
                continue;
            };
            let mut info = regular_without_got(
                &sub,
                catalog,
                CalcOptions {
                    allow_ankan: false,
                    ..options
                },
            );
            info.dead_tiles = sub.dead;
            info = apply_dead(info, sub.dead);
            discard_to.push((discard, info));
        }
    }

    let distance = if best == -1 {
        -1
    } else {
        discard_to
            .iter()
            .map(|(_, info)| info.distance)
            .min()
            .unwrap_or(best)
    };

    // 最后算暗杠候选：某种牌在手牌与副露中已用满四张。
    let mut ankan_to: Vec<(usize, EfficiencyInfo)> = Vec::new();
    if options.allow_ankan {
        for (dense, count) in used.iter().enumerate() {
            if *count != u16::from(catalog.copies(dense)) || pos.is_lack(dense) {
                continue;
            }
            let mut sub = pos.clone();
            let mut removed = 0;
            while removed < 4 {
                match sub.without_tile(dense) {
                    Some(next) => {
                        sub = next;
                        removed += 1;
                    }
                    None => break,
                }
            }
            sub.add_meld(dense, 4);
            sub.add_meld_group();
            let mut info = regular_without_got(
                &sub,
                catalog,
                CalcOptions {
                    allow_ankan: false,
                    ..options
                },
            );
            info.dead_tiles = sub.dead;
            info = apply_dead(info, sub.dead);
            ankan_to.push((dense, info));
        }
        if options.best_only {
            ankan_to.retain(|(_, info)| info.distance == distance);
        }
    }

    EfficiencyInfo {
        discard_to_distance: Some(
            discard_to
                .into_iter()
                .map(|(dense, info)| (Tile::new(catalog.kind(dense)), info))
                .collect(),
        ),
        concealed_quad_to_advance: Some(
            ankan_to
                .into_iter()
                .map(|(dense, info)| (Tile::new(catalog.kind(dense)), info))
                .collect(),
        ),
        ..EfficiencyInfo::empty(distance, best)
    }
}

/// 好型进张：进张后最大的打法进张数大于 4。对齐 冻结基线 `getGoodShapeAdvance`。
fn get_good_shape_advance(
    pos: &Position,
    catalog: &Catalog,
    remaining: &[i32],
    advance: &BTreeSet<usize>,
) -> Vec<usize> {
    let mut good_shape = Vec::new();
    for adv in advance {
        let got = pos.with_tile(*adv);
        let after = regular_with_got(
            &got,
            catalog,
            CalcOptions {
                calc_good_shape_advance: false,
                calc_improvement: false,
                best_only: true,
                allow_ankan: false,
            },
        );
        let mut adjusted = remaining.to_vec();
        adjusted[*adv] -= 1;
        let after = fill_num_by_remaining(after, &mut adjusted, catalog);
        let best_advance_num = after
            .discard_to_distance
            .as_ref()
            .map(|list| {
                list.iter()
                    .map(|(_, info)| info.advance_count)
                    .max()
                    .unwrap_or(0)
            })
            .unwrap_or(0);
        if best_advance_num > 4 {
            good_shape.push(*adv);
        }
    }
    good_shape
}

/// 改良张：摸上后能让进张数增加的牌。对齐 冻结基线 `fillImprovement`。
fn fill_improvement(
    pos: &Position,
    catalog: &Catalog,
    remaining: &[i32],
    shanten_num: i8,
    advance_more_than: u32,
    try_all_tile: bool,
) -> (ImprovementMap, ImprovementMap) {
    // 冻结基线 在“换听”分支取全部牌种，不再按剩余张数过滤，
    // 因此已被自己用满的牌种同样会作为改良张参与比较。
    let zone: BTreeSet<usize> = if try_all_tile {
        (0..catalog.search_len())
            .filter(|dense| !pos.is_lack(*dense))
            .collect()
    } else {
        let mut candidates = BTreeSet::new();
        for (dense, count) in pos.concealed.iter().enumerate() {
            if *count == 0 {
                continue;
            }
            let kind = catalog.kind(dense);
            if !kind.suit().is_suited() {
                continue;
            }
            for cling in cling_of(catalog, dense) {
                candidates.insert(cling);
            }
        }
        candidates
            .into_iter()
            .filter(|dense| remaining[*dense] > 0 && !pos.is_lack(*dense))
            .collect()
    };

    let mut improvement: Vec<(Tile, Vec<Improvement>)> = Vec::new();
    for tile in zone {
        let got = pos.with_tile(tile);
        let after = regular_with_got(
            &got,
            catalog,
            CalcOptions {
                calc_good_shape_advance: false,
                calc_improvement: false,
                best_only: true,
                allow_ankan: false,
            },
        );
        if after.distance != shanten_num {
            continue;
        }

        let mut adjusted = remaining.to_vec();
        adjusted[tile] -= 1;
        let mut list: Vec<Improvement> = Vec::new();
        let mut max_advance_num = advance_more_than;
        if let Some(discards) = after.discard_to_distance.as_ref() {
            for (discard, sub) in discards {
                let advance_count = sub
                    .advance
                    .iter()
                    .filter_map(|adv| dense_of(catalog, *adv).map(|dense| adjusted[dense]))
                    .sum::<i32>()
                    .max(0) as u32;
                if advance_count > max_advance_num {
                    list.clear();
                    max_advance_num = advance_count;
                }
                if advance_count == max_advance_num {
                    list.push(Improvement {
                        discard: *discard,
                        advance: sub.advance.clone(),
                        advance_count,
                    });
                }
            }
        }
        list.sort_by_key(|item| item.discard);

        if max_advance_num != advance_more_than {
            improvement.push((Tile::new(catalog.kind(tile)), list));
        }
    }

    let good_shape = improvement
        .iter()
        .filter(|(_, list)| {
            list.first()
                .map(|item| item.advance_count >= 5)
                .unwrap_or(false)
        })
        .cloned()
        .collect();
    (improvement, good_shape)
}

// ---------------------------------------------------------------------------
// 七对
// ---------------------------------------------------------------------------

/// 七对子的手牌形：已有对子与浮牌。
///
/// `pairs` 允许同一牌种出现两次：川麻龙七对与国标七对 + 四归一需要把四张同牌计为两个对子。
/// 严格模式使用 `remaining` 记录浮牌；允许四张同牌时只需 `pairs`，`remaining` 为空。
#[derive(Clone, Debug)]
struct ChitoiPattern {
    pairs: Vec<usize>,
    remaining: Vec<usize>,
}

fn chitoi_pattern(pos: &Position, allow_quad: bool) -> ChitoiPattern {
    let mut pairs = Vec::new();
    let mut remaining = Vec::new();
    for (dense, count) in pos.search.iter().enumerate() {
        if *count >= 2 {
            let pair_count = if allow_quad { *count / 2 } else { 1 };
            for _ in 0..pair_count {
                pairs.push(dense);
            }
            if !allow_quad {
                for _ in 0..(*count - 2) {
                    remaining.push(dense);
                }
            }
        } else if *count == 1 {
            remaining.push(dense);
        }
    }
    ChitoiPattern { pairs, remaining }
}

pub(crate) fn chitoi_info(
    pos: &Position,
    catalog: &Catalog,
    allow_quad: bool,
    options: CalcOptions,
) -> EfficiencyInfo {
    // 冻结基线 以门清张数是否等于 13 区分未摸牌与已摸牌。
    if pos.concealed_len == 13 {
        chitoi_without_got(pos, catalog, allow_quad)
    } else {
        chitoi_with_got(pos, catalog, allow_quad, options)
    }
}

fn seven_pairs_distance_value(pattern: &ChitoiPattern, allow_quad: bool) -> i8 {
    if allow_quad {
        return 6 - pattern.pairs.len() as i8;
    }

    let mut tile_set: BTreeSet<usize> = pattern.pairs.iter().copied().collect();
    tile_set.extend(pattern.remaining.iter().copied());
    if tile_set.len() >= 7 {
        6 - pattern.pairs.len() as i8
    } else {
        6 - pattern.pairs.len() as i8 + (7 - tile_set.len() as i8)
    }
}

fn chitoi_without_got(pos: &Position, catalog: &Catalog, allow_quad: bool) -> EfficiencyInfo {
    let pattern = chitoi_pattern(pos, allow_quad);
    let distance = seven_pairs_distance_value(&pattern, allow_quad);

    let advance: BTreeSet<usize> = if allow_quad {
        pos.search
            .iter()
            .enumerate()
            .filter(|(dense, count)| **count % 2 == 1 && **count < catalog.copies(*dense))
            .map(|(dense, _)| dense)
            .collect()
    } else {
        let mut tile_set: BTreeSet<usize> = pattern.pairs.iter().copied().collect();
        tile_set.extend(pattern.remaining.iter().copied());
        if tile_set.len() >= 7 {
            pattern
                .remaining
                .iter()
                .copied()
                .filter(|dense| {
                    !pattern.pairs.contains(dense) && pos.search[*dense] < catalog.copies(*dense)
                })
                .collect()
        } else {
            (0..catalog.search_len())
                .filter(|dense| {
                    !pattern.pairs.contains(dense)
                        && pos.search[*dense] < catalog.copies(*dense)
                        && !pos.is_lack(*dense)
                })
                .collect()
        }
    };

    EfficiencyInfo {
        advance: to_tiles(catalog, &advance),
        ..EfficiencyInfo::empty(distance, distance)
    }
    .with_without_got_defaults()
}

fn chitoi_with_got(
    pos: &Position,
    catalog: &Catalog,
    allow_quad: bool,
    options: CalcOptions,
) -> EfficiencyInfo {
    let pattern = chitoi_pattern(pos, allow_quad);
    let distance = seven_pairs_distance_value(&pattern, allow_quad);

    let mut discard_to: Vec<(usize, EfficiencyInfo)> = Vec::new();
    for discard in 0..catalog.search_len() {
        if pos.concealed[discard] == 0 {
            continue;
        }
        let Some(sub) = pos.without_tile(discard) else {
            continue;
        };
        let mut info = chitoi_without_got(&sub, catalog, allow_quad);
        info.dead_tiles = sub.dead;
        info = apply_dead(info, sub.dead);
        if options.best_only && info.distance != distance {
            continue;
        }
        discard_to.push((discard, info));
    }

    EfficiencyInfo {
        discard_to_distance: Some(
            discard_to
                .into_iter()
                .map(|(dense, info)| (Tile::new(catalog.kind(dense)), info))
                .collect(),
        ),
        concealed_quad_to_advance: Some(Vec::new()),
        ..EfficiencyInfo::empty(distance, distance)
    }
}

// ---------------------------------------------------------------------------
// 国士无双
// ---------------------------------------------------------------------------

pub(crate) fn kokushi_info(
    pos: &Position,
    catalog: &Catalog,
    options: CalcOptions,
) -> EfficiencyInfo {
    if pos.concealed_len == 13 {
        kokushi_without_got(pos, catalog)
    } else {
        kokushi_with_got(pos, catalog, options)
    }
}

/// 国士的幺九牌种与是否已有重复幺九牌。
struct KokushiPattern {
    yaochu: BTreeSet<usize>,
    repeated: bool,
}

fn kokushi_pattern(pos: &Position, catalog: &Catalog) -> KokushiPattern {
    let mut yaochu = BTreeSet::new();
    let mut repeated = false;
    for (dense, count) in pos.search.iter().enumerate() {
        if *count == 0 || !catalog.is_terminal_or_honor(dense) {
            continue;
        }
        if !yaochu.insert(dense) || *count >= 2 {
            repeated = true;
        }
    }
    KokushiPattern { yaochu, repeated }
}

fn thirteen_orphans_distance_value(pattern: &KokushiPattern) -> i8 {
    if pattern.repeated {
        12 - pattern.yaochu.len() as i8
    } else {
        13 - pattern.yaochu.len() as i8
    }
}

/// 在局幺九牌种（排除定缺花色）。
fn terminal_or_honor_kinds(pos: &Position, catalog: &Catalog) -> BTreeSet<usize> {
    (0..catalog.search_len())
        .filter(|dense| catalog.is_terminal_or_honor(*dense) && !pos.is_lack(*dense))
        .collect()
}

fn kokushi_without_got(pos: &Position, catalog: &Catalog) -> EfficiencyInfo {
    let pattern = kokushi_pattern(pos, catalog);
    let distance = thirteen_orphans_distance_value(&pattern);
    let all_yaochu = terminal_or_honor_kinds(pos, catalog);

    if pattern.repeated {
        // 非十三面：只能等尚未成对的幺九牌。
        let advance: BTreeSet<usize> = all_yaochu
            .iter()
            .copied()
            .filter(|dense| !pattern.yaochu.contains(dense))
            .collect();
        EfficiencyInfo {
            advance: to_tiles(catalog, &advance),
            ..EfficiencyInfo::empty(distance, distance)
        }
        .with_without_got_defaults()
    } else {
        // 十三面：任意幺九牌都是进张，且天然好型。
        let advance = to_tiles(catalog, &all_yaochu);
        EfficiencyInfo {
            advance: advance.clone(),
            good_shape_advance: if distance == 1 { Some(advance) } else { None },
            good_shape_advance_count: if distance == 1 { Some(0) } else { None },
            ..EfficiencyInfo::empty(distance, distance)
        }
        .with_without_got_defaults()
    }
}

fn kokushi_with_got(pos: &Position, catalog: &Catalog, options: CalcOptions) -> EfficiencyInfo {
    let distance = thirteen_orphans_distance_value(&kokushi_pattern(pos, catalog));

    let mut discard_to: Vec<(usize, EfficiencyInfo)> = Vec::new();
    for discard in 0..catalog.search_len() {
        if pos.concealed[discard] == 0 {
            continue;
        }
        let Some(sub) = pos.without_tile(discard) else {
            continue;
        };
        let mut info = kokushi_without_got(&sub, catalog);
        info.dead_tiles = sub.dead;
        info = apply_dead(info, sub.dead);
        if options.best_only && info.distance != distance {
            continue;
        }
        discard_to.push((discard, info));
    }

    EfficiencyInfo {
        discard_to_distance: Some(
            discard_to
                .into_iter()
                .map(|(dense, info)| (Tile::new(catalog.kind(dense)), info))
                .collect(),
        ),
        concealed_quad_to_advance: Some(Vec::new()),
        ..EfficiencyInfo::empty(distance, distance)
    }
}

// ---------------------------------------------------------------------------
// 无将（全不靠/七星不靠）
// ---------------------------------------------------------------------------

/// 无将候选池的 6 种「花色 → 起始数字」排列，与 [`KnittedStraight::detect`] 的枚举顺序一致。
const NO_PAIR_PERMS: [[u8; 3]; 6] = [
    [1, 2, 3],
    [1, 3, 2],
    [2, 1, 3],
    [2, 3, 1],
    [3, 1, 2],
    [3, 2, 1],
];

/// 无将形态向听分析；手牌含副露或不存在兼容排列时返回 `None`（即不产出无将结果）。
pub(crate) fn no_pair_info(
    pos: &Position,
    catalog: &Catalog,
    options: CalcOptions,
) -> Option<EfficiencyInfo> {
    if pos.melds_total != 0 {
        return None;
    }
    if pos.concealed_len % 3 == 1 {
        no_pair_without_got(pos, catalog)
    } else {
        no_pair_with_got(pos, catalog, options)
    }
}

/// 某排列下的 16 张候选池：9 张组合龙序数牌（每花色 3 张）+ 7 种字牌。
fn no_pair_pool(catalog: &Catalog, perm: [u8; 3]) -> BTreeSet<usize> {
    let mut pool = BTreeSet::new();
    for suit in Suit::SUITED {
        let start = perm[suit.index() as usize];
        for rank in [start, start + 3, start + 6] {
            if let Some(kind) = TileKind::from_parts(suit, rank) {
                if let Some(dense) = dense_of_kind(catalog, kind) {
                    pool.insert(dense);
                }
            }
        }
    }
    for (dense, kind) in (0..catalog.search_len()).map(|dense| (dense, catalog.kind(dense))) {
        if kind.suit() == Suit::Honor {
            pool.insert(dense);
        }
    }
    pool
}

/// 选择与手牌序数牌兼容的排列，返回（排列、候选池、matched）。
///
/// 同一花色内所有序数牌必须模 3 同余（否则与 `147`/`258`/`369` 错位，无兼容排列）；
/// 兼容排列可能有多个（未出现的花色自由），取 `matched` 最大者，并列时取枚举顺序靠前者。
fn no_pair_perm(pos: &Position, catalog: &Catalog) -> Option<([u8; 3], BTreeSet<usize>, usize)> {
    // 每花色已出现序数牌要求的起始数字（rank mod 3，0 记为 3）。
    let mut required = [None::<u8>; 3];
    for (dense, count) in pos.search.iter().enumerate().take(catalog.search_len()) {
        if *count == 0 {
            continue;
        }
        let kind = catalog.kind(dense);
        if kind.suit() == Suit::Honor {
            continue;
        }
        let remainder = kind.rank() % 3;
        let start = if remainder == 0 { 3 } else { remainder };
        let index = kind.suit().index() as usize;
        match required[index] {
            None => required[index] = Some(start),
            Some(existing) if existing == start => {}
            _ => return None,
        }
    }

    let mut best: Option<([u8; 3], BTreeSet<usize>, usize)> = None;
    for perm in NO_PAIR_PERMS {
        let compatible = required
            .iter()
            .enumerate()
            .all(|(suit, req)| req.map_or(true, |start| perm[suit] == start));
        if !compatible {
            continue;
        }
        let pool = no_pair_pool(catalog, perm);
        // 兼容排列下手牌全部落在池内，matched 即手牌中不同牌种数（重复只计 1 种）。
        let matched = pool.iter().filter(|dense| pos.search[**dense] > 0).count();
        let better = best
            .as_ref()
            .map_or(true, |(_, _, best_matched)| matched > *best_matched);
        if better {
            best = Some((perm, pool, matched));
        }
    }
    best
}

/// 未摸牌（3n+1）的无将分析：距离 `13 - matched`，进张为池内尚未出现的牌种。
fn no_pair_without_got(pos: &Position, catalog: &Catalog) -> Option<EfficiencyInfo> {
    let (_, pool, matched) = no_pair_perm(pos, catalog)?;
    let distance = 13 - matched as i8;
    let advance: BTreeSet<usize> = pool
        .iter()
        .copied()
        .filter(|dense| pos.search[*dense] == 0 && !pos.is_lack(*dense))
        .collect();
    Some(EfficiencyInfo {
        advance: to_tiles(catalog, &advance),
        ..EfficiencyInfo::empty(distance, distance)
    })
}

/// 已摸牌（3n+2）的无将分析：为每种可弃牌重算 13 张距离。
fn no_pair_with_got(
    pos: &Position,
    catalog: &Catalog,
    options: CalcOptions,
) -> Option<EfficiencyInfo> {
    let (_, _, matched) = no_pair_perm(pos, catalog)?;
    let distance = 13 - matched as i8;

    let mut discard_to: Vec<(usize, EfficiencyInfo)> = Vec::new();
    for discard in 0..catalog.search_len() {
        if pos.concealed[discard] == 0 {
            continue;
        }
        let Some(sub) = pos.without_tile(discard) else {
            continue;
        };
        let Some(mut info) = no_pair_without_got(&sub, catalog) else {
            continue;
        };
        info.dead_tiles = sub.dead;
        info = apply_dead(info, sub.dead);
        if options.best_only && info.distance != distance {
            continue;
        }
        discard_to.push((discard, info));
    }

    Some(EfficiencyInfo {
        discard_to_distance: Some(
            discard_to
                .into_iter()
                .map(|(dense, info)| (Tile::new(catalog.kind(dense)), info))
                .collect(),
        ),
        concealed_quad_to_advance: Some(Vec::new()),
        ..EfficiencyInfo::empty(distance, distance)
    })
}

// ---------------------------------------------------------------------------
// 并集合并与张数折算
// ---------------------------------------------------------------------------

/// 合并各和牌形的弃牌结果。对齐 冻结基线 `mergeIntoWithGot`。
fn merge_with_got(
    target: &mut BTreeMap<usize, EfficiencyInfo>,
    target_shanten: i8,
    source: &TileToDistance,
    catalog: &Catalog,
    best_only: bool,
) {
    for (tile, sub) in source {
        if best_only && sub.distance != target_shanten {
            continue;
        }
        let Some(dense) = dense_of(catalog, *tile) else {
            continue;
        };
        match target.get_mut(&dense) {
            None => {
                target.insert(dense, sub.clone());
            }
            Some(old) => {
                let structural_distance = old.structural_distance.min(sub.structural_distance);
                if old.distance > sub.distance {
                    let mut replaced = sub.clone();
                    replaced.structural_distance = structural_distance;
                    *old = replaced;
                } else if old.distance == sub.distance {
                    let mut advance: BTreeSet<usize> = dense_of_set(catalog, &old.advance);
                    advance.extend(dense_of_set(catalog, &sub.advance));
                    old.advance = to_tiles(catalog, &advance);
                    old.good_shape_advance =
                        match (&sub.good_shape_advance, &old.good_shape_advance) {
                            (Some(new), Some(previous)) => {
                                let mut union: BTreeSet<usize> = dense_of_set(catalog, previous);
                                union.extend(dense_of_set(catalog, new));
                                Some(to_tiles(catalog, &union))
                            }
                            _ => None,
                        };
                    old.structural_distance = structural_distance;
                }
            }
        }
    }
}

/// 按剩余张数折算所有进张数。对齐 冻结基线 `fillNumByRemaining`。
pub(crate) fn fill_num(
    mut info: EfficiencyInfo,
    used: &[u16],
    catalog: &Catalog,
) -> EfficiencyInfo {
    let mut remaining = remaining_of(used, catalog);
    fill_num_inner(&mut info, &mut remaining, catalog);
    info
}

fn remaining_of(used: &[u16], catalog: &Catalog) -> Vec<i32> {
    (0..catalog.search_len())
        .map(|dense| i32::from(catalog.copies(dense)) - i32::from(used[dense]))
        .collect()
}

fn fill_num_by_remaining(
    mut info: EfficiencyInfo,
    remaining: &mut [i32],
    catalog: &Catalog,
) -> EfficiencyInfo {
    fill_num_inner(&mut info, remaining, catalog);
    info
}

fn fill_num_inner(info: &mut EfficiencyInfo, remaining: &mut [i32], catalog: &Catalog) {
    if let Some(list) = info.discard_to_distance.as_mut() {
        for (_, sub) in list.iter_mut() {
            fill_num_inner(sub, remaining, catalog);
        }
    }
    if let Some(list) = info.concealed_quad_to_advance.as_mut() {
        for (_, sub) in list.iter_mut() {
            fill_num_inner(sub, remaining, catalog);
        }
    }

    info.advance_count = info
        .advance
        .iter()
        .filter_map(|tile| dense_of(catalog, *tile))
        .map(|dense| remaining[dense])
        .sum::<i32>()
        .max(0) as u32;

    info.good_shape_advance_count = info.good_shape_advance.as_ref().map(|list| {
        list.iter()
            .filter_map(|tile| dense_of(catalog, *tile))
            .map(|dense| remaining[dense])
            .sum::<i32>()
            .max(0) as u32
    });

    if let Some(map) = info.improvement.as_mut() {
        let total = fill_improvement_num(map, remaining, catalog);
        info.improvement_count = Some(total);
    }
    if let Some(map) = info.good_shape_improvement.as_mut() {
        let total = fill_improvement_num(map, remaining, catalog);
        info.good_shape_improvement_count = Some(total);
    }
}

fn fill_improvement_num(
    map: &mut [(Tile, Vec<Improvement>)],
    remaining: &mut [i32],
    catalog: &Catalog,
) -> u32 {
    let total = map
        .iter()
        .filter_map(|(key, _)| dense_of(catalog, *key))
        .map(|dense| remaining[dense])
        .sum::<i32>()
        .max(0) as u32;

    for (key, list) in map.iter_mut() {
        let Some(dense) = dense_of(catalog, *key) else {
            continue;
        };
        // 摸上改良张后该牌种少一张。
        remaining[dense] -= 1;
        for item in list.iter_mut() {
            item.advance_count = item
                .advance
                .iter()
                .filter_map(|tile| dense_of(catalog, *tile))
                .map(|adv| remaining[adv])
                .sum::<i32>()
                .max(0) as u32;
        }
        remaining[dense] += 1;
    }

    total
}

/// 定缺死牌抬升有效向听数，结构向听数保持不变。
pub(crate) fn apply_dead(mut info: EfficiencyInfo, dead: u8) -> EfficiencyInfo {
    let dead_shanten = dead as i8;
    if dead > 0 && dead_shanten > info.distance {
        info.distance = dead_shanten;
    }
    info.dead_tiles = dead;
    info
}

// ---------------------------------------------------------------------------
// 牌种与稠密索引
// ---------------------------------------------------------------------------

pub(crate) fn dense_of(catalog: &Catalog, tile: Tile) -> Option<usize> {
    dense_of_kind(catalog, tile.kind())
}

fn dense_of_kind(catalog: &Catalog, kind: TileKind) -> Option<usize> {
    let dense = catalog.dense(kind)?;
    (dense < catalog.search_len()).then_some(dense)
}

fn dense_of_set(catalog: &Catalog, tiles: &[Tile]) -> BTreeSet<usize> {
    tiles
        .iter()
        .filter_map(|tile| dense_of(catalog, *tile))
        .collect()
}

fn to_tiles(catalog: &Catalog, dense: &BTreeSet<usize>) -> Vec<Tile> {
    dense
        .iter()
        .map(|dense| Tile::new(catalog.kind(*dense)))
        .collect()
}

fn sum_advance(advance: &BTreeSet<usize>, remaining: &[i32]) -> u32 {
    advance
        .iter()
        .map(|dense| remaining[*dense])
        .sum::<i32>()
        .max(0) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tile(text: &str) -> Tile {
        Tile::parse(text).expect("合法牌张")
    }

    #[test]
    fn tatsu_parse_and_waiting() {
        let ryanmen = PartialSet::parse(tile("7m"), tile("6m")).expect("两面");
        assert_eq!(ryanmen.kind(), PartialSetKind::TwoSided);
        assert_eq!(ryanmen.first(), tile("6m"));
        assert_eq!(ryanmen.waiting_tiles(), vec![tile("5m"), tile("8m")]);

        let penchan = PartialSet::parse(tile("1m"), tile("2m")).expect("边张");
        assert_eq!(penchan.kind(), PartialSetKind::Edge);
        assert_eq!(penchan.waiting_tiles(), vec![tile("3m")]);

        let kanchan = PartialSet::parse(tile("4m"), tile("6m")).expect("坎张");
        assert_eq!(kanchan.kind(), PartialSetKind::Inside);
        assert_eq!(kanchan.waiting_tiles(), vec![tile("5m")]);

        assert_eq!(PartialSet::parse(tile("1m"), tile("9m")), None);
        assert_eq!(PartialSet::parse(tile("1m"), tile("4p")), None);
        assert_eq!(PartialSet::parse(tile("1z"), tile("2z")), None);
    }

    #[test]
    fn tatsu_with_waiting_builds_sequence() {
        let ryanmen = PartialSet::two_sided(tile("6m"));
        let meld = ryanmen.with_waiting(tile("5m")).expect("顺子");
        assert_eq!(meld.tile(), tile("5m"));
        let meld = ryanmen.with_waiting(tile("8m")).expect("顺子");
        assert_eq!(meld.tile(), tile("6m"));
        assert_eq!(ryanmen.with_waiting(tile("9m")), None);
    }
}
