//! 计分用的统一手牌视图。
//!
//! 所有番种判定只依赖这里的方法，不直接读取和牌形实现细节。

use crate::decompose::{Decomposition, MeldSlot, MeldSlotKind, Wait, WinningShape};
use crate::tile::{Suit, Tile, TileKind};

impl WinningShape {
    /// 全部分牌（含杠的第 4 张），按牌种顺序。
    pub fn all_tiles(&self) -> Vec<Tile> {
        match &self.decomposition {
            Decomposition::Standard { melds, pair } => {
                let mut tiles = vec![*pair, *pair];
                for meld in melds {
                    tiles.extend(meld.tiles());
                }
                tiles
            }
            Decomposition::SevenPairs { pairs } => {
                pairs.iter().flat_map(|pair| [*pair, *pair]).collect()
            }
            Decomposition::ThirteenOrphans { pair } => {
                let mut tiles: Vec<Tile> = self
                    .terminal_or_honor_kinds()
                    .into_iter()
                    .map(Tile::new)
                    .collect();
                tiles.push(*pair);
                tiles
            }
            Decomposition::NoPair { tiles } => tiles.clone(),
        }
    }

    fn terminal_or_honor_kinds(&self) -> Vec<TileKind> {
        let mut kinds = Vec::new();
        for suit in Suit::SUITED {
            for rank in [1u8, 9] {
                if let Some(kind) = TileKind::from_parts(suit, rank) {
                    kinds.push(kind);
                }
            }
        }
        for rank in 1..=7 {
            if let Some(kind) = TileKind::from_parts(Suit::Honor, rank) {
                kinds.push(kind);
            }
        }
        kinds
    }

    /// 每种牌的物理张数，索引为 `TileKind::index()`。
    pub fn kind_counts(&self) -> [u8; 42] {
        let mut counts = [0u8; 42];
        for tile in self.all_tiles() {
            if !tile.kind().is_flower() {
                counts[tile.kind().index() as usize] += 1;
            }
        }
        counts
    }

    pub fn has_honor(&self) -> bool {
        self.all_tiles().iter().any(|tile| tile.kind().is_honor())
    }

    pub fn has_terminal(&self) -> bool {
        self.all_tiles()
            .iter()
            .any(|tile| tile.kind().is_terminal())
    }

    pub fn is_all_simple(&self) -> bool {
        self.all_tiles()
            .iter()
            .all(|tile| !tile.kind().is_terminal_or_honor())
    }

    pub fn suits_used(&self) -> [bool; 3] {
        let mut used = [false; 3];
        for tile in self.all_tiles() {
            let suit = tile.kind().suit();
            if suit.is_suited() {
                used[suit.index() as usize] = true;
            }
        }
        used
    }

    pub fn suited_suit_count(&self) -> usize {
        self.suits_used().iter().filter(|used| **used).count()
    }

    pub fn pung_melds(&self) -> Vec<&MeldSlot> {
        self.melds().iter().filter(|meld| meld.is_pung()).collect()
    }

    pub fn kan_count(&self) -> usize {
        self.melds().iter().filter(|meld| meld.is_kong()).count()
    }

    /// 暗刻数量：门内刻子与暗杠都计入，明刻与明杠不计。
    ///
    /// 等价于 `concealed_pung_count_with(true)`。
    pub fn concealed_pung_count(&self) -> usize {
        self.concealed_pung_count_with(true)
    }

    /// 带「荣和完成刻子是否按明刻计」开关的暗刻数量。
    ///
    /// `ron_winning_pung_open` 必须与符数计算使用的 [`WinningShape::is_open_meld_with`]
    /// 开关一致，避免符数与暗刻数口径分叉。
    pub fn concealed_pung_count_with(&self, ron_winning_pung_open: bool) -> usize {
        self.melds()
            .iter()
            .enumerate()
            .filter(|(index, meld)| {
                meld.kind == MeldSlotKind::ConcealedKong
                    || (meld.is_pung()
                        && !meld.is_kong()
                        && !self.is_open_meld_with(*index, ron_winning_pung_open))
            })
            .count()
    }

    /// 所有面子都是刻子或杠。
    pub fn is_all_pungs(&self) -> bool {
        self.melds().iter().all(|meld| meld.is_pung())
    }

    /// 每种花色的普通顺子起始数字（组合龙顺子不计入，用于三色同顺、一气通贯等普通顺子判定）。
    pub fn chow_starts(&self) -> Vec<(Suit, u8)> {
        self.melds()
            .iter()
            .filter(|meld| meld.is_chow())
            .map(|meld| (meld.tile.kind().suit(), meld.tile.kind().rank()))
            .collect()
    }

    /// 每种花色的顺子面子起始数字（含组合龙顺子，用于平和等“顺子面子”判定）。
    pub fn sequence_starts(&self) -> Vec<(Suit, u8)> {
        self.melds()
            .iter()
            .filter(|meld| meld.is_sequence())
            .map(|meld| (meld.tile.kind().suit(), meld.tile.kind().rank()))
            .collect()
    }

    pub fn pung_kinds(&self) -> Vec<TileKind> {
        self.pung_melds()
            .into_iter()
            .map(|meld| meld.tile.kind())
            .collect()
    }

    /// 听牌形是否为两面。
    pub fn is_two_sided(&self) -> bool {
        self.wait == Wait::TwoSided
    }

    pub fn is_seven_pairs(&self) -> bool {
        matches!(
            self.decomposition,
            crate::decompose::Decomposition::SevenPairs { .. }
        )
    }

    pub fn is_thirteen_orphans(&self) -> bool {
        matches!(
            self.decomposition,
            crate::decompose::Decomposition::ThirteenOrphans { .. }
        )
    }

    /// 雀头牌种；无将形态返回 `None`。
    pub fn pair_kind(&self) -> Option<TileKind> {
        self.pair().map(|tile| tile.kind())
    }

    pub fn is_dragon_pair(&self) -> bool {
        self.pair_kind().is_some_and(|kind| kind.is_dragon())
    }

    pub fn is_seat_wind_pung(&self, seat: Option<TileKind>) -> bool {
        seat.map(|wind| self.pung_kinds().contains(&wind))
            .unwrap_or(false)
    }

    pub fn is_round_wind_pung(&self, round: Option<TileKind>) -> bool {
        round
            .map(|wind| self.pung_kinds().contains(&wind))
            .unwrap_or(false)
    }

    /// 该面子是否含幺九牌。
    pub fn meld_has_terminal_or_honor(meld: &MeldSlot) -> bool {
        meld.tiles()
            .iter()
            .any(|tile| tile.kind().is_terminal_or_honor())
    }

    /// 该面子是否全部为幺九牌（刻子时等价于幺九刻）。
    pub fn meld_is_terminal_or_honor(meld: &MeldSlot) -> bool {
        meld.tiles()
            .iter()
            .all(|tile| tile.kind().is_terminal_or_honor())
    }

    /// 顺子是否为 123 或 789。
    pub fn is_terminal_sequence(meld: &MeldSlot) -> bool {
        meld.is_chow() && matches!(meld.tile.kind().rank(), 1 | 7)
    }
}
