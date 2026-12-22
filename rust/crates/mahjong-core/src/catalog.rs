//! 牌集描述：一种规则在局使用哪些牌种、每种几张。
//!
//! 牌集是“34 张 / 108 张 / 144 张”这类差异的唯一来源。搜索使用稠密索引，
//! 只遍历在局牌种；花牌排在最后，不进入形状搜索。

use crate::tile::{Suit, Tile, TileKind, HONOR_BASE, KIND_COUNT};

const ABSENT: u16 = u16::MAX;

/// 牌集。
#[derive(Clone, Debug)]
pub struct Catalog {
    kinds: Vec<TileKind>,
    dense_of: [u16; KIND_COUNT],
    copies: Vec<u8>,
    suit_of: Vec<Suit>,
    suit_start: [u16; 5],
    suit_len: [u8; 5],
    yaochu: Vec<bool>,
    dragon: Vec<bool>,
    wind: Vec<bool>,
    search_len: usize,
}

impl Catalog {
    pub fn builder() -> CatalogBuilder {
        CatalogBuilder::default()
    }

    /// 日麻：三门数牌 + 7 种字牌，每种 4 张。
    pub fn riichi() -> Catalog {
        CatalogBuilder::riichi().build()
    }

    /// 川麻：三门数牌，无字牌无花牌，每种 4 张。
    pub fn sichuan() -> Catalog {
        CatalogBuilder::sichuan().build()
    }

    /// 国标：三门数牌 + 7 种字牌 + 8 种花牌，数牌与字牌每种 4 张，花牌每种 1 张。
    pub fn mcr() -> Catalog {
        CatalogBuilder::mcr().build()
    }

    /// 在局牌种（稠密顺序）。
    pub fn kinds(&self) -> &[TileKind] {
        &self.kinds
    }

    /// 参与形状搜索的牌种数量（不含花牌）。
    pub fn search_len(&self) -> usize {
        self.search_len
    }

    /// 全部在局牌种数量（含花牌）。
    pub fn len(&self) -> usize {
        self.kinds.len()
    }

    pub fn is_empty(&self) -> bool {
        self.kinds.is_empty()
    }

    /// # Panics
    ///
    /// `dense` 必须来自本牌集的 `dense()` 返回值或 `0..len()` 区间。
    pub fn kind(&self, dense: usize) -> TileKind {
        self.kinds[dense]
    }

    /// 牌种到稠密索引；不在局返回 `None`。
    pub fn dense(&self, kind: TileKind) -> Option<usize> {
        let dense = self.dense_of[kind.index() as usize];
        (dense != ABSENT).then_some(dense as usize)
    }

    pub fn contains(&self, tile: Tile) -> bool {
        self.dense(tile.kind()).is_some()
    }

    /// 该牌种在牌集中的张数。
    ///
    /// # Panics
    ///
    /// `dense` 必须来自本牌集的 `dense()` 返回值或 `0..len()` 区间。
    pub fn copies(&self, dense: usize) -> u8 {
        self.copies[dense]
    }

    /// # Panics
    ///
    /// `dense` 必须来自本牌集的 `dense()` 返回值或 `0..len()` 区间。
    pub fn suit_of(&self, dense: usize) -> Suit {
        self.suit_of[dense]
    }

    /// 某花色的稠密区间 `(起始索引, 长度)`；花色不在局返回 `None`。
    pub fn suit_range(&self, suit: Suit) -> Option<(usize, u8)> {
        let start = self.suit_start[suit.index() as usize];
        if start == ABSENT {
            None
        } else {
            Some((start as usize, self.suit_len[suit.index() as usize]))
        }
    }

    /// # Panics
    ///
    /// `dense` 必须来自本牌集的 `dense()` 返回值或 `0..len()` 区间。
    pub fn is_terminal_or_honor(&self, dense: usize) -> bool {
        self.yaochu[dense]
    }

    /// 是否在局三元牌种（中、发、白）。
    ///
    /// # Panics
    ///
    /// `dense` 必须来自本牌集的 `dense()` 返回值或 `0..len()` 区间。
    pub fn is_dragon(&self, dense: usize) -> bool {
        self.dragon[dense]
    }

    /// 是否在局风牌种（东、南、西、北）。
    ///
    /// # Panics
    ///
    /// `dense` 必须来自本牌集的 `dense()` 返回值或 `0..len()` 区间。
    pub fn is_wind(&self, dense: usize) -> bool {
        self.wind[dense]
    }

    /// 在局三元牌种。
    pub fn dragon_kinds(&self) -> impl Iterator<Item = TileKind> + '_ {
        self.kinds
            .iter()
            .enumerate()
            .filter(|(dense, _)| self.dragon[*dense])
            .map(|(_, kind)| *kind)
    }

    /// 在局风牌种。
    pub fn wind_kinds(&self) -> impl Iterator<Item = TileKind> + '_ {
        self.kinds
            .iter()
            .enumerate()
            .filter(|(dense, _)| self.wind[*dense])
            .map(|(_, kind)| *kind)
    }

    /// 牌墙总数（含花牌）。
    pub fn total_tiles(&self) -> u32 {
        self.copies.iter().map(|count| u32::from(*count)).sum()
    }

    /// 初始剩余张数：每种牌按其张数初始化。与 `Hand::used_counts` 同为 `u16` 口径。
    pub fn initial_counts(&self) -> Vec<u16> {
        self.copies.iter().map(|count| u16::from(*count)).collect()
    }

    /// 在局幺九牌种。
    pub fn terminal_or_honor_kinds(&self) -> impl Iterator<Item = TileKind> + '_ {
        self.kinds
            .iter()
            .enumerate()
            .filter(|(dense, _)| self.yaochu[*dense])
            .map(|(_, kind)| *kind)
    }

    /// 在局花牌种。
    pub fn flower_kinds(&self) -> impl Iterator<Item = TileKind> + '_ {
        self.kinds.iter().skip(self.search_len).copied()
    }

    /// 数牌花色数量。
    pub fn suited_suit_count(&self) -> usize {
        Suit::SUITED
            .iter()
            .filter(|suit| self.suit_range(**suit).is_some())
            .count()
    }
}

/// 牌集构造器。
#[derive(Clone, Debug)]
pub struct CatalogBuilder {
    suits: Vec<Suit>,
    honors: bool,
    flowers: bool,
    copies: u8,
}

impl Default for CatalogBuilder {
    fn default() -> Self {
        CatalogBuilder {
            suits: Suit::SUITED.to_vec(),
            honors: true,
            flowers: false,
            copies: 4,
        }
    }
}

impl CatalogBuilder {
    pub fn riichi() -> CatalogBuilder {
        CatalogBuilder::default()
    }

    pub fn sichuan() -> CatalogBuilder {
        CatalogBuilder {
            honors: false,
            ..CatalogBuilder::default()
        }
    }

    pub fn mcr() -> CatalogBuilder {
        CatalogBuilder {
            flowers: true,
            ..CatalogBuilder::default()
        }
    }

    pub fn copies(mut self, copies: u8) -> CatalogBuilder {
        self.copies = copies;
        self
    }

    pub fn honors(mut self, honors: bool) -> CatalogBuilder {
        self.honors = honors;
        self
    }

    pub fn flowers(mut self, flowers: bool) -> CatalogBuilder {
        self.flowers = flowers;
        self
    }

    pub fn build(self) -> Catalog {
        let mut kinds = Vec::new();
        let mut copies = Vec::new();
        let mut suit_of = Vec::new();
        let mut yaochu = Vec::new();
        let mut dragon = Vec::new();
        let mut wind = Vec::new();
        let mut suit_start = [ABSENT; 5];
        let mut suit_len = [0u8; 5];

        for suit in Suit::SUITED {
            if !self.suits.contains(&suit) {
                continue;
            }
            suit_start[suit.index() as usize] = kinds.len() as u16;
            suit_len[suit.index() as usize] = suit.rank_count();
            for rank in 1..=suit.rank_count() {
                let kind = TileKind::from_parts(suit, rank).expect("合法花色与数字");
                kinds.push(kind);
                copies.push(self.copies);
                suit_of.push(suit);
                yaochu.push(kind.is_terminal_or_honor());
                dragon.push(false);
                wind.push(false);
            }
        }

        if self.honors {
            suit_start[Suit::Honor.index() as usize] = kinds.len() as u16;
            suit_len[Suit::Honor.index() as usize] = Suit::Honor.rank_count();
            for rank in 1..=Suit::Honor.rank_count() {
                let kind = TileKind::from_parts(Suit::Honor, rank).expect("合法字牌");
                kinds.push(kind);
                copies.push(self.copies);
                suit_of.push(Suit::Honor);
                yaochu.push(kind.is_terminal_or_honor());
                dragon.push(kind.is_dragon());
                wind.push(kind.is_wind());
            }
        }

        let search_len = kinds.len();

        if self.flowers {
            suit_start[Suit::Flower.index() as usize] = kinds.len() as u16;
            suit_len[Suit::Flower.index() as usize] = Suit::Flower.rank_count();
            for rank in 1..=Suit::Flower.rank_count() {
                let kind = TileKind::from_parts(Suit::Flower, rank).expect("合法花牌");
                kinds.push(kind);
                copies.push(1);
                suit_of.push(Suit::Flower);
                yaochu.push(false);
                dragon.push(false);
                wind.push(false);
            }
        }

        let mut dense_of = [ABSENT; KIND_COUNT];
        for (dense, kind) in kinds.iter().enumerate() {
            dense_of[kind.index() as usize] = dense as u16;
        }

        Catalog {
            kinds,
            dense_of,
            copies,
            suit_of,
            suit_start,
            suit_len,
            yaochu,
            dragon,
            wind,
            search_len,
        }
    }
}

impl Catalog {
    /// 牌种总数上限，用于断言索引布局未变。
    pub const LAYOUT_HONOR_BASE: u8 = HONOR_BASE;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn riichi_catalog_layout() {
        let catalog = Catalog::riichi();
        assert_eq!(catalog.len(), 34);
        assert_eq!(catalog.search_len(), 34);
        assert_eq!(catalog.suited_suit_count(), 3);
        assert_eq!(catalog.suit_range(Suit::Honor), Some((27, 7)));
        assert_eq!(catalog.kind(0).to_string(), "1m");
        assert_eq!(catalog.kind(26).to_string(), "9s");
        assert_eq!(catalog.kind(27).to_string(), "1z");
    }

    #[test]
    fn sichuan_catalog_drops_honors() {
        let catalog = Catalog::sichuan();
        assert_eq!(catalog.len(), 27);
        assert_eq!(catalog.search_len(), 27);
        assert_eq!(catalog.suit_range(Suit::Honor), None);
        assert_eq!(
            catalog
                .initial_counts()
                .iter()
                .map(|c| *c as u32)
                .sum::<u32>(),
            108
        );
        assert!(catalog
            .terminal_or_honor_kinds()
            .all(|kind| kind.suit().is_suited()));
        assert_eq!(catalog.terminal_or_honor_kinds().count(), 6);
    }

    #[test]
    fn mcr_catalog_has_flowers() {
        let catalog = Catalog::mcr();
        assert_eq!(catalog.len(), 42);
        assert_eq!(catalog.search_len(), 34);
        assert_eq!(catalog.flower_kinds().count(), 8);
        let total: u32 = catalog.initial_counts().iter().map(|c| *c as u32).sum();
        assert_eq!(total, 108 + 28 + 8);
        assert!(catalog
            .flower_kinds()
            .all(|kind| catalog.copies(catalog.dense(kind).unwrap()) == 1));
    }

    #[test]
    fn dragon_and_wind_sets_are_derived_from_catalog() {
        let riichi = Catalog::riichi();
        assert_eq!(riichi.dragon_kinds().count(), 3);
        assert_eq!(riichi.wind_kinds().count(), 4);
        assert!(riichi
            .dragon_kinds()
            .all(|kind| matches!(kind.rank(), 5..=7) && kind.is_honor()));

        let sichuan = Catalog::sichuan();
        assert_eq!(sichuan.dragon_kinds().count(), 0);
        assert_eq!(sichuan.wind_kinds().count(), 0);

        let mcr = Catalog::mcr();
        assert_eq!(mcr.dragon_kinds().count(), 3);
        assert!(mcr
            .flower_kinds()
            .all(|kind| !mcr.is_dragon(mcr.dense(kind).unwrap())
                && !mcr.is_wind(mcr.dense(kind).unwrap())));
    }

    #[test]
    fn per_kind_copies() {
        let catalog = Catalog::riichi();
        assert!(catalog.kinds().iter().all(|kind| {
            let dense = catalog.dense(*kind).unwrap();
            catalog.copies(dense) == 4
        }));
        assert_eq!(catalog.dense(TileKind::parse("1f").unwrap()), None);
    }
}
