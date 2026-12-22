//! 和牌分解：把 14 张手牌拆成标准形、七对或十三幺的全部合法分解。

use crate::catalog::Catalog;
use crate::efficiency::HandContext;
use crate::error::Error;
use crate::hand::Hand;
use crate::meld::{Meld, MeldKind};
use crate::tile::{Suit, Tile, TileKind};
use crate::variant::{Form, Variant};

/// 面子来源。暗杠视为门内，不破坏门清。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MeldSource {
    Concealed,
    Melded,
}

/// 和牌分解视图中的面子种类。
///
/// `KnittedChow` 是组合龙顺子（`147` / `258` / `369`），只由和牌分解产生，
/// MUST NOT 通过 [`Meld`] 声明为副露；`tile` 为该组起始牌（`1m` 表示 `147m`）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MeldSlotKind {
    Chow,
    KnittedChow,
    Pung,
    Kong,
    ConcealedKong,
}

impl MeldSlotKind {
    /// 由可声明副露种类映射；组合龙顺子没有对应的 `MeldKind`。
    pub fn from_meld(kind: MeldKind) -> MeldSlotKind {
        match kind {
            MeldKind::Chow => MeldSlotKind::Chow,
            MeldKind::Pung => MeldSlotKind::Pung,
            MeldKind::Kong => MeldSlotKind::Kong,
            MeldKind::ConcealedKong => MeldSlotKind::ConcealedKong,
        }
    }

    pub fn is_chow(self) -> bool {
        self == MeldSlotKind::Chow
    }

    pub fn is_knitted_chow(self) -> bool {
        self == MeldSlotKind::KnittedChow
    }

    /// 是否为顺子面子（普通顺子或组合龙顺子）。
    pub fn is_sequence(self) -> bool {
        matches!(self, MeldSlotKind::Chow | MeldSlotKind::KnittedChow)
    }

    pub fn is_pung(self) -> bool {
        matches!(
            self,
            MeldSlotKind::Pung | MeldSlotKind::Kong | MeldSlotKind::ConcealedKong
        )
    }

    pub fn is_kong(self) -> bool {
        matches!(self, MeldSlotKind::Kong | MeldSlotKind::ConcealedKong)
    }
}

/// 分解出的一组面子。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MeldSlot {
    pub kind: MeldSlotKind,
    pub tile: Tile,
    pub source: MeldSource,
}

impl MeldSlot {
    /// 由可声明副露构造分解槽。
    pub fn from_meld(meld: &Meld, source: MeldSource) -> MeldSlot {
        MeldSlot {
            kind: MeldSlotKind::from_meld(meld.kind()),
            tile: meld.tile(),
            source,
        }
    }

    /// 该面子占用的牌数（杠为 4 张）。
    pub fn tile_count(self) -> usize {
        match self.kind {
            MeldSlotKind::Kong | MeldSlotKind::ConcealedKong => 4,
            _ => 3,
        }
    }

    /// 展开该面子占用的牌。分解结果由搜索构造，顺子必然合法。
    ///
    /// # Panics
    ///
    /// 仅在 debug 构建下，手工构造的非法顺子会触发 `debug_assert`。
    pub fn tiles(self) -> Vec<Tile> {
        match self.kind {
            MeldSlotKind::Chow => {
                let kind = self.tile.kind();
                debug_assert!(
                    kind.suit().is_suited() && kind.rank() <= 7,
                    "分解出的顺子必须合法"
                );
                let mut tiles = vec![self.tile];
                for step in 1..=2u8 {
                    if let Some(next) = TileKind::from_parts(kind.suit(), kind.rank() + step) {
                        tiles.push(Tile::new(next));
                    }
                }
                tiles
            }
            MeldSlotKind::KnittedChow => {
                let kind = self.tile.kind();
                debug_assert!(
                    kind.suit().is_suited() && (1..=3).contains(&kind.rank()),
                    "组合龙顺子起始牌必须是序数 1/2/3"
                );
                let mut tiles = vec![self.tile];
                for step in [3u8, 6u8] {
                    if let Some(next) = TileKind::from_parts(kind.suit(), kind.rank() + step) {
                        tiles.push(Tile::new(next));
                    }
                }
                tiles
            }
            MeldSlotKind::Pung => vec![self.tile; 3],
            MeldSlotKind::Kong | MeldSlotKind::ConcealedKong => vec![self.tile; 4],
        }
    }

    pub fn is_pung(self) -> bool {
        self.kind.is_pung()
    }

    pub fn is_kong(self) -> bool {
        self.kind.is_kong()
    }

    pub fn is_chow(self) -> bool {
        self.kind.is_chow()
    }

    pub fn is_knitted_chow(self) -> bool {
        self.kind.is_knitted_chow()
    }

    /// 是否为顺子面子（普通顺子或组合龙顺子）。
    pub fn is_sequence(self) -> bool {
        self.kind.is_sequence()
    }
}

/// 和牌分解。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Decomposition {
    Standard {
        melds: Vec<MeldSlot>,
        pair: Tile,
    },
    SevenPairs {
        pairs: Vec<Tile>,
    },
    ThirteenOrphans {
        pair: Tile,
    },
    /// 无将：14 张互不重复的单张（全不靠 / 七星不靠），无雀头无面子。
    NoPair {
        tiles: Vec<Tile>,
    },
}

impl Decomposition {
    /// 雀头；七对形返回第一对，无将形返回 `None`。
    pub fn pair(&self) -> Option<Tile> {
        match self {
            Decomposition::Standard { pair, .. } => Some(*pair),
            Decomposition::SevenPairs { pairs } => {
                debug_assert!(!pairs.is_empty(), "七对分解必须至少含一对");
                pairs.first().copied()
            }
            Decomposition::ThirteenOrphans { pair } => Some(*pair),
            Decomposition::NoPair { .. } => None,
        }
    }

    pub fn melds(&self) -> &[MeldSlot] {
        match self {
            Decomposition::Standard { melds, .. } => melds,
            _ => &[],
        }
    }

    pub fn is_standard(&self) -> bool {
        matches!(self, Decomposition::Standard { .. })
    }

    pub fn is_no_pair(&self) -> bool {
        matches!(self, Decomposition::NoPair { .. })
    }
}

/// 听牌形。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wait {
    Pair,
    DoublePair,
    TwoSided,
    Inside,
    Edge,
    /// 无待牌：无将形态，或和牌张落在组合龙 9 张内。
    NoWait,
}

/// 组合龙（`147` / `258` / `369` 三花色不错位）的花色映射检测器。
///
/// `starts` 按花色索引（万/筒/索）存放各花色的起始数字（1/2/3）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct KnittedStraight {
    pub starts: [Option<u8>; 3],
}

impl KnittedStraight {
    /// 检测一组牌是否能落在「三花色分别对应 147/258/369 之一」的唯一映射上。
    ///
    /// 字牌与花牌忽略；每张序数牌必须落在所属花色的 `start / start+3 / start+6` 上，
    /// 且三个花色都必须出现。14 张互不重复时映射唯一。
    pub fn detect(tiles: &[Tile]) -> Option<KnittedStraight> {
        let mut ranks = [Vec::new(), Vec::new(), Vec::new()];
        for tile in tiles {
            let kind = tile.kind();
            if !kind.suit().is_suited() {
                continue;
            }
            ranks[kind.suit().index() as usize].push(kind.rank());
        }
        if ranks.iter().any(|list| list.is_empty()) {
            return None;
        }
        for perm in [
            [1u8, 2, 3],
            [1, 3, 2],
            [2, 1, 3],
            [2, 3, 1],
            [3, 1, 2],
            [3, 2, 1],
        ] {
            let fits = ranks.iter().enumerate().all(|(suit, list)| {
                list.iter()
                    .all(|rank| rank >= &perm[suit] && (*rank - perm[suit]) % 3 == 0)
            });
            if fits {
                return Some(KnittedStraight {
                    starts: [Some(perm[0]), Some(perm[1]), Some(perm[2])],
                });
            }
        }
        None
    }

    /// 某花色在该映射下的起始数字（1/2/3）。
    pub fn start_of(&self, suit: Suit) -> Option<u8> {
        self.starts[suit.index() as usize]
    }

    /// 三组九张是否全部集齐（此时无将形态同时满足组合龙）。
    pub fn is_complete(tiles: &[Tile]) -> bool {
        let Some(detected) = KnittedStraight::detect(tiles) else {
            return false;
        };
        Suit::SUITED.iter().all(|suit| {
            let start = detected
                .start_of(*suit)
                .expect("detect 成功时三花色都有起始数字");
            [start, start + 3, start + 6].iter().all(|rank| {
                tiles
                    .iter()
                    .any(|tile| tile.kind() == TileKind::from_parts(*suit, *rank).unwrap())
            })
        })
    }
}

/// 一个和牌形状：分解 + 和牌张的解释。
#[derive(Clone, Debug)]
pub struct WinningShape {
    pub decomposition: Decomposition,
    pub winning_tile: Tile,
    pub self_draw: bool,
    pub wait: Wait,
    /// 和牌张完成的面子在 `melds` 中的下标；单骑为 `None`。
    pub winning_meld: Option<usize>,
}

impl WinningShape {
    /// 雀头，委托 [`Decomposition::pair`]；无将形态返回 `None`。
    pub fn pair(&self) -> Option<Tile> {
        self.decomposition.pair()
    }

    pub fn melds(&self) -> &[MeldSlot] {
        self.decomposition.melds()
    }

    /// 门清：所有副露都是暗杠；无将形态没有副露，视为门清。
    pub fn is_concealed(&self) -> bool {
        self.melds().iter().all(|meld| {
            meld.source == MeldSource::Concealed || meld.kind == MeldSlotKind::ConcealedKong
        })
    }

    /// 该面子在计分时是否算作明面（荣和双碰的刻子按明刻计）。
    ///
    /// 等价于 `is_open_meld_with(index, true)`。
    ///
    /// # Panics
    ///
    /// `index` 必须小于 `self.melds().len()`。
    pub fn is_open_meld(&self, index: usize) -> bool {
        self.is_open_meld_with(index, true)
    }

    /// 带「荣和完成刻子是否按明刻计」开关的明面查询。
    ///
    /// `ron_winning_pung_open = true` 时，荣和双碰完成的那副刻子按明刻计；
    /// `false` 时按暗刻计。已声明的明副露始终为明面。
    ///
    /// # Panics
    ///
    /// `index` 必须小于 `self.melds().len()`。
    pub fn is_open_meld_with(&self, index: usize, ron_winning_pung_open: bool) -> bool {
        let meld = self.melds()[index];
        if meld.source == MeldSource::Melded && meld.kind != MeldSlotKind::ConcealedKong {
            return true;
        }
        ron_winning_pung_open
            && !self.self_draw
            && self.wait == Wait::DoublePair
            && self.winning_meld == Some(index)
    }

    /// 该面子是否为暗刻。等价于 `is_concealed_pung_with(index, true)`。
    ///
    /// # Panics
    ///
    /// `index` 必须小于 `self.melds().len()`。
    pub fn is_concealed_pung(&self, index: usize) -> bool {
        self.is_concealed_pung_with(index, true)
    }

    /// 带「荣和完成刻子是否按明刻计」开关的暗刻查询。
    ///
    /// # Panics
    ///
    /// `index` 必须小于 `self.melds().len()`。
    pub fn is_concealed_pung_with(&self, index: usize, ron_winning_pung_open: bool) -> bool {
        let meld = self.melds()[index];
        meld.is_pung() && !meld.is_kong() && !self.is_open_meld_with(index, ron_winning_pung_open)
    }
}

/// 枚举全部和牌形状。
pub fn winning_shapes(
    hand: &Hand,
    winning_tile: Tile,
    self_draw: bool,
    variant: &Variant,
    ctx: &HandContext,
) -> Result<Vec<WinningShape>, Error> {
    variant.validate(hand)?;
    variant.validate_lack_suit(ctx.lack_suit)?;
    if !variant.catalog.contains(winning_tile) {
        return Err(Error::TileNotInPlay(winning_tile));
    }
    let normalized = hand.normalized_tile_count();
    let agari_in_hand = normalized == variant.hand_size;
    if agari_in_hand && !hand.tiles().contains(&winning_tile) {
        return Err(Error::WinningTileNotInHand(winning_tile));
    }
    let total = normalized + usize::from(!agari_in_hand);
    if total != variant.hand_size {
        return Err(Error::InvalidTileCount(total));
    }

    // 定缺：和牌时不允许有缺门牌。
    if let Some(lack) = ctx.lack_suit {
        if hand
            .all_tiles()?
            .iter()
            .chain(std::iter::once(&winning_tile))
            .any(|tile| tile.kind().suit() == lack)
        {
            return Err(Error::Unsupported("定缺未清空，不能和牌".to_owned()));
        }
    }

    let catalog = &variant.catalog;
    let mut concealed = vec![0u8; catalog.search_len()];
    for tile in hand.tiles() {
        if let Some(dense) = catalog.dense(tile.kind()) {
            if dense < catalog.search_len() {
                concealed[dense] += 1;
            }
        }
    }
    if !agari_in_hand {
        if let Some(dense) = catalog.dense(winning_tile.kind()) {
            if dense < catalog.search_len() {
                concealed[dense] += 1;
            }
        }
    }

    let mut shapes = Vec::new();

    for form in &variant.forms {
        match form {
            Form::Standard => {
                let concealed_melds = variant.max_melds.saturating_sub(hand.melds().len());
                let mut decompositions = Vec::new();
                enumerate_standard(
                    &concealed,
                    catalog,
                    concealed_melds,
                    variant.supports_knitted_straight,
                    &mut decompositions,
                );
                for (mut melds, pair) in decompositions {
                    for meld in hand.melds() {
                        melds.push(MeldSlot::from_meld(meld, MeldSource::Melded));
                    }
                    for (wait, winning_meld) in wait_interpretations(&melds, pair, winning_tile) {
                        shapes.push(WinningShape {
                            decomposition: Decomposition::Standard {
                                melds: melds.clone(),
                                pair,
                            },
                            winning_tile,
                            self_draw,
                            wait,
                            winning_meld,
                        });
                    }
                }
            }
            Form::SevenPairs => {
                if hand.melds().is_empty() {
                    if let Some(pairs) =
                        seven_pairs(&concealed, catalog, variant.seven_pairs_allows_quad)
                    {
                        shapes.push(WinningShape {
                            decomposition: Decomposition::SevenPairs { pairs },
                            winning_tile,
                            self_draw,
                            wait: Wait::Pair,
                            winning_meld: None,
                        });
                    }
                }
            }
            Form::ThirteenOrphans => {
                if hand.melds().is_empty() {
                    if let Some(pair) = thirteen_orphans(&concealed, catalog) {
                        shapes.push(WinningShape {
                            decomposition: Decomposition::ThirteenOrphans { pair },
                            winning_tile,
                            self_draw,
                            wait: Wait::Pair,
                            winning_meld: None,
                        });
                    }
                }
            }
            Form::NoPair => {
                if hand.melds().is_empty() {
                    if let Some(tiles) = enumerate_no_pair(&concealed, catalog) {
                        shapes.push(WinningShape {
                            decomposition: Decomposition::NoPair { tiles },
                            winning_tile,
                            self_draw,
                            wait: Wait::NoWait,
                            winning_meld: None,
                        });
                    }
                }
            }
        }
    }

    Ok(shapes)
}

fn enumerate_standard(
    counts: &[u8],
    catalog: &Catalog,
    melds_needed: usize,
    allow_knitted: bool,
    out: &mut Vec<(Vec<MeldSlot>, Tile)>,
) {
    let len = counts.len();
    for pair_index in 0..len {
        if counts[pair_index] < 2 {
            continue;
        }
        let mut counts = counts.to_vec();
        counts[pair_index] -= 2;
        let pair = Tile::new(catalog.kind(pair_index));
        let mut picked = Vec::new();
        // 组合龙分支：6 种花色 → 起始数字排列，扣掉 9 张后压入 3 个 KnittedChow 槽。
        if allow_knitted && melds_needed >= 3 {
            for perm in [
                [1u8, 2, 3],
                [1, 3, 2],
                [2, 1, 3],
                [2, 3, 1],
                [3, 1, 2],
                [3, 2, 1],
            ] {
                let mut knitted_tiles = Vec::with_capacity(9);
                for (suit_index, start) in perm.iter().enumerate() {
                    let Some((range_start, len)) =
                        catalog.suit_range(Suit::from_index(suit_index as u8).expect("三门数牌"))
                    else {
                        continue;
                    };
                    let _ = len;
                    for offset in [0u8, 3, 6] {
                        let dense = range_start + (start - 1 + offset) as usize;
                        if counts[dense] >= 1 {
                            knitted_tiles.push(dense);
                        }
                    }
                }
                if knitted_tiles.len() != 9 {
                    continue;
                }
                for dense in &knitted_tiles {
                    counts[*dense] -= 1;
                }
                for (suit_index, start) in perm.iter().enumerate() {
                    let suit = Suit::from_index(suit_index as u8).expect("三门数牌");
                    let Some(kind) = TileKind::from_parts(suit, *start) else {
                        continue;
                    };
                    picked.push(MeldSlot {
                        kind: MeldSlotKind::KnittedChow,
                        tile: Tile::new(kind),
                        source: MeldSource::Concealed,
                    });
                }
                collect_melds(
                    &mut counts,
                    catalog,
                    0,
                    melds_needed - 3,
                    &mut picked,
                    out,
                    pair,
                );
                for _ in 0..3 {
                    picked.pop();
                }
                for dense in &knitted_tiles {
                    counts[*dense] += 1;
                }
            }
        }
        collect_melds(
            &mut counts,
            catalog,
            0,
            melds_needed,
            &mut picked,
            out,
            pair,
        );
    }
}

/// 无将分解：14 张互不重复且能落在组合龙映射上的单张。
fn enumerate_no_pair(counts: &[u8], catalog: &Catalog) -> Option<Vec<Tile>> {
    if counts.iter().any(|count| *count > 1) {
        return None;
    }
    let tiles: Vec<Tile> = counts
        .iter()
        .enumerate()
        .filter(|(_, count)| **count > 0)
        .map(|(dense, _)| Tile::new(catalog.kind(dense)))
        .collect();
    KnittedStraight::detect(&tiles)?;
    Some(tiles)
}

#[allow(clippy::too_many_arguments)]
fn collect_melds(
    counts: &mut [u8],
    catalog: &Catalog,
    begin: usize,
    remaining: usize,
    picked: &mut Vec<MeldSlot>,
    out: &mut Vec<(Vec<MeldSlot>, Tile)>,
    pair: Tile,
) {
    if remaining == 0 {
        if counts.iter().all(|count| *count == 0) {
            out.push((picked.clone(), pair));
        }
        return;
    }

    for i in begin..counts.len() {
        if counts[i] >= 3 {
            counts[i] -= 3;
            picked.push(MeldSlot {
                kind: MeldSlotKind::Pung,
                tile: Tile::new(catalog.kind(i)),
                source: MeldSource::Concealed,
            });
            collect_melds(counts, catalog, i, remaining - 1, picked, out, pair);
            picked.pop();
            counts[i] += 3;
        }

        let suit = catalog.suit_of(i);
        if suit.is_suited()
            && catalog.kind(i).rank() + 2 <= 9
            && counts[i] > 0
            && counts[i + 1] > 0
            && counts[i + 2] > 0
        {
            counts[i] -= 1;
            counts[i + 1] -= 1;
            counts[i + 2] -= 1;
            picked.push(MeldSlot {
                kind: MeldSlotKind::Chow,
                tile: Tile::new(catalog.kind(i)),
                source: MeldSource::Concealed,
            });
            collect_melds(counts, catalog, i, remaining - 1, picked, out, pair);
            picked.pop();
            counts[i] += 1;
            counts[i + 1] += 1;
            counts[i + 2] += 1;
        }
    }
}

fn wait_interpretations(
    melds: &[MeldSlot],
    pair: Tile,
    winning_tile: Tile,
) -> Vec<(Wait, Option<usize>)> {
    let mut waits = Vec::new();

    // 和牌张落在任一组合龙顺子内：该形状只产出 NoWait，
    // 不计边张/坎张/单钓将，也不再解释为将牌或普通面子。
    for (index, meld) in melds.iter().enumerate() {
        if meld.is_knitted_chow()
            && meld
                .tiles()
                .iter()
                .any(|tile| tile.kind() == winning_tile.kind())
        {
            return vec![(Wait::NoWait, Some(index))];
        }
    }

    if pair.kind() == winning_tile.kind() {
        waits.push((Wait::Pair, None));
    }

    for (index, meld) in melds.iter().enumerate() {
        // 副露面子由既有组合确定，不能作为和牌张完成的那个面子。
        if meld.source != MeldSource::Concealed {
            continue;
        }
        if meld.is_chow() {
            let low = meld.tile.kind().rank();
            let won = winning_tile.kind().rank();
            if meld.tile.kind().suit() != winning_tile.kind().suit() {
                continue;
            }
            let wait = if won == low + 1 {
                Wait::Inside
            } else if (won == low && low == 7) || (won == low + 2 && low == 1) {
                Wait::Edge
            } else if won == low || won == low + 2 {
                Wait::TwoSided
            } else {
                continue;
            };
            waits.push((wait, Some(index)));
        } else if meld.kind == MeldSlotKind::Pung && meld.tile.kind() == winning_tile.kind() {
            waits.push((Wait::DoublePair, Some(index)));
        }
    }

    waits
}

fn seven_pairs(counts: &[u8], catalog: &Catalog, allow_quad: bool) -> Option<Vec<Tile>> {
    let mut pairs = Vec::with_capacity(7);
    for (dense, count) in counts.iter().enumerate() {
        match *count {
            0 => {}
            2 => pairs.push(dense),
            4 if allow_quad => {
                pairs.push(dense);
                pairs.push(dense);
            }
            _ => return None,
        }
    }
    if pairs.len() != 7 {
        return None;
    }
    Some(
        pairs
            .into_iter()
            .map(|dense| Tile::new(catalog.kind(dense)))
            .collect(),
    )
}

fn thirteen_orphans(counts: &[u8], catalog: &Catalog) -> Option<Tile> {
    let mut pair = None;
    for (dense, count) in counts.iter().enumerate() {
        if *count == 0 {
            continue;
        }
        if !catalog.is_terminal_or_honor(dense) {
            return None;
        }
        match *count {
            1 => {}
            2 if pair.is_none() => pair = Some(Tile::new(catalog.kind(dense))),
            _ => return None,
        }
    }
    let yaochu_total = counts
        .iter()
        .enumerate()
        .filter(|(dense, count)| **count > 0 && catalog.is_terminal_or_honor(*dense))
        .count();
    if yaochu_total == 13 {
        pair
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::parse_tiles;

    fn shapes_of(text: &str, winning_tile: &str) -> Vec<WinningShape> {
        let variant = Variant::riichi();
        let hand = Hand::parse(text, &variant.catalog).unwrap();
        let winning_tile = Tile::parse(winning_tile).unwrap();
        winning_shapes(&hand, winning_tile, true, &variant, &HandContext::default()).unwrap()
    }

    #[test]
    fn finds_standard_decomposition() {
        let shapes = shapes_of("123m456m789m111p22s", "2s");
        assert!(!shapes.is_empty());
        assert!(shapes
            .iter()
            .any(|shape| matches!(shape.decomposition, Decomposition::Standard { .. })));
        assert!(shapes.iter().any(|shape| shape.wait == Wait::Pair));
    }

    #[test]
    fn finds_seven_pairs() {
        let shapes = shapes_of("1122m3344p5566s77z", "7z");
        assert!(shapes
            .iter()
            .any(|shape| matches!(shape.decomposition, Decomposition::SevenPairs { .. })));
    }

    #[test]
    fn finds_thirteen_orphans() {
        let shapes = shapes_of("19m19p19s1234567z1z", "1z");
        assert!(shapes
            .iter()
            .any(|shape| matches!(shape.decomposition, Decomposition::ThirteenOrphans { .. })));
    }

    #[test]
    fn ron_winning_pung_open_switch_flips_open_and_concealed_queries() {
        // 对碰荣和：和牌张 5s 补成刻子 555s。
        let variant = Variant::riichi();
        let hand = Hand::parse("123m111p222p44m55s", &variant.catalog).unwrap();
        let winning_tile = Tile::parse("5s").unwrap();
        let shapes = winning_shapes(
            &hand,
            winning_tile,
            false,
            &variant,
            &HandContext::default(),
        )
        .unwrap();
        let shape = shapes
            .iter()
            .find(|shape| shape.wait == Wait::DoublePair)
            .expect("应存在双碰听牌形");
        let index = shape.winning_meld.expect("双碰应指向和牌完成的刻子");

        // 默认 true：荣和完成刻子按明刻，旧方法行为不变。
        assert!(shape.is_open_meld(index));
        assert!(shape.is_open_meld_with(index, true));
        assert!(!shape.is_open_meld_with(index, false));
        assert!(!shape.is_concealed_pung(index));
        assert!(!shape.is_concealed_pung_with(index, true));
        assert!(shape.is_concealed_pung_with(index, false));
        assert_eq!(shape.concealed_pung_count(), 2);
        assert_eq!(shape.concealed_pung_count_with(true), 2);
        assert_eq!(shape.concealed_pung_count_with(false), 3);

        // 自摸时该开关不生效：自摸双碰的刻子本来就是暗刻。
        let tsumo_shapes =
            winning_shapes(&hand, winning_tile, true, &variant, &HandContext::default()).unwrap();
        let tsumo_shape = tsumo_shapes
            .iter()
            .find(|shape| shape.wait == Wait::DoublePair)
            .expect("自摸也应存在双碰听牌形");
        assert!(!tsumo_shape.is_open_meld_with(index, true));
        assert!(!tsumo_shape.is_open_meld_with(index, false));
    }

    #[test]
    fn rejects_incomplete_hand() {
        let variant = Variant::riichi();
        let hand = Hand::parse("123m456m789m11p2s5s", &variant.catalog).unwrap();
        let winning_tile = parse_tiles("4s").unwrap()[0];
        assert!(
            winning_shapes(&hand, winning_tile, true, &variant, &HandContext::default())
                .unwrap()
                .is_empty()
        );
    }
}
