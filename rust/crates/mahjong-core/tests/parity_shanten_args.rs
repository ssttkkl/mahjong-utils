//! 参数校验对拍测试：期望值全部取自 Kotlin `hand_efficiency/TestArgsValidation.kt`（冻结实现）。
//!
//! Kotlin 的 `validate()` 返回全部命中的错误项枚举，Rust 侧同样收集全部错误：
//! 单个错误直接返回该错误，多个错误包裹为 [`mahjong_core::Error::Validation`]。
//!
//! | Kotlin 错误项 | Rust 错误 |
//! | --- | --- |
//! | `tilesIsEmpty` | `EmptyHand`（通常与 `InvalidTileCount(0)` 同时命中） |
//! | `tooManyFuro` | `TooManyMelds { .. }` |
//! | `tooManyTiles` | `TooManyTiles { .. }` |
//! | `anyTileMoreThan4` | `TooManyCopies { .. }` |
//! | `tilesNumIllegal` | `InvalidTileCount(_)` |

use mahjong_core::{
    hand_efficiency, meld_efficiency, regular_distance, seven_pairs_distance,
    thirteen_orphans_distance, Error, Hand, HandContext, Meld, MeldEfficiencyOptions, Tile,
    Variant,
};

fn tile(text: &str) -> Tile {
    Tile::parse(text).unwrap_or_else(|error| panic!("牌张 {text} 应可解析：{error}"))
}

fn hand(text: &str, melds: Vec<Meld>) -> Hand {
    let variant = Variant::riichi();
    Hand::parse(text, &variant.catalog)
        .unwrap_or_else(|error| panic!("手牌 {text} 应可解析：{error}"))
        .with_melds(melds)
}

/// Kotlin `Furo("123m")` 等文本副露：参数是顺子的第一张牌（`Meld::chows` 的约定）。
fn chows(first: &str) -> Meld {
    Meld::chow(tile(first))
}

fn pungs(text: &str) -> Meld {
    Meld::pung(tile(text))
}

fn shanten_error(text: &str, melds: Vec<Meld>) -> Error {
    let variant = Variant::riichi();
    hand_efficiency(&hand(text, melds), &variant, &HandContext::default()).expect_err("校验应失败")
}

fn furo_chance_error(text: &str, chance: &str) -> Error {
    let variant = Variant::riichi();
    meld_efficiency(
        &hand(text, Vec::new()),
        tile(chance),
        &variant,
        &HandContext::default(),
        &MeldEfficiencyOptions::default(),
    )
    .expect_err("校验应失败")
}

// ---------------------------------------------------------------------------
// Kotlin `TestArgsValidation.testCommonShantenArgsValidation`
// ---------------------------------------------------------------------------

#[test]
fn test_common_shanten_args_validation() {
    let variant = Variant::riichi();
    let ctx = HandContext::default();

    // 合法参数
    let valid = hand("1123456789m", vec![chows("1m")]);
    assert!(
        hand_efficiency(&valid, &variant, &ctx).is_ok(),
        "10 张门清加 1 组副露应合法"
    );
    assert!(regular_distance(&valid, &variant, &ctx).is_ok());
    assert!(seven_pairs_distance(&valid, &variant, &ctx).is_ok());
    assert!(thirteen_orphans_distance(&valid, &variant, &ctx).is_ok());

    // tilesIsEmpty
    assert_eq!(
        shanten_error("", Vec::new()),
        Error::Validation(vec![Error::EmptyHand, Error::InvalidTileCount(0)]),
        "空手牌应同时命中 tilesIsEmpty 与 tilesNumIllegal"
    );

    // tooManyFuro
    let many_furo = vec![
        pungs("1m"),
        pungs("2m"),
        pungs("3m"),
        pungs("4m"),
        pungs("5m"),
    ];
    assert_eq!(
        shanten_error("11z", many_furo),
        Error::Validation(vec![
            Error::TooManyMelds { count: 5, max: 4 },
            Error::TooManyTiles { count: 17, max: 14 },
        ]),
        "5 组副露应对应 tooManyFuro，同时超过张数上限"
    );

    // tooManyTiles
    let four_furo = vec![pungs("1m"), pungs("2m"), pungs("3m"), pungs("4m")];
    assert_eq!(
        shanten_error("112233z", four_furo),
        Error::Validation(vec![
            Error::TooManyTiles { count: 18, max: 14 },
            Error::InvalidTileCount(18),
        ]),
        "6 张门清加 4 组副露共 18 张应对应 tooManyTiles"
    );

    // anyTileMoreThan4：1m 在 111m 与两组 123m 中共 5 张
    let fifth_copy = vec![pungs("1m"), chows("1m"), chows("1m"), chows("2m")];
    assert_eq!(
        shanten_error("11z", fifth_copy),
        Error::TooManyCopies {
            tile: tile("1m"),
            copies: 4,
        },
        "1m 超过 4 张应对应 anyTileMoreThan4"
    );

    // 多错同时命中：1m 五张 + 6 张不满足 3n+1
    assert_eq!(
        shanten_error("11111m1z", Vec::new()),
        Error::Validation(vec![
            Error::TooManyCopies {
                tile: tile("1m"),
                copies: 4,
            },
            Error::InvalidTileCount(6),
        ]),
        "应一次返回全部命中的错误项"
    );

    // tilesNumIllegal：6 张门清加 2 组副露共 12 张
    let illegal = vec![pungs("1m"), chows("1m")];
    assert_eq!(
        shanten_error("112233z", illegal),
        Error::InvalidTileCount(12),
        "12 张应对应 tilesNumIllegal"
    );
}

// ---------------------------------------------------------------------------
// Kotlin `TestArgsValidation.testMeldEfficiencyArgsValidation`
// ---------------------------------------------------------------------------

#[test]
fn test_meld_efficiency_args_validation() {
    let variant = Variant::riichi();
    let ctx = HandContext::default();
    let options = MeldEfficiencyOptions::default();

    // 合法参数
    let valid = hand("1123456789m", Vec::new());
    assert!(
        meld_efficiency(&valid, tile("3m"), &variant, &ctx, &options).is_ok(),
        "10 张门清加机会牌应合法"
    );

    // tilesIsEmpty
    assert_eq!(
        furo_chance_error("", "3m"),
        Error::Validation(vec![Error::EmptyHand, Error::InvalidTileCount(0)]),
        "空手牌应同时命中 tilesIsEmpty 与 tilesNumIllegal"
    );

    // tooManyTiles
    assert_eq!(
        furo_chance_error("1112345678999m111z", "3m"),
        Error::TooManyTiles { count: 16, max: 14 },
        "16 张应对应 tooManyTiles"
    );

    // anyTileMoreThan4：3m 已有 4 张，再加机会牌 3m
    assert_eq!(
        furo_chance_error("3333456m", "3m"),
        Error::TooManyCopies {
            tile: tile("3m"),
            copies: 4,
        },
        "3m 加上机会牌超过 4 张应对应 anyTileMoreThan4"
    );

    // tilesNumIllegal：6 张门清不满足 3n+1
    assert_eq!(
        furo_chance_error("334455m", "3m"),
        Error::InvalidTileCount(6),
        "6 张应对应 tilesNumIllegal"
    );
}
