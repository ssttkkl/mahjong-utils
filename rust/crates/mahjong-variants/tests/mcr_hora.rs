//! mcr-complete-support 4.6/4.7 验收测试：起和、花牌、高层入口与配置接入。

use mahjong_core::{
    analyze, winning_shapes, Error, Hand, HandContext, Meld, ScoreContext, Tile, Variant,
};
use mahjong_variants::{
    winning_hand_with_config, winning_hand_with_variant, ConfigValue, McrEngine, RuleConfig,
    RuleConfigPatch, WinningHandArgs,
};

fn tile(text: &str) -> Tile {
    Tile::parse(text).unwrap()
}

fn tiles(text: &str) -> Vec<Tile> {
    mahjong_core::parse_tiles(text).unwrap()
}

/// 引擎层计分：返回最优分析的最优结果。
fn engine_score_melds(
    text: &str,
    winning_tile: &str,
    self_draw: bool,
    flower_count: u8,
    melds: &[&str],
) -> mahjong_core::ScoreResult {
    let variant = Variant::mcr();
    let hand = Hand::parse(text, &variant.catalog)
        .unwrap()
        .with_melds(melds.iter().map(|m| Meld::parse(m).unwrap()).collect());
    let shapes = winning_shapes(
        &hand,
        tile(winning_tile),
        self_draw,
        &variant,
        &HandContext::default(),
    )
    .unwrap();
    let ctx = ScoreContext {
        flower_count,
        ..ScoreContext::default()
    };
    let analyses = analyze(shapes, &McrEngine::default(), &ctx).unwrap();
    analyses[0].results[0].clone()
}

// ===== 4.6 起和与花牌 =====

#[test]
fn flowers_do_not_count_toward_minimum_fan() {
    // 2 张花牌 + 2 番手牌：fan = 4、counted_fan = 2、未达 8 番起和。
    let result = engine_score_melds("456p888p11z22z", "2z", false, 2, &["123m"]);
    let flower = result
        .patterns
        .iter()
        .find(|hit| hit.id == "Flower")
        .expect("应计花牌");
    assert_eq!(flower.fan, 2);
    assert_eq!(flower.count, 2);
    assert_eq!(result.fan, result.counted_fan + 2);
    assert_eq!(result.counted_fan, 2);
    assert_eq!(result.minimum_fan, Some(8));
    assert!(!result.minimum_fan_met);
}

#[test]
fn no_fan_hand_with_flower_meets_minimum() {
    // 除花牌外没有任何番种：无番和 8 + 花牌 1，fan = 9、counted_fan = 8，达到起和。
    let variant = Variant::mcr();
    let hand = Hand::parse("456p789s234s55z", &variant.catalog)
        .unwrap()
        .with_melds(vec![Meld::parse("222m").unwrap()]);
    let shapes =
        winning_shapes(&hand, tile("4s"), false, &variant, &HandContext::default()).unwrap();
    let ctx = ScoreContext {
        flower_count: 1,
        ..ScoreContext::default()
    };
    let analyses = analyze(shapes, &McrEngine::default(), &ctx).unwrap();
    let result = analyses[0].results[0].clone();
    let ids: Vec<&str> = result.patterns.iter().map(|hit| hit.id).collect();
    assert!(ids.contains(&"NoFan"), "{ids:?}");
    assert!(ids.contains(&"Flower"), "{ids:?}");
    assert_eq!(result.fan, 9);
    assert_eq!(result.counted_fan, 8);
    assert!(result.minimum_fan_met);
}

#[test]
fn below_minimum_fan_keeps_details_at_analysis_level() {
    let result = engine_score_melds("456p888p11z22z", "2z", false, 0, &["123m"]);
    assert_eq!(result.counted_fan, 2);
    assert!(!result.minimum_fan_met);
    assert!(!result.patterns.is_empty(), "低于起和仍保留番种明细");
}

#[test]
fn riichi_rejects_flowers() {
    let variant = Variant::riichi();
    let hand = Hand::new(tiles("123m456p789s11z"), vec![], tiles("1f"));
    let shapes = winning_shapes(&hand, tile("1z"), true, &variant, &HandContext::default());
    let is_flowers_error = match &shapes {
        Err(Error::FlowersNotAllowed) => true,
        Err(Error::Validation(errors)) => errors.contains(&Error::FlowersNotAllowed),
        _ => false,
    };
    assert!(is_flowers_error, "日麻应拒绝花牌：{shapes:?}");
}

// ===== 4.7 高层入口 =====

fn mcr_args(text: &str, winning_tile: &str) -> WinningHandArgs<'static> {
    let tiles = Box::leak(tiles(text).into_boxed_slice());
    let melds = Box::leak(Vec::new().into_boxed_slice());
    WinningHandArgs::new(tiles, melds, tile(winning_tile), true)
}

#[test]
fn winning_hand_with_variant_mcr_returns_full_fields() {
    let args = mcr_args("555z666z777z123m11p", "1p");
    let result = winning_hand_with_variant(&Variant::mcr(), &args).unwrap();
    assert_eq!(result.engine, "mcr");
    assert!(result
        .patterns
        .iter()
        .any(|hit| hit.id == "BigThreeDragons"));
    assert!(result.fan >= 88);
    assert_eq!(result.minimum_fan, Some(8));
    assert!(result.minimum_fan_met);
    assert_eq!(result.minipoints, None);
    assert_eq!(result.points, None);
    assert!(result.flowers.is_empty());
}

#[test]
fn mcr_below_minimum_fan_returns_error_with_numbers() {
    let tiles = Box::leak(tiles("456p888p11z22z").into_boxed_slice());
    let melds = Box::leak(vec![Meld::parse("123m").unwrap()].into_boxed_slice());
    let args = WinningHandArgs::new(tiles, melds, tile("2z"), false);
    let error = winning_hand_with_variant(&Variant::mcr(), &args).unwrap_err();
    match error {
        Error::BelowMinimumFan {
            counted_fan,
            minimum,
        } => {
            assert_eq!(counted_fan, 2);
            assert_eq!(minimum, 8);
        }
        other => panic!("应返回 BelowMinimumFan：{other:?}"),
    }
}

#[test]
fn mcr_flowers_in_tiles_are_separated() {
    let args = mcr_args("147m258p369s234m55m1f2f", "5m");
    let result = winning_hand_with_variant(&Variant::mcr(), &args).unwrap();
    assert_eq!(
        result
            .flowers
            .iter()
            .map(|tile| tile.to_string())
            .collect::<Vec<_>>(),
        vec!["1f", "2f"]
    );
    assert!(result.patterns.iter().any(|hit| hit.id == "Flower"));
    assert_eq!(result.fan, result.counted_fan + 2);
    // 分解与不带花牌时一致：仍是组合龙标准形。
    assert!(result
        .shape
        .melds()
        .iter()
        .any(|meld| meld.is_knitted_chow()));
}

#[test]
fn mcr_rejects_riichi_only_params() {
    let args = mcr_args("555z666z777z123m11p", "1p").with_bonus_tiles(2);
    let error = winning_hand_with_variant(&Variant::mcr(), &args).unwrap_err();
    assert!(matches!(error, Error::Unsupported(_)), "{error:?}");
}

#[test]
fn winning_hand_stays_riichi_entry() {
    let args = mcr_args("123m456p789s111z22z", "2z");
    let result = winning_hand_with_variant(&Variant::riichi(), &args).unwrap();
    assert_eq!(result.engine, "riichi");
    assert!(result.minipoints.is_some());
    assert!(result.points.is_some());
    assert_eq!(result.minimum_fan, None);
    assert!(result.minimum_fan_met);
}

// ===== 4.6.6 配置层接入 =====

#[test]
fn config_overrides_take_effect_on_mcr_engine() {
    let mut config = RuleConfig::by_preset("mcr-official").unwrap();
    config
        .apply(&RuleConfigPatch::overrides(&[(
            "mcr.flower_value",
            ConfigValue::Int(2),
        )]))
        .unwrap();
    let args = mcr_args("147m258p369s234m55m1f", "5m");
    let result = winning_hand_with_config(&args, &config).unwrap();
    let flower = result
        .patterns
        .iter()
        .find(|hit| hit.id == "Flower")
        .expect("应计花牌");
    assert_eq!(flower.fan, 2, "覆盖后每张花牌 2 番");
    assert_eq!(result.fan, result.counted_fan + 2);

    // 起和线覆盖：min_fan = 30 时 20 番不再达标。
    let mut config = RuleConfig::by_preset("mcr-official").unwrap();
    config
        .apply(&RuleConfigPatch::overrides(&[(
            "structural.min_fan",
            ConfigValue::Int(30),
        )]))
        .unwrap();
    let error = winning_hand_with_config(&args, &config).unwrap_err();
    assert!(matches!(error, Error::BelowMinimumFan { minimum: 30, .. }));
}

#[test]
fn tile_validation_precedes_mcr_specific_arg_rejection() {
    // 旧 `analyze_mcr_inner` 先做和牌参数校验，再拒绝宝牌/额外役/日麻选项；
    // 重构为 `analyze_inner` 后必须保持该错误优先级。
    use mahjong_core::{parse_tiles, Error, Tile, Variant};
    use mahjong_variants::{winning_hand_with_variant, WinningHandArgs};

    let short = parse_tiles("123m").unwrap();
    let args = WinningHandArgs::new(
        Box::leak(short.into_boxed_slice()),
        Box::leak(Vec::new().into_boxed_slice()),
        Tile::parse("3m").unwrap(),
        true,
    )
    .with_bonus_tiles(2);
    let error = winning_hand_with_variant(&Variant::mcr(), &args).unwrap_err();
    assert_eq!(error, Error::InvalidTileCount(3), "{error:?}");
}
