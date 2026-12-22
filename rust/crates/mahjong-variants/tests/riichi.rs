use mahjong_core::{
    analyze, parse_tiles, winning_shapes, Hand, HandContext, Meld, ScoreContext, Tile, Variant,
};
use mahjong_variants::{
    points_by_fan_minipoints_with, ExtraPatterns, PointOptions, RiichiEngine, WinningHandOptions,
};

fn tile(text: &str) -> Tile {
    Tile::parse(text).unwrap()
}

fn wind(text: &str) -> mahjong_core::TileKind {
    mahjong_core::TileKind::parse(text).unwrap()
}

#[test]
fn readme_example_matches_existing_implementation() {
    let variant = Variant::riichi();
    let hand = Hand::parse("12233466m111z", &variant.catalog)
        .unwrap()
        .with_melds(vec![Meld::chow(parse_tiles("789p").unwrap()[0])]);
    let winning_tile = tile("1z");

    let shapes =
        winning_shapes(&hand, winning_tile, true, &variant, &HandContext::default()).unwrap();
    let ctx = ScoreContext {
        bonus_tiles: 4,
        seat_wind: Some(wind("1z")),
        round_wind: Some(wind("1z")),
        flower_count: 0,
    };
    let analyses = analyze(shapes, &RiichiEngine::default(), &ctx).unwrap();
    let result = &analyses[0].results[0];

    let ids: Vec<&str> = result.patterns.iter().map(|hit| hit.id).collect();
    assert!(ids.contains(&"SelfWind"), "got {ids:?}");
    assert!(ids.contains(&"RoundWind"), "got {ids:?}");
    assert_eq!(result.fan, 6);
    assert_eq!(result.minipoints, Some(30));

    // 用例是自摸：6 番为跳满，庄家每家 6000，闲家自摸庄家 6000、闲家 3000。
    // `Points` 同时给出五个档位，荣和档位（18000 / 12000）不在此处断言。
    let points = result.points.unwrap();
    assert_eq!(points.dealer_self_draw_each, 6000);
    assert_eq!(points.child_self_draw_from_dealer, 6000);
    assert_eq!(points.child_self_draw_from_child, 3000);
}

#[test]
fn pinhu_tsumo_is_twenty_fu() {
    let variant = Variant::riichi();
    let hand = Hand::parse("234m567p678s11z234s", &variant.catalog).unwrap();
    let winning_tile = tile("4s");
    let shapes =
        winning_shapes(&hand, winning_tile, true, &variant, &HandContext::default()).unwrap();
    let analyses = analyze(shapes, &RiichiEngine::default(), &ScoreContext::default()).unwrap();
    let result = &analyses[0].results[0];
    assert_eq!(
        result.minipoints,
        Some(20),
        "平和自摸 20 符，实际 {:?}",
        result.minipoints
    );
    assert!(result.patterns.iter().any(|hit| hit.id == "Pinhu"));
}

#[test]
fn kokushi_is_yakuman() {
    let variant = Variant::riichi();
    // 13 张单骑：1m 作雀头，和 7z；不是十三面听。
    let hand = Hand::parse("119m19p19s123456z", &variant.catalog).unwrap();
    let winning_tile = tile("7z");
    let shapes =
        winning_shapes(&hand, winning_tile, true, &variant, &HandContext::default()).unwrap();
    let analyses = analyze(shapes, &RiichiEngine::default(), &ScoreContext::default()).unwrap();
    let result = &analyses[0].results[0];
    assert!(result.patterns.iter().any(|hit| hit.id == "Kokushi"));
    assert!(result.fan >= 13);
    assert_eq!(result.points.unwrap().dealer_discard_win, 48000);
}

#[test]
fn seven_pairs_fu_is_25() {
    let variant = Variant::riichi();
    let hand = Hand::parse("1122m3344p5566s77z", &variant.catalog).unwrap();
    let winning_tile = tile("7z");
    let shapes =
        winning_shapes(&hand, winning_tile, true, &variant, &HandContext::default()).unwrap();
    let analyses = analyze(shapes, &RiichiEngine::default(), &ScoreContext::default()).unwrap();
    let chiitoi = analyses
        .iter()
        .find(|analysis| analysis.shape.is_seven_pairs())
        .expect("应识别七对");
    assert_eq!(chiitoi.results[0].minipoints, Some(25));
}

#[test]
fn four_identical_shuntsu_are_ryanpeikou() {
    let variant = Variant::riichi();
    let hand = Hand::parse("111122223333m99s", &variant.catalog).unwrap();
    let winning_tile = tile("9s");

    let shapes = winning_shapes(
        &hand,
        winning_tile,
        false,
        &variant,
        &HandContext::default(),
    )
    .unwrap();
    let analyses = analyze(shapes, &RiichiEngine::default(), &ScoreContext::default()).unwrap();
    let result = &analyses[0].results[0];
    let ids: Vec<&str> = result.patterns.iter().map(|hit| hit.id).collect();

    assert!(ids.contains(&"Ryanpe"), "四张同顺子应算二杯口：{ids:?}");
    assert!(ids.contains(&"Junchan"), "应同时计纯全带幺九：{ids:?}");
    assert!(!ids.contains(&"Ipe"), "二杯口不应再计一杯口：{ids:?}");
    assert_eq!(result.fan, 6, "二杯口 3 + 纯全带幺九 3：{ids:?}");
    assert_eq!(result.minipoints, Some(40));
    assert_eq!(result.points.unwrap().dealer_discard_win, 18000);
}

#[test]
fn huge_dora_without_kazoe_caps_at_sanbaiman() {
    let variant = Variant::riichi();
    let hand = Hand::parse("111456p123456s11z", &variant.catalog).unwrap();
    let winning_tile = tile("1s");

    let shapes =
        winning_shapes(&hand, winning_tile, true, &variant, &HandContext::default()).unwrap();
    let engine = RiichiEngine::new(WinningHandOptions {
        counted_limit: false,
        ..WinningHandOptions::default()
    });
    let ctx = ScoreContext {
        bonus_tiles: 114_514,
        ..ScoreContext::default()
    };
    let analyses = analyze(shapes, &engine, &ctx).unwrap();
    assert_eq!(
        analyses[0].results[0].points.unwrap().dealer_self_draw_each,
        12_000
    );
}

#[test]
fn unlimited_points_keeps_common_yaku_and_uncaps_points() {
    let variant = Variant::riichi();
    let hand = Hand::parse("111456p123456s11z", &variant.catalog).unwrap();
    let winning_tile = tile("1s");

    let shapes =
        winning_shapes(&hand, winning_tile, true, &variant, &HandContext::default()).unwrap();
    // 青天井：役满不替代普通役种，点数按 符 × 2^(番 + 2) 且不封顶。
    let engine = RiichiEngine::new(WinningHandOptions {
        unlimited_points: true,
        ..WinningHandOptions::default()
    });
    // 冻结基线 `testAotenjou` 第 1 组：自风东、场风东，连风雀头 4 符。
    let ctx = ScoreContext {
        bonus_tiles: 7,
        seat_wind: Some(wind("1z")),
        round_wind: Some(wind("1z")),
        flower_count: 0,
    };
    let analyses = analyze(shapes, &engine, &ctx).unwrap();
    let result = &analyses[0].results[0];
    assert!(result.patterns.iter().any(|hit| hit.id == "Tsumo"));
    assert_eq!(result.fan, 8);
    assert_eq!(result.points.unwrap().dealer_self_draw_each, 82_000);
}

#[test]
fn extra_patterns_adds_han_only_when_menzen_or_without_furo_loss() {
    let variant = Variant::riichi();
    let hand = Hand::parse("111456p123456s11z", &variant.catalog).unwrap();
    let winning_tile = tile("1s");

    let shapes =
        winning_shapes(&hand, winning_tile, true, &variant, &HandContext::default()).unwrap();
    let engine = RiichiEngine::default().with_extra_patterns(ExtraPatterns {
        ready: true,
        after_quad: true,
        ..ExtraPatterns::default()
    });
    let analyses = analyze(shapes, &engine, &ScoreContext::default()).unwrap();
    let result = &analyses[0].results[0];
    let ids: Vec<&str> = result.patterns.iter().map(|hit| hit.id).collect();
    assert!(ids.contains(&"Richi"), "got {ids:?}");
    assert!(ids.contains(&"Rinshan"), "got {ids:?}");
    // 自摸 1 + 立直 1 + 岭上 1 = 3。
    assert_eq!(result.fan, 3);
}

/// 冻结基线 `Yakus.allExtraYaku` 的 9 个额外役种与 `Yakus.kt` 的番值 / 副露降低值。
///
/// 门清：立直 1、一发 1、岭上 1、抢杠 1、海底 1、河底 1、两立直 2、天和 13、地和 13。
/// 副露：立直、一发、两立直、天和、地和降低值等于番数，结果为 0；
/// 岭上、抢杠、海底、河底不降低，仍记 1 番。
#[test]
fn extra_patterns_table_matches_frozen_baseline() {
    let is_concealed: Vec<(&str, u16)> = ExtraPatterns::ALL
        .hits(true)
        .into_iter()
        .map(|hit| (hit.id, hit.fan))
        .collect();
    assert_eq!(
        is_concealed,
        vec![
            ("Richi", 1),
            ("Ippatsu", 1),
            ("Rinshan", 1),
            ("Chankan", 1),
            ("Haitei", 1),
            ("Houtei", 1),
            ("WRichi", 2),
            ("Tenhou", 13),
            ("Chihou", 13),
        ]
    );

    let open: Vec<(&str, u16)> = ExtraPatterns::ALL
        .hits(false)
        .into_iter()
        .map(|hit| (hit.id, hit.fan))
        .collect();
    assert_eq!(
        open,
        vec![
            ("Richi", 0),
            ("Ippatsu", 0),
            ("Rinshan", 1),
            ("Chankan", 1),
            ("Haitei", 1),
            ("Houtei", 1),
            ("WRichi", 0),
            ("Tenhou", 0),
            ("Chihou", 0),
        ]
    );

    // 冻结基线 `Yakus.allExtraYakuman` 只有天和与地和。
    let yakuman: Vec<&str> = ExtraPatterns::ALL
        .limit_hits(true)
        .into_iter()
        .map(|hit| hit.id)
        .collect();
    assert_eq!(yakuman, vec!["Tenhou", "Chihou"]);
}

/// 冻结基线 `WinningHandOptions.Default` 与 `WinningHandOptions.hanHuOptions` 的投影。
#[test]
fn hora_options_default_and_projection() {
    assert_eq!(WinningHandOptions::DEFAULT, WinningHandOptions::default());
    assert_eq!(
        WinningHandOptions::default(),
        WinningHandOptions {
            unlimited_points: false,
            allow_open_all_simples: true,
            double_wind_pair_four_fu: true,
            round_up_mangan: false,
            counted_limit: true,
            multiple_limits: true,
            compound_limits: true,
            allow_no_yaku: false,
            ron_winning_pung_open: true,
        }
    );

    let projected = WinningHandOptions {
        unlimited_points: true,
        allow_open_all_simples: false,
        double_wind_pair_four_fu: false,
        round_up_mangan: true,
        counted_limit: false,
        multiple_limits: false,
        compound_limits: false,
        allow_no_yaku: false,
        ron_winning_pung_open: true,
    }
    .point_options();
    assert_eq!(
        projected,
        PointOptions {
            unlimited_points: true,
            round_up_mangan: true,
            counted_limit: false,
        }
    );
}

// ==========================================================================
// 标准日麻规则回归
// ==========================================================================

/// 日麻七对必须是 7 个不同牌种的对子；四张同牌不能拆成两对。
#[test]
fn riichi_rejects_four_of_a_kind_seven_pairs() {
    let variant = Variant::riichi();
    let hand = Hand::parse("1111m22334455p66s", &variant.catalog).unwrap();
    let shapes =
        winning_shapes(&hand, tile("6s"), false, &variant, &HandContext::default()).unwrap();

    assert!(
        shapes.iter().all(|shape| !shape.is_seven_pairs()),
        "日麻四张同牌不得判为七对：{shapes:?}"
    );
}

/// `counted_limit = false` 只限制累计役满，不应把真实国士降为三倍满。
/// 三张同顺子按一组一杯口计，并与纯全带幺九复合。
#[test]
fn three_identical_shuntsu_count_iipeikou() {
    let variant = Variant::riichi();
    let hand = Hand::parse("123123123m789p99s", &variant.catalog).unwrap();
    let shapes =
        winning_shapes(&hand, tile("9s"), false, &variant, &HandContext::default()).unwrap();
    let analyses = analyze(shapes, &RiichiEngine::default(), &ScoreContext::default()).unwrap();
    let result = &analyses[0].results[0];
    let ids: Vec<&str> = result.patterns.iter().map(|hit| hit.id).collect();

    assert!(ids.contains(&"Ipe"), "三张同顺子应计一杯口：{ids:?}");
    assert!(ids.contains(&"Junchan"), "应同时计纯全带幺九：{ids:?}");
    assert!(!ids.contains(&"Ryanpe"), "不能计二杯口：{ids:?}");
    assert_eq!(result.fan, 4, "一杯口 1 + 纯全带幺九 3：{ids:?}");
    assert_eq!(result.points.unwrap().dealer_discard_win, 12_000);
}

#[test]
fn actual_yakuman_is_not_capped_by_counted_limit() {
    let variant = Variant::riichi();
    let hand = Hand::parse("11m9m1p9p1s9s1234567z", &variant.catalog).unwrap();
    let shapes =
        winning_shapes(&hand, tile("7z"), false, &variant, &HandContext::default()).unwrap();
    let engine = RiichiEngine::new(WinningHandOptions {
        counted_limit: false,
        ..WinningHandOptions::default()
    });
    let analyses = analyze(shapes, &engine, &ScoreContext::default()).unwrap();
    let result = &analyses[0].results[0];

    assert!(result.patterns.iter().any(|hit| hit.id == "Kokushi"));
    assert_eq!(result.fan, 13);
    assert_eq!(result.points.unwrap().dealer_discard_win, 48_000);
    assert_eq!(result.points.unwrap().child_discard_win, 32_000);
}

/// 切上满贯同时覆盖 4 番 30 符与 3 番 60 符。
#[test]
fn round_up_mangan_covers_three_han_sixty_fu() {
    let points = points_by_fan_minipoints_with(
        3,
        60,
        PointOptions {
            round_up_mangan: true,
            ..PointOptions::default()
        },
    )
    .unwrap();

    assert_eq!(points.dealer_discard_win, 12_000);
    assert_eq!(points.child_discard_win, 8_000);
}
