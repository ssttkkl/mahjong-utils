//! 规则描述：牌集、手牌约束与和牌形态。

use crate::catalog::Catalog;
use crate::error::Error;
use crate::hand::Hand;
use crate::tile::Suit;

/// 和牌形态。规则决定启用哪些形态。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Form {
    /// 标准形：若干面子 + 1 个雀头。
    Standard,
    /// 七对。
    SevenPairs,
    /// 十三幺。
    ThirteenOrphans,
    /// 无将：14 张互不重复的单张（全不靠 / 七星不靠）。
    NoPair,
}

/// 一种麻将规则。
#[derive(Clone, Debug)]
pub struct Variant {
    pub name: &'static str,
    pub catalog: Catalog,
    /// 满手张数，不含花牌。
    pub hand_size: usize,
    pub max_melds: usize,
    pub forms: Vec<Form>,
    /// 七对是否允许四张同种牌计为两个对子。
    ///
    /// 日麻为 `false`；川麻龙七对与国标七对 + 四归一为 `true`。
    pub seven_pairs_allows_quad: bool,
    /// 起和番数；0 表示无起和限制。
    pub min_fan: u16,
    /// 是否支持组合龙三副特殊顺子（只影响和牌分解与计分，不是可声明副露）。
    pub supports_knitted_straight: bool,
    pub allows_flowers: bool,
    pub allows_chi: bool,
    /// 是否允许声明定缺（川麻）。
    pub supports_lack_suit: bool,
    /// 开局是否必须声明定缺（川麻）。分析 API 不强制传入，供牌局层与展示使用。
    pub requires_lack_suit: bool,
}

impl Variant {
    /// 日麻：34 种牌，三种和牌形态，无起和限制。
    pub fn riichi() -> Variant {
        Variant {
            name: "riichi",
            catalog: Catalog::riichi(),
            hand_size: 14,
            max_melds: 4,
            forms: vec![Form::Standard, Form::SevenPairs, Form::ThirteenOrphans],
            seven_pairs_allows_quad: false,
            min_fan: 0,
            supports_knitted_straight: false,
            allows_flowers: false,
            allows_chi: true,
            supports_lack_suit: false,
            requires_lack_suit: false,
        }
    }

    /// 川麻：108 张，无字牌无花牌，不可吃，保留标准形与七对。
    pub fn sichuan() -> Variant {
        Variant {
            name: "sichuan",
            catalog: Catalog::sichuan(),
            hand_size: 14,
            max_melds: 4,
            forms: vec![Form::Standard, Form::SevenPairs],
            seven_pairs_allows_quad: true,
            min_fan: 0,
            supports_knitted_straight: false,
            allows_flowers: false,
            allows_chi: false,
            supports_lack_suit: true,
            requires_lack_suit: true,
        }
    }

    /// 国标：144 张含花牌，8 番起和。
    pub fn mcr() -> Variant {
        Variant {
            name: "mcr",
            catalog: Catalog::mcr(),
            hand_size: 14,
            max_melds: 4,
            forms: vec![
                Form::Standard,
                Form::SevenPairs,
                Form::ThirteenOrphans,
                Form::NoPair,
            ],
            seven_pairs_allows_quad: true,
            min_fan: 8,
            supports_knitted_straight: true,
            allows_flowers: true,
            allows_chi: true,
            supports_lack_suit: false,
            requires_lack_suit: false,
        }
    }

    pub fn by_name(name: &str) -> Result<Variant, Error> {
        match name.to_ascii_lowercase().as_str() {
            "riichi" => Ok(Variant::riichi()),
            "sichuan" => Ok(Variant::sichuan()),
            "mcr" => Ok(Variant::mcr()),
            other => Err(Error::Unsupported(format!("规则模式 {other}"))),
        }
    }

    /// 校验定缺声明是否被当前规则支持，且该花色在牌集中。
    ///
    /// 本方法只校验“给了定缺时是否合法”；“规则要求定缺但未给”由调用方判定：
    /// 和牌高层入口在 `requires_lack_suit = true` 时返回 [`crate::Error::LackSuitRequired`]，
    /// 向听分析入口允许缺省，以便处理任意手牌（如对手手牌）。
    pub fn validate_lack_suit(&self, lack: Option<Suit>) -> Result<(), Error> {
        let Some(suit) = lack else {
            return Ok(());
        };
        if !self.supports_lack_suit {
            return Err(Error::LackSuitNotSupported(suit));
        }
        if self.catalog.suit_range(suit).is_none() {
            return Err(Error::LackSuitNotInPlay(suit));
        }
        Ok(())
    }

    /// 校验手牌是否符合本规则的结构约束。
    ///
    /// 返回首个命中的错误；若命中多个，返回 [`Error::Validation`]，其中按检查顺序包含全部错误项。
    pub fn validate(&self, hand: &Hand) -> Result<(), Error> {
        let mut errors: Vec<Error> = Vec::new();
        let mut push = |error: Error| {
            if !errors.contains(&error) {
                errors.push(error);
            }
        };

        if hand.tiles().is_empty() && hand.melds().is_empty() {
            push(Error::EmptyHand);
        }

        if hand.melds().len() > self.max_melds {
            push(Error::TooManyMelds {
                count: hand.melds().len(),
                max: self.max_melds,
            });
        }

        if !self.allows_flowers && !hand.flowers().is_empty() {
            push(Error::FlowersNotAllowed);
        }

        for meld in hand.melds() {
            if let Err(error) = meld.validate(&self.catalog) {
                push(error);
            }
        }

        match hand.used_counts(&self.catalog) {
            Ok(used) => {
                for (dense, count) in used.iter().enumerate() {
                    if *count > u16::from(self.catalog.copies(dense)) {
                        push(Error::TooManyCopies {
                            tile: crate::tile::Tile::new(self.catalog.kind(dense)),
                            copies: self.catalog.copies(dense),
                        });
                    }
                }
            }
            Err(error) => push(error),
        }

        let total = hand.normalized_tile_count();
        if total > self.hand_size {
            push(Error::TooManyTiles {
                count: total,
                max: self.hand_size,
            });
        }
        if total % 3 == 0 {
            push(Error::InvalidTileCount(total));
        }

        match hand.all_tiles() {
            Ok(tiles) => {
                for tile in tiles {
                    match self.catalog.dense(tile.kind()) {
                        Some(dense) if dense < self.catalog.search_len() => {}
                        _ => push(Error::TileNotInPlay(tile)),
                    }
                }
            }
            Err(error) => push(error),
        }

        let mut flower_counts = vec![0u8; self.catalog.len()];
        for flower in hand.flowers() {
            let Some(dense) = self.catalog.dense(flower.kind()) else {
                push(Error::TileNotInPlay(*flower));
                continue;
            };
            if dense < self.catalog.search_len() {
                push(Error::TileNotInPlay(*flower));
                continue;
            }
            flower_counts[dense] += 1;
            if flower_counts[dense] > self.catalog.copies(dense) {
                push(Error::TooManyFlowers {
                    tile: *flower,
                    copies: self.catalog.copies(dense),
                });
            }
        }

        match errors.len() {
            0 => Ok(()),
            1 => Err(errors.pop().expect("恰好一个错误")),
            _ => Err(Error::Validation(errors)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::parse_tiles;

    #[test]
    fn variants_expose_expected_shape() {
        assert_eq!(Variant::riichi().catalog.len(), 34);
        assert_eq!(Variant::sichuan().catalog.len(), 27);
        assert_eq!(Variant::mcr().catalog.len(), 42);
        assert_eq!(Variant::mcr().min_fan, 8);
        assert!(!Variant::riichi().seven_pairs_allows_quad);
        assert!(Variant::sichuan().seven_pairs_allows_quad);
        assert!(Variant::mcr().seven_pairs_allows_quad);
        assert!(!Variant::sichuan().allows_chi);
        assert!(Variant::sichuan().requires_lack_suit);
        assert!(!Variant::mcr().requires_lack_suit);
    }

    #[test]
    fn rejects_tile_outside_variant() {
        let hand = Hand::new(parse_tiles("123m11z").unwrap(), vec![], vec![]);
        assert!(Variant::sichuan().validate(&hand).is_err());
        assert!(Variant::riichi().validate(&hand).is_ok());
    }

    #[test]
    fn rejects_flowers_for_riichi() {
        let tiles = parse_tiles("123m456p789s11z").unwrap();
        let hand = Hand::new(tiles, vec![], parse_tiles("1f").unwrap());
        let error = Variant::riichi().validate(&hand).unwrap_err();
        assert!(
            match &error {
                Error::FlowersNotAllowed => true,
                Error::Validation(errors) => errors.contains(&Error::FlowersNotAllowed),
                _ => false,
            },
            "应报告花牌不允许：{error:?}"
        );
        assert!(Variant::mcr().validate(&hand).is_ok());
    }

    #[test]
    fn rejects_fifth_copy() {
        let hand = Hand::new(parse_tiles("11111m").unwrap(), vec![], vec![]);
        assert!(matches!(
            Variant::riichi().validate(&hand),
            Err(Error::TooManyCopies { .. })
        ));
    }

    #[test]
    fn rejects_illegal_tile_count() {
        let hand = Hand::new(parse_tiles("123m456p789s").unwrap(), vec![], vec![]);
        assert!(matches!(
            Variant::riichi().validate(&hand),
            Err(Error::InvalidTileCount(9))
        ));
    }
}
