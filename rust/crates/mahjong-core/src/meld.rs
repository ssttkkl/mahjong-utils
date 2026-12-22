//! 面子与副露。
//!
//! 副露文本记法与 Kotlin `Furo` 一致：吃为最小牌的 `123m`、碰为 `111z`、明杠为 `1111z`、
//! 暗杠为 `0dd0t`（例如 `0550m`）。文本与 [`Meld`] 的互转见 [`Meld::parse`] 与 [`Meld`] 的
//! `Display` 实现。

use std::fmt;

use crate::catalog::Catalog;
use crate::error::Error;
use crate::tile::{parse_tiles, Tile, TileKind};

/// 副露种类。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MeldKind {
    Chow,
    Pung,
    Kong,
    ConcealedKong,
}

/// 一组副露。`tile` 为顺子的最小牌、刻子或杠的牌。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Meld {
    kind: MeldKind,
    tile: Tile,
}

impl Meld {
    pub fn new(kind: MeldKind, tile: Tile) -> Meld {
        Meld { kind, tile }
    }

    pub fn chow(tile: Tile) -> Meld {
        Meld {
            kind: MeldKind::Chow,
            tile,
        }
    }

    pub fn pung(tile: Tile) -> Meld {
        Meld {
            kind: MeldKind::Pung,
            tile,
        }
    }

    pub fn kong(tile: Tile) -> Meld {
        Meld {
            kind: MeldKind::Kong,
            tile,
        }
    }

    pub fn concealed_kong(tile: Tile) -> Meld {
        Meld {
            kind: MeldKind::ConcealedKong,
            tile,
        }
    }

    pub fn kind(self) -> MeldKind {
        self.kind
    }

    pub fn tile(self) -> Tile {
        self.tile
    }

    /// 该副露占用的手牌张数。
    pub fn tile_count(self) -> usize {
        match self.kind {
            MeldKind::Kong | MeldKind::ConcealedKong => 4,
            MeldKind::Chow | MeldKind::Pung => 3,
        }
    }

    /// 暗杠不破坏门清，其余副露会。
    pub fn is_concealed(self) -> bool {
        self.kind == MeldKind::ConcealedKong
    }

    /// 展开该副露占用的牌。顺子非法时返回错误，不返回残缺面子。
    pub fn tiles(self) -> Result<Vec<Tile>, Error> {
        match self.kind {
            MeldKind::Chow => {
                let kind = self.tile.kind();
                if !kind.suit().is_suited() || kind.rank() > 7 {
                    return Err(Error::InvalidMeld(format!("无效顺子：{}", self.tile)));
                }
                let mut tiles = Vec::with_capacity(3);
                tiles.push(self.tile);
                for step in 1..=2u8 {
                    let next = TileKind::from_parts(kind.suit(), kind.rank() + step)
                        .ok_or_else(|| Error::InvalidMeld(format!("无效顺子：{}", self.tile)))?;
                    tiles.push(Tile::new(next));
                }
                Ok(tiles)
            }
            MeldKind::Pung => Ok(vec![self.tile; 3]),
            MeldKind::Kong | MeldKind::ConcealedKong => Ok(vec![self.tile; 4]),
        }
    }

    /// 解析副露文本：`123m`（吃）、`111z`（碰）、`1111z`（明杠）、`0110z`（暗杠）。
    ///
    /// 记法与 Kotlin `Furo.toString()` 一致。组合非法时返回 [`Error::InvalidMeld`]；
    /// 文本本身不是合法牌张时返回既有的 [`Error::InvalidTileText`]。两种情形都不 panic。
    pub fn parse(text: &str) -> Result<Meld, Error> {
        Meld::parse_with_concealed_kong(text, false)
    }

    /// 解析副露文本，并显式指定四张同种的 `nnnnt` 记号是否按暗杠处理。
    ///
    /// `0dd0t` 形式恒为暗杠，与 `concealed_kong` 取值无关；该判定与 Kotlin `Furo.parse(text, ankan)` 一致。
    pub fn parse_with_concealed_kong(text: &str, concealed_kong: bool) -> Result<Meld, Error> {
        let chars: Vec<char> = text.chars().collect();
        // 暗杠记号 `0dd0t`：长度 5、首尾数字位为 0、中间两位相同。
        if chars.len() == 5 && chars[0] == '0' && chars[3] == '0' && chars[1] == chars[2] {
            let mut expanded = String::with_capacity(5);
            for _ in 0..4 {
                expanded.push(chars[1]);
            }
            expanded.push(chars[4]);
            return Meld::from_tiles(&parse_tiles(&expanded)?, true);
        }
        Meld::from_tiles(&parse_tiles(text)?, concealed_kong)
    }

    /// 由牌构造副露：三张同种为碰，三张同花色连续为吃，四张同种为杠。
    ///
    /// `concealed_kong` 只影响四张同种的结果（暗杠或明杠）。顺子以排序后的最小牌表示，
    /// 与 Kotlin `Furo.parse(tiles, ankan)` 一致；无法构成副露时返回 [`Error::InvalidMeld`]。
    /// 花牌不参与面子构造，含花牌的输入一律非法。
    pub fn from_tiles(tiles: &[Tile], concealed_kong: bool) -> Result<Meld, Error> {
        let invalid =
            || Error::InvalidMeld(format!("无效副露：{}", crate::tile::tiles_to_string(tiles)));

        if tiles.iter().any(|tile| tile.kind().is_flower()) {
            return Err(invalid());
        }

        match tiles.len() {
            3 => {
                if tiles[0] == tiles[1] && tiles[1] == tiles[2] {
                    return Ok(Meld::pung(tiles[0]));
                }
                // 顺子不得含字牌。
                if tiles.iter().any(|tile| !tile.kind().suit().is_suited()) {
                    return Err(invalid());
                }
                let mut sorted = tiles.to_vec();
                sorted.sort();
                let first = sequence_code(sorted[0]);
                let second = sequence_code(sorted[1]);
                let third = sequence_code(sorted[2]);
                if second == first + 1 && third == second + 1 {
                    Ok(Meld::chow(sorted[0]))
                } else {
                    Err(invalid())
                }
            }
            4 => {
                if tiles[0] == tiles[1] && tiles[1] == tiles[2] && tiles[2] == tiles[3] {
                    return Ok(if concealed_kong {
                        Meld::concealed_kong(tiles[0])
                    } else {
                        Meld::kong(tiles[0])
                    });
                }
                Err(invalid())
            }
            _ => Err(invalid()),
        }
    }

    /// 校验副露组成：顺子必须是同花色连续三张，刻子与杠必须是同一种牌。
    pub fn validate(self, catalog: &Catalog) -> Result<(), Error> {
        if !catalog.contains(self.tile) {
            return Err(Error::TileNotInPlay(self.tile));
        }
        let kind = self.tile.kind();

        match self.kind {
            MeldKind::Chow => {
                if !kind.suit().is_suited() || kind.rank() > 7 {
                    return Err(Error::InvalidMeld(format!("无效顺子：{}", self.tile)));
                }
                for step in 1..=2u8 {
                    let next = TileKind::from_parts(kind.suit(), kind.rank() + step)
                        .ok_or_else(|| Error::InvalidMeld(format!("无效顺子：{}", self.tile)))?;
                    if !catalog.contains(Tile::new(next)) {
                        return Err(Error::InvalidMeld(format!(
                            "顺子包含不在局的牌：{}",
                            Tile::new(next)
                        )));
                    }
                }
            }
            MeldKind::Pung | MeldKind::Kong | MeldKind::ConcealedKong => {
                let need = if self.kind == MeldKind::Pung { 3 } else { 4 };
                let dense = catalog.dense(kind).ok_or(Error::TileNotInPlay(self.tile))?;
                if catalog.copies(dense) < need {
                    return Err(Error::InvalidMeld(format!(
                        "{} 在牌集中不足 {need} 张",
                        self.tile
                    )));
                }
            }
        }

        Ok(())
    }
}

/// 顺子连续性判定用的绝对编号：花色序号乘 10 加结构数字，赤五按 5 计。
///
/// 与 Kotlin `Tile.distance` 的口径一致：先按花色偏移编码再作差，跨花色的数字连续
/// （例如 `8m`、`9m`、`1p`）因此不会被误判为顺子。
fn sequence_code(tile: Tile) -> i32 {
    i32::from(tile.kind().suit().index()) * 10 + i32::from(tile.real_rank())
}

impl fmt::Display for Meld {
    /// Kotlin `Furo.toString()`：吃为最小牌的 `123m`、碰为 `111z`、明杠为 `1111z`、
    /// 暗杠为 `0dd0t`（例如 `0550m`）。
    ///
    /// 赤五的数字位写作 `0`，与 [`crate::tile::Tile`] 的文本一致；因此赤五的明杠与
    /// 赤五的暗杠都写作 `0000t`，与 Kotlin 相同的歧义，仅在牌集不可能出现时发生。
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let suit = self.tile.kind().suit().to_char();
        let num = self.tile.num();
        let real = self.tile.real_rank();
        match self.kind {
            MeldKind::Chow => write!(f, "{num}{}{}{suit}", real + 1, real + 2),
            MeldKind::Pung => write!(f, "{num}{num}{num}{suit}"),
            MeldKind::Kong => write!(f, "{num}{num}{num}{num}{suit}"),
            MeldKind::ConcealedKong => write!(f, "0{num}{num}0{suit}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chi_expands_to_sequence() {
        let tiles = crate::tile::parse_tiles("345m").unwrap();
        let meld = Meld::chow(tiles[0]);
        assert_eq!(meld.tiles().unwrap(), tiles);
        assert_eq!(meld.tile_count(), 3);
        assert!(!meld.is_concealed());
    }

    #[test]
    fn concealed_kong_is_concealed_and_four_tiles() {
        let tile = crate::tile::parse_tiles("5p").unwrap()[0];
        let meld = Meld::concealed_kong(tile);
        assert_eq!(meld.tiles().unwrap(), vec![tile; 4]);
        assert_eq!(meld.tile_count(), 4);
        assert!(meld.is_concealed());
    }

    #[test]
    fn invalid_chi_is_rejected_not_truncated() {
        for text in ["1f", "8m", "9m", "7z"] {
            let meld = Meld::chow(crate::tile::parse_tiles(text).unwrap()[0]);
            assert!(meld.tiles().is_err(), "{text} 不应展开为顺子");
            assert!(
                meld.validate(&Catalog::mcr()).is_err(),
                "{text} 不应通过校验"
            );
        }
    }

    #[test]
    fn text_round_trip_of_each_kind() {
        for (text, kind, tile) in [
            ("123m", MeldKind::Chow, "1m"),
            ("111z", MeldKind::Pung, "1z"),
            ("1111z", MeldKind::Kong, "1z"),
            ("0110z", MeldKind::ConcealedKong, "1z"),
            ("0550m", MeldKind::ConcealedKong, "5m"),
        ] {
            let meld = Meld::parse(text).unwrap();
            assert_eq!(kind, meld.kind(), "{text}");
            assert_eq!(parse_tiles(tile).unwrap()[0], meld.tile(), "{text}");
            assert_eq!(text, meld.to_string(), "{text}");
        }
    }

    #[test]
    fn concealed_kong_flag_turns_kong_text_into_concealed_kong() {
        let meld = Meld::parse_with_concealed_kong("1111m", true).unwrap();
        assert_eq!(MeldKind::ConcealedKong, meld.kind());
        assert_eq!("0110m", meld.to_string());
        assert!(meld.is_concealed());

        // `0dd0t` 恒为暗杠，与显式标记无关。
        let meld = Meld::parse_with_concealed_kong("0110m", false).unwrap();
        assert_eq!(MeldKind::ConcealedKong, meld.kind());
    }

    #[test]
    fn cross_suit_sequence_is_rejected() {
        // `8m`、`9m`、`1p` 数字连续但跨花色。
        assert!(Meld::parse("89m1p").is_err());
        assert!(Meld::parse("123z").is_err());
        assert!(Meld::parse("1112m").is_err());
        assert!(Meld::parse("11m").is_err());
        assert!(Meld::parse("12345m").is_err());
    }
}
