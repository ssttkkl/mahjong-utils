//! 低层引擎输入边界：不适用 ≠ 缺失。
//!
//! 缺失的输入按「忽略」处理并说明；规则本身不适用的输入仍必须拒绝，
//! 不能静默丢弃。见 `openspec/specs/{mcr-scoring,sichuan-scoring}`。

use mahjong_core::{
    parse_tiles, winning_shapes, Error, Hand, HandContext, ScoreContext, ScoringEngine, Tile,
    TileKind, Variant,
};
use mahjong_variants::{winning_hand_with_variant, McrEngine, SichuanEngine, WinningHandArgs};

fn shape(text: &str, winning_tile: &str, variant: &Variant) -> mahjong_core::WinningShape {
    let hand = Hand::parse(text, &variant.catalog).expect("手牌应可解析");
    let winning = Tile::parse(winning_tile).expect("和牌张应可解析");
    winning_shapes(&hand, winning, true, variant, &HandContext::default())
        .expect("应构成和牌形")
        .remove(0)
}

fn sichuan_shape() -> mahjong_core::WinningShape {
    shape("123m456m789m123p11p", "1p", &Variant::sichuan())
}

fn mcr_shape() -> mahjong_core::WinningShape {
    shape("123m456p789s111z22z", "2z", &Variant::mcr())
}

fn unsupported_message<T: std::fmt::Debug>(result: Result<T, Error>) -> String {
    match result {
        Err(Error::Unsupported(message)) => message,
        other => panic!("应返回 Unsupported，实际 {other:?}"),
    }
}

#[test]
fn sichuan_rejects_bonus_tiles() {
    let ctx = ScoreContext {
        bonus_tiles: 1,
        ..ScoreContext::default()
    };
    let message = unsupported_message(SichuanEngine::default().score(&sichuan_shape(), &ctx));
    assert!(message.contains("宝牌"), "{message}");
}

#[test]
fn sichuan_rejects_seat_wind() {
    let ctx = ScoreContext {
        seat_wind: Some(TileKind::parse("1z").unwrap()),
        ..ScoreContext::default()
    };
    let message = unsupported_message(SichuanEngine::default().score(&sichuan_shape(), &ctx));
    assert!(message.contains("风"), "{message}");
}

#[test]
fn sichuan_rejects_round_wind() {
    let ctx = ScoreContext {
        round_wind: Some(TileKind::parse("2z").unwrap()),
        ..ScoreContext::default()
    };
    let message = unsupported_message(SichuanEngine::default().score(&sichuan_shape(), &ctx));
    assert!(message.contains("风"), "{message}");
}

#[test]
fn sichuan_default_context_still_scores() {
    let results = SichuanEngine::default()
        .score(&sichuan_shape(), &ScoreContext::default())
        .expect("默认上下文应可计分");
    assert_eq!(results.len(), 1);
}

#[test]
fn mcr_rejects_bonus_tiles() {
    let ctx = ScoreContext {
        bonus_tiles: 1,
        ..ScoreContext::default()
    };
    let message = unsupported_message(McrEngine::default().score(&mcr_shape(), &ctx));
    assert!(message.contains("宝牌"), "{message}");
}

#[test]
fn mcr_default_context_still_scores() {
    let results = McrEngine::default()
        .score(&mcr_shape(), &ScoreContext::default())
        .expect("默认上下文应可计分");
    assert_eq!(results.len(), 1);
}

#[test]
fn sichuan_high_level_rejects_winds() {
    let tiles = parse_tiles("123m456m789m11p234p").unwrap();
    let args = WinningHandArgs::new(&tiles, &[], Tile::parse("4p").unwrap(), false)
        .with_lack_suit(Some(mahjong_core::Suit::Bamboo))
        .with_winds(Some(TileKind::parse("1z").unwrap()), None);

    let message = unsupported_message(winning_hand_with_variant(&Variant::sichuan(), &args));
    assert!(message.contains("川麻"), "{message}");
    assert!(message.contains("风"), "{message}");
}
