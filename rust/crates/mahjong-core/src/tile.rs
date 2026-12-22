//! 牌张身份：与规则无关的全局稳定编码。
//!
//! 索引布局与既有 Kotlin 实现保持一致：万 `0..9`、筒 `9..18`、索 `18..27`、字 `27..34`、花 `34..42`。
//! 字牌顺序固定为东南西北中发白，花牌顺序固定为春夏秋冬梅兰竹菊。

use std::fmt;

use crate::error::Error;

/// 字牌起始索引。
pub const HONOR_BASE: u8 = 27;
/// 花牌起始索引。
pub const FLOWER_BASE: u8 = 34;
/// 全部牌种数量（含花牌）。
pub const KIND_COUNT: usize = 42;

/// 花色。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u8)]
pub enum Suit {
    Characters = 0,
    Dots = 1,
    Bamboo = 2,
    Honor = 3,
    Flower = 4,
}

impl Suit {
    pub const SUITED: [Suit; 3] = [Suit::Characters, Suit::Dots, Suit::Bamboo];

    pub fn from_index(index: u8) -> Option<Suit> {
        match index {
            0 => Some(Suit::Characters),
            1 => Some(Suit::Dots),
            2 => Some(Suit::Bamboo),
            3 => Some(Suit::Honor),
            4 => Some(Suit::Flower),
            _ => None,
        }
    }

    pub fn index(self) -> u8 {
        self as u8
    }

    /// 该花色包含的牌种数量。
    pub fn rank_count(self) -> u8 {
        match self {
            Suit::Characters | Suit::Dots | Suit::Bamboo => 9,
            Suit::Honor => 7,
            Suit::Flower => 8,
        }
    }

    pub fn is_suited(self) -> bool {
        matches!(self, Suit::Characters | Suit::Dots | Suit::Bamboo)
    }

    pub fn from_char(c: char) -> Option<Suit> {
        match c.to_ascii_lowercase() {
            'm' => Some(Suit::Characters),
            'p' => Some(Suit::Dots),
            's' => Some(Suit::Bamboo),
            'z' => Some(Suit::Honor),
            'f' => Some(Suit::Flower),
            _ => None,
        }
    }

    pub fn to_char(self) -> char {
        match self {
            Suit::Characters => 'm',
            Suit::Dots => 'p',
            Suit::Bamboo => 's',
            Suit::Honor => 'z',
            Suit::Flower => 'f',
        }
    }
}

/// 牌种（不含赤宝牌标记）。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TileKind(u8);

impl TileKind {
    pub fn from_index(index: u8) -> Option<TileKind> {
        (index < KIND_COUNT as u8).then_some(TileKind(index))
    }

    pub fn from_parts(suit: Suit, rank: u8) -> Option<TileKind> {
        if rank == 0 || rank > suit.rank_count() {
            return None;
        }
        let base = match suit {
            Suit::Characters => 0,
            Suit::Dots => 9,
            Suit::Bamboo => 18,
            Suit::Honor => HONOR_BASE,
            Suit::Flower => FLOWER_BASE,
        };
        Some(TileKind(base + rank - 1))
    }

    pub fn index(self) -> u8 {
        self.0
    }

    pub fn suit(self) -> Suit {
        let i = self.0;
        if i < 9 {
            Suit::Characters
        } else if i < 18 {
            Suit::Dots
        } else if i < 27 {
            Suit::Bamboo
        } else if i < HONOR_BASE + 7 {
            Suit::Honor
        } else {
            Suit::Flower
        }
    }

    /// 花色内序号，从 1 开始。
    pub fn rank(self) -> u8 {
        match self.suit() {
            Suit::Characters | Suit::Dots | Suit::Bamboo => self.0 % 9 + 1,
            Suit::Honor => self.0 - HONOR_BASE + 1,
            Suit::Flower => self.0 - FLOWER_BASE + 1,
        }
    }

    pub fn is_honor(self) -> bool {
        self.suit() == Suit::Honor
    }

    pub fn is_flower(self) -> bool {
        self.suit() == Suit::Flower
    }

    /// 数牌的 1 与 9。
    pub fn is_terminal(self) -> bool {
        matches!(self.rank(), 1 | 9) && self.suit().is_suited()
    }

    /// 幺九牌：数牌 1/9 与全部字牌。
    pub fn is_terminal_or_honor(self) -> bool {
        self.is_terminal() || self.is_honor()
    }

    /// 三元牌：中、发、白。
    /// 牌种固有属性，不判断该牌种是否在当前牌集在局；在局判定见 `Catalog::is_dragon`。
    pub fn is_dragon(self) -> bool {
        self.is_honor() && matches!(self.rank(), 5..=7)
    }

    /// 风牌：东南西北。
    /// 牌种固有属性，不判断该牌种是否在当前牌集在局；在局判定见 `Catalog::is_wind`。
    pub fn is_wind(self) -> bool {
        self.is_honor() && matches!(self.rank(), 1..=4)
    }

    pub fn parse(text: &str) -> Result<TileKind, Error> {
        let mut chars = text.chars();
        let (Some(rank), Some(suit), None) = (chars.next(), chars.next(), chars.next()) else {
            return Err(Error::InvalidTileText(text.to_owned()));
        };
        let Some(suit) = Suit::from_char(suit) else {
            return Err(Error::InvalidTileText(text.to_owned()));
        };
        let Some(rank) = rank.to_digit(10).map(|d| d as u8) else {
            return Err(Error::InvalidTileText(text.to_owned()));
        };
        TileKind::from_parts(suit, rank).ok_or_else(|| Error::InvalidTileText(text.to_owned()))
    }
}

impl fmt::Display for TileKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.rank(), self.suit().to_char())
    }
}

impl fmt::Debug for TileKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

/// 一张牌。`red` 仅对数牌的 5 有效，表示赤宝牌。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Tile {
    kind: TileKind,
    red: bool,
}

impl Tile {
    pub fn new(kind: TileKind) -> Tile {
        Tile { kind, red: false }
    }

    /// 构造赤宝牌；只有数牌的 5 可以带赤。
    pub fn red(kind: TileKind) -> Option<Tile> {
        (kind.suit().is_suited() && kind.rank() == 5).then_some(Tile { kind, red: true })
    }

    pub fn kind(self) -> TileKind {
        self.kind
    }

    pub fn is_red(self) -> bool {
        self.red
    }

    /// 结构上的数字：赤宝牌视为 5。
    pub fn real_rank(self) -> u8 {
        if self.red {
            5
        } else {
            self.kind.rank()
        }
    }

    /// 书写数字：赤宝牌为 `0`，其余与 [`Tile::real_rank`] 相同。
    ///
    /// 与 Kotlin `Tile.num` 一致：赤五记作 `0`，普通五记作 `5`。
    pub fn num(self) -> u8 {
        if self.red {
            0
        } else {
            self.kind.rank()
        }
    }

    /// Kotlin `Tile.code`：花色序号乘 10 加数字，赤五的数字位为 `0`。
    ///
    /// 万 `0..=9`、筒 `10..=19`、索 `20..=29`、字 `31..=37`；`30` 为空档。
    /// 花牌是本实现相对 Kotlin 的扩展，占 `41..=48`。
    ///
    /// 该编号与稠密索引 [`TileKind::index`] 是两套互不影响的编码：稠密索引把赤五与普通 `5`
    /// 视为同一牌种，本编号把赤五单独占一位，因此 `5m` 的编号是 `5`、`0m` 的编号是 `0`。
    pub fn code(self) -> i32 {
        i32::from(self.kind.suit().index()) * 10 + i32::from(self.num())
    }

    /// Kotlin `Tile.getOrNull(code)`：按编号取牌，非法编号返回 `None`。
    ///
    /// 合法编号为万 `0..=9`、筒 `10..=19`、索 `20..=29`、字 `31..=37`，以及花牌 `41..=48`；
    /// `30`（`0z`）、`38`、`39`、`40`（`0f`）与区间外编号一律返回 `None`，不 panic。
    pub fn from_code(code: i32) -> Option<Tile> {
        if code < 0 {
            return None;
        }
        let suit = Suit::from_index((code / 10) as u8)?;
        let num = (code % 10) as u8;
        if num == 0 {
            // 数字位为 0 只对万、筒、索有意义，表示该花色的赤五。
            return Tile::red(TileKind::from_parts(suit, 5)?);
        }
        Some(Tile::new(TileKind::from_parts(suit, num)?))
    }

    /// 排序键：先花色，再 `数字 × 2 + 赤标记`，使赤五排在 5 与 6 之间。
    fn sort_key(self) -> (u8, u8) {
        let suit = self.kind.suit().index();
        let rank = self.kind.rank() * 2 + u8::from(self.red);
        (suit, rank)
    }

    pub fn parse(text: &str) -> Result<Tile, Error> {
        let mut chars = text.chars();
        let (Some(rank), Some(suit), None) = (chars.next(), chars.next(), chars.next()) else {
            return Err(Error::InvalidTileText(text.to_owned()));
        };
        let Some(suit) = Suit::from_char(suit) else {
            return Err(Error::InvalidTileText(text.to_owned()));
        };
        let Some(rank) = rank.to_digit(10).map(|d| d as u8) else {
            return Err(Error::InvalidTileText(text.to_owned()));
        };
        if rank == 0 {
            let kind = TileKind::from_parts(suit, 5)
                .ok_or_else(|| Error::InvalidTileText(text.to_owned()))?;
            return Tile::red(kind).ok_or_else(|| Error::InvalidTileText(text.to_owned()));
        }
        let kind = TileKind::from_parts(suit, rank)
            .ok_or_else(|| Error::InvalidTileText(text.to_owned()))?;
        Ok(Tile::new(kind))
    }

    /// 赤宝牌归一化为普通 5 后的牌。
    pub fn plain(self) -> Tile {
        Tile::new(self.kind)
    }
}

impl PartialOrd for Tile {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Tile {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.sort_key().cmp(&other.sort_key())
    }
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.num(), self.kind.suit().to_char())
    }
}

/// 解析分组记法，例如 `123m456p789s1122z`。
pub fn parse_tiles(text: &str) -> Result<Vec<Tile>, Error> {
    let mut out = Vec::new();
    let mut pending: Vec<u8> = Vec::new();

    for c in text.chars() {
        if let Some(suit) = Suit::from_char(c) {
            if pending.is_empty() {
                return Err(Error::InvalidTileText(text.to_owned()));
            }
            for digit in pending.drain(..) {
                if digit == 0 {
                    let kind = TileKind::from_parts(suit, 5)
                        .ok_or_else(|| Error::InvalidTileText(text.to_owned()))?;
                    let tile =
                        Tile::red(kind).ok_or_else(|| Error::InvalidTileText(text.to_owned()))?;
                    out.push(tile);
                } else {
                    let kind = TileKind::from_parts(suit, digit)
                        .ok_or_else(|| Error::InvalidTileText(text.to_owned()))?;
                    out.push(Tile::new(kind));
                }
            }
        } else if let Some(digit) = c.to_digit(10) {
            pending.push(digit as u8);
        } else {
            return Err(Error::InvalidTileText(text.to_owned()));
        }
    }

    if pending.is_empty() {
        Ok(out)
    } else {
        Err(Error::InvalidTileText(text.to_owned()))
    }
}

/// 输出分组记法。
pub fn tiles_to_string(tiles: &[Tile]) -> String {
    let mut sorted = tiles.to_vec();
    sorted.sort();
    let mut out = String::new();
    let mut digits = String::new();
    let mut current_suit: Option<Suit> = None;

    for tile in sorted {
        let suit = tile.kind().suit();
        if current_suit != Some(suit) {
            if let Some(previous) = current_suit {
                out.push_str(&digits);
                out.push(previous.to_char());
                digits.clear();
            }
            current_suit = Some(suit);
        }
        let rank = tile.num();
        digits.push(char::from_digit(u32::from(rank), 10).unwrap());
    }

    if let Some(previous) = current_suit {
        out.push_str(&digits);
        out.push(previous.to_char());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_round_trip() {
        let tiles = parse_tiles("123m0p567z").unwrap();
        assert_eq!(tiles.len(), 7);
        assert_eq!(tiles[3].to_string(), "0p");
        assert!(tiles[3].is_red());
        assert_eq!(tiles[3].real_rank(), 5);
        assert_eq!(
            tiles.iter().map(|t| t.to_string()).collect::<Vec<_>>(),
            ["1m", "2m", "3m", "0p", "5z", "6z", "7z"]
        );
    }

    #[test]
    fn illegal_tiles() {
        assert!(Tile::parse("0z").is_err());
        assert!(Tile::parse("0f").is_err());
        assert!(Tile::parse("9z").is_err());
        assert!(parse_tiles("123").is_err());
        assert!(parse_tiles("123mx").is_err());
    }

    #[test]
    fn ordering_matches_kotlin() {
        let mut tiles = parse_tiles("9m0m1m6m").unwrap();
        tiles.sort();
        let text: Vec<String> = tiles.iter().map(|t| t.to_string()).collect();
        assert_eq!(text, ["1m", "0m", "6m", "9m"]);
    }

    #[test]
    fn flowers_are_distinct_kinds() {
        let flower = Tile::parse("1f").unwrap();
        assert!(flower.kind().is_flower());
        assert!(!flower.kind().is_terminal_or_honor());
        assert_eq!(flower.to_string(), "1f");
        assert_eq!(TileKind::from_parts(Suit::Flower, 8).unwrap().rank(), 8);
        assert!(TileKind::from_parts(Suit::Flower, 9).is_none());
    }

    #[test]
    fn code_matches_kotlin_encoding() {
        // 万 0..=9、筒 10..=19、索 20..=29、字 31..=37，赤五的数字位为 0。
        assert_eq!(0, Tile::parse("0m").unwrap().code());
        assert_eq!(5, Tile::parse("5m").unwrap().code());
        assert_eq!(9, Tile::parse("9m").unwrap().code());
        assert_eq!(10, Tile::parse("0p").unwrap().code());
        assert_eq!(19, Tile::parse("9p").unwrap().code());
        assert_eq!(20, Tile::parse("0s").unwrap().code());
        assert_eq!(29, Tile::parse("9s").unwrap().code());
        assert_eq!(31, Tile::parse("1z").unwrap().code());
        assert_eq!(37, Tile::parse("7z").unwrap().code());
        // 花牌是本实现的扩展区间。
        assert_eq!(41, Tile::parse("1f").unwrap().code());
        assert_eq!(48, Tile::parse("8f").unwrap().code());

        assert_eq!(Tile::parse("5m").unwrap(), Tile::from_code(5).unwrap());
        assert_eq!(Tile::parse("0m").unwrap(), Tile::from_code(0).unwrap());
        assert_eq!(Tile::parse("7z").unwrap(), Tile::from_code(37).unwrap());

        for code in [30, 38, 39, 40, 49, 50, -1] {
            assert!(Tile::from_code(code).is_none(), "编号 {code} 应非法");
        }

        // 编号与稠密索引是两套编码：`5m` 与 `0m` 稠密索引相同，编号不同。
        let plain_five = Tile::parse("5m").unwrap();
        let red_five = Tile::parse("0m").unwrap();
        assert_eq!(plain_five.kind().index(), red_five.kind().index());
        assert_ne!(plain_five.code(), red_five.code());
    }
}
