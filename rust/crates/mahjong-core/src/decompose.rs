//! 和牌分解：把 14 张手牌拆成标准形、七对或十三幺的全部合法分解。

use crate::catalog::Catalog;
use crate::efficiency::HandContext;
use crate::error::Error;
use crate::hand::Hand;
use crate::meld::MeldKind;
use crate::tile::{Tile, TileKind};
use crate::variant::{Form, Variant};

/// 面子来源。暗杠视为门内，不破坏门清。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MeldSource {
    Concealed,
    Melded,
}

/// 分解出的一组面子。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MeldSlot {
    pub kind: MeldKind,
    pub tile: Tile,
    pub source: MeldSource,
}

impl MeldSlot {
    /// 该面子占用的牌数（杠为 4 张）。
    pub fn tile_count(self) -> usize {
        match self.kind {
            MeldKind::Kong | MeldKind::ConcealedKong => 4,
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
            MeldKind::Chow => {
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
            MeldKind::Pung => vec![self.tile; 3],
            MeldKind::Kong | MeldKind::ConcealedKong => vec![self.tile; 4],
        }
    }

    pub fn is_pung(self) -> bool {
        matches!(
            self.kind,
            MeldKind::Pung | MeldKind::Kong | MeldKind::ConcealedKong
        )
    }

    pub fn is_kong(self) -> bool {
        matches!(self.kind, MeldKind::Kong | MeldKind::ConcealedKong)
    }

    pub fn is_chow(self) -> bool {
        self.kind == MeldKind::Chow
    }
}

/// 和牌分解。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Decomposition {
    Standard { melds: Vec<MeldSlot>, pair: Tile },
    SevenPairs { pairs: Vec<Tile> },
    ThirteenOrphans { pair: Tile },
}

impl Decomposition {
    /// 雀头；七对形返回第一对。
    ///
    /// # Panics
    ///
    /// `SevenPairs` 分解必须至少含一对。空 `pairs` 只能由手工构造产生，
    /// 正常的 `winning_shapes` 输出不会为空。
    pub fn pair(&self) -> Tile {
        match self {
            Decomposition::Standard { pair, .. } => *pair,
            Decomposition::SevenPairs { pairs } => {
                debug_assert!(!pairs.is_empty(), "七对分解必须至少含一对");
                pairs[0]
            }
            Decomposition::ThirteenOrphans { pair } => *pair,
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
}

/// 听牌形。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wait {
    Pair,
    DoublePair,
    TwoSided,
    Inside,
    Edge,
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
    /// 雀头，委托 [`Decomposition::pair`]。
    ///
    /// # Panics
    ///
    /// 手工构造的空七对分解会 panic；`winning_shapes` 的输出不会为空。
    pub fn pair(&self) -> Tile {
        self.decomposition.pair()
    }

    pub fn melds(&self) -> &[MeldSlot] {
        self.decomposition.melds()
    }

    /// 门清：所有副露都是暗杠。
    pub fn is_concealed(&self) -> bool {
        self.melds().iter().all(|meld| {
            meld.source == MeldSource::Concealed || meld.kind == MeldKind::ConcealedKong
        })
    }

    /// 该面子在计分时是否算作明面（荣和双碰的刻子按明刻计）。
    ///
    /// # Panics
    ///
    /// `index` 必须小于 `self.melds().len()`。
    pub fn is_open_meld(&self, index: usize) -> bool {
        let meld = self.melds()[index];
        if meld.source == MeldSource::Melded && meld.kind != MeldKind::ConcealedKong {
            return true;
        }
        !self.self_draw && self.wait == Wait::DoublePair && self.winning_meld == Some(index)
    }

    /// 该面子是否为暗刻。
    ///
    /// # Panics
    ///
    /// `index` 必须小于 `self.melds().len()`。
    pub fn is_concealed_pung(&self, index: usize) -> bool {
        let meld = self.melds()[index];
        meld.is_pung() && !meld.is_kong() && !self.is_open_meld(index)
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
                enumerate_standard(&concealed, catalog, concealed_melds, &mut decompositions);
                for (mut melds, pair) in decompositions {
                    for meld in hand.melds() {
                        melds.push(MeldSlot {
                            kind: meld.kind(),
                            tile: meld.tile(),
                            source: MeldSource::Melded,
                        });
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
        }
    }

    Ok(shapes)
}

fn enumerate_standard(
    counts: &[u8],
    catalog: &Catalog,
    melds_needed: usize,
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
                kind: MeldKind::Pung,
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
                kind: MeldKind::Chow,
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
        } else if meld.kind == MeldKind::Pung && meld.tile.kind() == winning_tile.kind() {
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
