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

#[test]
fn fan_table_has_81_unique_entries_in_expected_groups() {
    use mahjong_variants::FAN_TABLE;
    assert_eq!(FAN_TABLE.len(), 81, "番表必须恰含 81 项");
    let mut ids: Vec<&str> = FAN_TABLE.iter().map(|item| item.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 81, "番种 id 必须唯一");
    let groups = [88u16, 64, 48, 32, 24, 16, 12, 8, 6, 4, 2, 1];
    let expected = [7usize, 6, 2, 3, 9, 6, 5, 9, 7, 4, 10, 13];
    for (value, count) in groups.into_iter().zip(expected) {
        assert_eq!(
            FAN_TABLE.iter().filter(|item| item.value == value).count(),
            count,
            "{value} 番应有 {count} 项"
        );
    }
}

#[test]
fn pattern_hit_count_is_one_for_riichi_and_sichuan() {
    // PatternHit::new 默认 count = 1（日麻/川麻构造路径）。
    let hit = mahjong_core::PatternHit::new("Riichi", "立直", 1);
    assert_eq!(hit.count, 1);
    assert_eq!(hit.with_count(3).count, 3);
}
