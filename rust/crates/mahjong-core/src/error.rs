//! 统一错误类型。

use std::fmt;

use crate::tile::{Suit, Tile};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// 牌张文本无法解析。
    InvalidTileText(String),
    /// 牌种不在当前牌集中。
    TileNotInPlay(Tile),
    /// 某种牌超过牌集声明的张数。
    TooManyCopies { tile: Tile, copies: u8 },
    /// 总张数超过规则上限。
    TooManyTiles { count: usize, max: usize },
    /// 总张数不满足 3n+1 或 3n+2。
    InvalidTileCount(usize),
    /// 副露组数超过规则上限。
    TooManyMelds { count: usize, max: usize },
    /// 宝牌数超过分析入口上限。
    TooManyBonusTiles { count: u32, max: u32 },
    /// 规则不允许花牌但输入包含花牌。
    FlowersNotAllowed,
    /// 花牌张数超过牌集声明。
    TooManyFlowers { tile: Tile, copies: u8 },
    /// 副露组成非法。
    InvalidMeld(String),
    /// 当前规则不支持声明定缺。
    LackSuitNotSupported(Suit),
    /// 声明的缺门花色不在当前牌集中。
    LackSuitNotInPlay(Suit),
    /// 手牌为空。
    EmptyHand,
    /// 定缺花色出现在副露中。
    LackSuitInMeld(Suit),
    /// 历史错误：旧实现要求声明定缺。分析路径不再产生，保留以兼容下游匹配。
    LackSuitRequired,
    /// 川麻枚举三门定缺后仍无解：三门都出现在手牌里。
    NoLackSuitSolution { counts: [u32; 3] },
    /// 规则校验失败，包含全部命中的错误项。
    Validation(Vec<Error>),
    /// 番数不在合法范围。
    InvalidHan(u16),
    /// 符数不在合法档位。
    InvalidFu(u8),
    /// 14 张手牌中没有和牌张。
    WinningTileNotInHand(Tile),
    /// 无役和牌；高层入口默认拒绝。
    NoYaku,
    /// 国标等有起和线的规则：最优结果未达到起和番。
    BelowMinimumFan { counted_fan: u16, minimum: u16 },
    /// 请求了尚未实现的规则或形态。
    Unsupported(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InvalidTileText(text) => write!(f, "无法解析牌张：{text}"),
            Error::TileNotInPlay(tile) => write!(f, "牌种不在当前牌集中：{tile}"),
            Error::TooManyCopies { tile, copies } => {
                write!(f, "{tile} 超过牌集声明的 {copies} 张")
            }
            Error::TooManyTiles { count, max } => write!(f, "手牌 {count} 张，超过上限 {max}"),
            Error::InvalidTileCount(count) => write!(f, "手牌 {count} 张，不满足 3n+1 或 3n+2"),
            Error::TooManyMelds { count, max } => write!(f, "副露 {count} 组，超过上限 {max}"),
            Error::TooManyBonusTiles { count, max } => {
                write!(f, "宝牌 {count} 张，超过上限 {max}")
            }
            Error::FlowersNotAllowed => write!(f, "当前规则不允许花牌"),
            Error::TooManyFlowers { tile, copies } => {
                write!(f, "花牌 {tile} 超过牌集声明的 {copies} 张")
            }
            Error::InvalidMeld(message) => write!(f, "非法副露：{message}"),
            Error::LackSuitNotSupported(suit) => {
                write!(f, "当前规则不支持定缺：{}", suit.to_char())
            }
            Error::LackSuitNotInPlay(suit) => {
                write!(f, "缺门花色不在牌集中：{}", suit.to_char())
            }
            Error::EmptyHand => write!(f, "手牌为空"),
            Error::LackSuitInMeld(suit) => {
                write!(f, "定缺花色出现在副露中：{}", suit.to_char())
            }
            Error::LackSuitRequired => {
                write!(f, "当前规则要求声明定缺花色（lack_suit），但未提供")
            }
            Error::NoLackSuitSolution { counts } => {
                let [m, p, s] = *counts;
                write!(
                    f,
                    "缺一门无解：m {m} 张、p {p} 张、s {s} 张；\
                     定缺 m 不成立（仍有 {m} 张 m）、定缺 p 不成立（仍有 {p} 张 p）、\
                     定缺 s 不成立（仍有 {s} 张 s）"
                )
            }
            Error::Validation(errors) => {
                let text = errors
                    .iter()
                    .map(|error| error.to_string())
                    .collect::<Vec<_>>();
                write!(f, "规则校验失败：{}", text.join("；"))
            }
            Error::InvalidHan(fan) => write!(f, "番数不合法：{fan}"),
            Error::InvalidFu(minipoints) => write!(f, "符数不合法：{minipoints}"),
            Error::WinningTileNotInHand(tile) => write!(f, "和牌张不在手牌中：{tile}"),
            Error::NoYaku => write!(f, "无役不能和牌"),
            Error::BelowMinimumFan {
                counted_fan,
                minimum,
            } => {
                write!(
                    f,
                    "未达到起和番：计入起和 {counted_fan} 番，起和线 {minimum} 番"
                )
            }
            Error::Unsupported(what) => write!(f, "尚未实现：{what}"),
        }
    }
}

impl std::error::Error for Error {}
