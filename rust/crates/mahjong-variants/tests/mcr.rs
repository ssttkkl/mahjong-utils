use mahjong_core::{analyze, winning_shapes, Hand, HandContext, ScoreContext, Tile, Variant};
use mahjong_variants::{McrContext, McrEngine};

fn tile(text: &str) -> Tile {
    Tile::parse(text).unwrap()
}

fn score(text: &str, winning_tile: &str, engine: &McrEngine) -> mahjong_core::ScoreResult {
    let variant = Variant::mcr();
    let hand = Hand::parse(text, &variant.catalog).unwrap();
    let winning_tile = tile(winning_tile);
    let shapes =
        winning_shapes(&hand, winning_tile, true, &variant, &HandContext::default()).unwrap();
    let analyses = analyze(shapes, engine, &ScoreContext::default()).unwrap();
    analyses[0].results[0].clone()
}

#[test]
fn big_three_dragons() {
    let engine = McrEngine::default();
    let result = score("555z666z777z123m11p", "1p", &engine);
    let ids: Vec<&str> = result.patterns.iter().map(|hit| hit.id).collect();
    assert!(ids.contains(&"BigThreeDragons"), "got {ids:?}");
    assert!(result.fan >= 88, "total {}", result.fan);
}

#[test]
fn pure_flush_with_pure_straight() {
    let engine = McrEngine::default();
    let result = score("123m456m789m123m55m", "5m", &engine);
    let ids: Vec<&str> = result.patterns.iter().map(|hit| hit.id).collect();
    assert!(ids.contains(&"FullFlush"), "got {ids:?}");
    assert!(ids.contains(&"PureStraight"), "got {ids:?}");
    assert!(result.fan >= 8);
}

#[test]
fn all_pungs_and_half_flush() {
    let engine = McrEngine::default();
    let result = score("111m222m333m55m555z", "5z", &engine);
    let ids: Vec<&str> = result.patterns.iter().map(|hit| hit.id).collect();
    assert!(ids.contains(&"AllPungs"), "got {ids:?}");
    assert!(ids.contains(&"HalfFlush"), "got {ids:?}");
}

#[test]
fn minimum_eight_fan_is_reported() {
    let engine = McrEngine::default();
    let result = score("123m456p789s11z234s", "4s", &engine);
    assert!(result.fan > 0);
    assert_eq!(result.minipoints, None, "国标不计符");
}

#[test]
fn no_fan_fallback() {
    let engine = McrEngine {
        minimum_fan: 8,
        context: McrContext::default(),
    };
    let result = score("123m456p789s11z234s", "4s", &engine);
    assert!(result.fan >= 1, "任何和牌都应给出番值，实际 {}", result.fan);
}
