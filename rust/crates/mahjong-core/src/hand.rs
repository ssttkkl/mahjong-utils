//! 手牌：门清牌、副露与花牌三条独立通道。

use crate::catalog::Catalog;
use crate::error::Error;
use crate::meld::Meld;
use crate::tile::{parse_tiles, Suit, Tile};

/// 一手牌。花牌独立存放，不进入 `tiles`。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hand {
    tiles: Vec<Tile>,
    melds: Vec<Meld>,
    flowers: Vec<Tile>,
}

impl Hand {
    /// 构造手牌。传入 `tiles` 中的花牌会自动归入 `flowers` 通道，
    /// 因此 `tiles` 恒不含花牌。
    pub fn new(tiles: Vec<Tile>, melds: Vec<Meld>, flowers: Vec<Tile>) -> Hand {
        let mut concealed = Vec::with_capacity(tiles.len());
        let mut flower_tiles = flowers;
        for tile in tiles {
            if tile.kind().suit() == Suit::Flower {
                flower_tiles.push(tile);
            } else {
                concealed.push(tile);
            }
        }
        Hand {
            tiles: concealed,
            melds,
            flowers: flower_tiles,
        }
    }

    /// 解析门清牌文本，例如 `123m456p789s11z`。文本中的花牌进入 `flowers` 通道。
    pub fn parse(text: &str, catalog: &Catalog) -> Result<Hand, Error> {
        let tiles = parse_tiles(text)?;
        for tile in &tiles {
            if !catalog.contains(*tile) {
                return Err(Error::TileNotInPlay(*tile));
            }
        }
        Ok(Hand::new(tiles, Vec::new(), Vec::new()))
    }

    pub fn tiles(&self) -> &[Tile] {
        &self.tiles
    }

    pub fn melds(&self) -> &[Meld] {
        &self.melds
    }

    pub fn flowers(&self) -> &[Tile] {
        &self.flowers
    }

    pub fn with_melds(mut self, melds: Vec<Meld>) -> Hand {
        self.melds = melds;
        self
    }

    /// 替换整个花牌集合；`parse` 已归入的花牌会被覆盖。
    /// 需要保留已解析花牌时使用 [`Hand::extend_flowers`]。
    pub fn with_flowers(mut self, flowers: Vec<Tile>) -> Hand {
        self.flowers = flowers;
        self
    }

    /// 追加花牌，保留已有花牌。
    pub fn extend_flowers(mut self, flowers: Vec<Tile>) -> Hand {
        self.flowers.extend(flowers);
        self
    }

    /// 门清牌 + 副露占用的物理张数（杠计 4 张，不含花牌）。
    pub fn tile_count(&self) -> usize {
        self.tiles.len()
            + self
                .melds
                .iter()
                .map(|meld| meld.tile_count())
                .sum::<usize>()
    }

    /// 规范化张数：门清张数 + 副露组数 × 3（杠按 3 计）。
    /// 和牌张数与模 3 校验使用该口径。
    pub fn normalized_tile_count(&self) -> usize {
        self.tiles.len() + self.melds.len() * 3
    }

    /// 按三门花色中张数最少的一门推断定缺；并列按 `m` < `p` < `s` 取第一个。
    ///
    /// 统计手牌与副露的全部牌；花牌与字牌不参与计数。空手牌返回 `None`。
    /// 只做枚举，不返回并列候选。
    pub fn infer_lack_suit(&self) -> Result<Option<Suit>, Error> {
        let mut counts = [0u32; 3];
        for tile in self.all_tiles()? {
            let suit = tile.kind().suit();
            if suit.is_suited() {
                counts[suit.index() as usize] += 1;
            }
        }
        if counts.iter().all(|count| *count == 0) {
            return Ok(None);
        }
        let mut best = 0usize;
        for (index, count) in counts.iter().enumerate().skip(1) {
            if *count < counts[best] {
                best = index;
            }
        }
        Ok(Some(Suit::SUITED[best]))
    }

    /// 门清牌与副露的全部牌。副露组成非法时返回错误，不展开残缺面子。
    pub fn all_tiles(&self) -> Result<Vec<Tile>, Error> {
        let mut tiles = self.tiles.clone();
        for meld in &self.melds {
            tiles.extend(meld.tiles()?);
        }
        Ok(tiles)
    }

    /// 每种在局牌种的已用张数（门清 + 副露）。
    pub fn used_counts(&self, catalog: &Catalog) -> Result<Vec<u16>, Error> {
        let mut counts = vec![0u16; catalog.len()];
        for tile in self.all_tiles()? {
            if let Some(dense) = catalog.dense(tile.kind()) {
                counts[dense] = counts[dense].saturating_add(1);
            }
        }
        Ok(counts)
    }

    /// 门清牌的每种在局牌种张数，长度等于搜索空间（不含花牌）。
    pub fn concealed_counts(&self, catalog: &Catalog) -> Vec<u16> {
        let mut counts = vec![0u16; catalog.search_len()];
        for tile in &self.tiles {
            if let Some(dense) = catalog.dense(tile.kind()) {
                if dense < catalog.search_len() {
                    counts[dense] = counts[dense].saturating_add(1);
                }
            }
        }
        counts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_keeps_flower_channel_separate() {
        let catalog = Catalog::mcr();
        let hand = Hand::parse("123m456p789s11z", &catalog)
            .unwrap()
            .with_flowers(parse_tiles("1f2f").unwrap());
        assert_eq!(hand.tiles().len(), 11);
        assert_eq!(hand.flowers().len(), 2);
        assert_eq!(hand.tile_count(), 11);
        assert_eq!(hand.all_tiles().unwrap().len(), 11);
    }

    #[test]
    fn flower_tiles_are_routed_to_flower_channel() {
        let catalog = Catalog::mcr();
        let hand = Hand::parse("123m456p789s11z1f", &catalog).unwrap();
        assert_eq!(hand.tiles().len(), 11);
        assert!(hand
            .tiles()
            .iter()
            .all(|tile| tile.kind().suit() != Suit::Flower));
        assert_eq!(hand.flowers().len(), 1);
        assert_eq!(hand.tile_count(), 11);
        assert_eq!(hand.normalized_tile_count(), 11);
    }

    #[test]
    fn counts_do_not_overflow() {
        use crate::variant::Variant;
        let catalog = Catalog::riichi();
        let hand = Hand::new(
            vec![crate::tile::parse_tiles("1m").unwrap()[0]; 300],
            vec![],
            vec![],
        );
        let used = hand.used_counts(&catalog).unwrap();
        assert_eq!(used[0], 300);
        assert!(Variant::riichi().validate(&hand).is_err());
    }

    #[test]
    fn extend_flowers_keeps_parsed_flowers() {
        let catalog = Catalog::mcr();
        let hand = Hand::parse("123m456p789s11z1f", &catalog)
            .unwrap()
            .extend_flowers(parse_tiles("2f").unwrap());
        assert_eq!(hand.flowers().len(), 2);
        assert!(hand.flowers().iter().any(|tile| tile.to_string() == "1f"));
        assert!(hand.flowers().iter().any(|tile| tile.to_string() == "2f"));
    }

    #[test]
    fn rejects_tile_outside_catalog() {
        let catalog = Catalog::sichuan();
        let error = Hand::parse("123m11z", &catalog).unwrap_err();
        assert_eq!(error, Error::TileNotInPlay(parse_tiles("1z").unwrap()[0]));
    }
}
