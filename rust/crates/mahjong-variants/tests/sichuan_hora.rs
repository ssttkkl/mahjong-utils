//! 川麻高层和牌入口：`winning_hand_with_variant` / `winning_hand_with_config` 的 sichuan 分支。
//!
//! 结果只含番型与总番（`minipoints` / `points` 为 `None`），与 `SichuanEngine`
//! 直接计分逐项对拍；默认配置下必须声明定缺。

use mahjong_core::{
    parse_tiles, winning_shapes, Error, Hand, HandContext, ScoreContext, ScoringEngine, Suit, Tile,
    Variant,
};
use mahjong_variants::{
    analyze_winning_hand_with_config, winning_hand_with_config, winning_hand_with_variant,
    ConfigValue, ExtraPatterns, LackSuitSource, RuleConfig, RuleConfigPatch, SichuanEngine,
    WinningHandArgs, WinningHandOptions,
};

/// 平胡自摸手牌（不含索子，定缺 `s`）：`123m456m789m123p11p` + `1p`。
fn ping_hu_args() -> WinningHandArgs<'static> {
    let tiles = parse_tiles("123m456m789m123p11p").unwrap();
    WinningHandArgs::new(
        Box::leak(tiles.into_boxed_slice()),
        Box::leak(Vec::new().into_boxed_slice()),
        Tile::parse("1p").unwrap(),
        true,
    )
    .with_lack_suit(Some(Suit::Bamboo))
}

#[test]
fn sichuan_variant_returns_patterns_and_fan_without_points() {
    let result = winning_hand_with_variant(&Variant::sichuan(), &ping_hu_args()).unwrap();
    assert_eq!(result.engine, "sichuan");
    assert!(result.pattern_ids().contains(&"Sichuan.PingHu"));
    assert!(result.pattern_ids().contains(&"Sichuan.SelfDraw"));
    // 平胡 1 + 自摸 1 = 2 番。
    assert_eq!(result.fan, 2);
    assert_eq!(result.counted_fan, 2);
    // 高层结果不带符数与点数，也不返回支付。
    assert_eq!(result.minipoints, None);
    assert_eq!(result.points, None);
    assert_eq!(result.minimum_fan, None);
    assert!(result.minimum_fan_met);
    assert!(!result.has_limit);
    assert!(result.flowers.is_empty());
}

#[test]
fn sichuan_missing_lack_suit_is_enumerated() {
    let tiles = parse_tiles("123m456m789m123p11p").unwrap();
    let args = WinningHandArgs::new(
        Box::leak(tiles.into_boxed_slice()),
        Box::leak(Vec::new().into_boxed_slice()),
        Tile::parse("1p").unwrap(),
        true,
    );
    let result = winning_hand_with_variant(&Variant::sichuan(), &args).unwrap();
    assert_eq!(result.inputs.lack_suit, Some(Suit::Bamboo));
    assert_eq!(
        result.inputs.lack_suit_source,
        Some(LackSuitSource::Enumerated)
    );
}

#[test]
fn sichuan_rejects_hand_containing_lack_suit() {
    // 手牌含索子但声明缺索：定缺未清空，不能和牌。
    let tiles = parse_tiles("123m456m789p11s22p").unwrap();
    let args = WinningHandArgs::new(
        Box::leak(tiles.into_boxed_slice()),
        Box::leak(Vec::new().into_boxed_slice()),
        Tile::parse("2p").unwrap(),
        true,
    )
    .with_lack_suit(Some(Suit::Bamboo));
    let error = winning_hand_with_variant(&Variant::sichuan(), &args).unwrap_err();
    assert!(matches!(error, Error::Unsupported(_)), "{error:?}");
}

/// `structural.requires_lack_suit` 只是牌局层元数据：取 `false` 不改变分析，缺省仍枚举。
#[test]
fn sichuan_config_requires_lack_suit_does_not_gate_analysis() {
    let mut config = RuleConfig::by_preset("sichuan-chengdu").unwrap();
    config
        .apply(&RuleConfigPatch::overrides(&[(
            "structural.requires_lack_suit",
            ConfigValue::Bool(false),
        )]))
        .unwrap();

    let tiles = parse_tiles("123m456m789m123p11p").unwrap();
    let args = WinningHandArgs::new(
        Box::leak(tiles.into_boxed_slice()),
        Box::leak(Vec::new().into_boxed_slice()),
        Tile::parse("1p").unwrap(),
        true,
    );
    let result = winning_hand_with_config(&args, &config).unwrap();
    assert_eq!(result.engine, "sichuan");
    assert!(result.pattern_ids().contains(&"Sichuan.PingHu"));
}

#[test]
fn sichuan_config_overrides_fan_values() {
    // 清一色（非对对胡、无四张同牌）：`234m456m789m111m55m` + `5m`，自摸。
    let tiles = parse_tiles("234m456m789m111m55m").unwrap();
    let make_args = || {
        WinningHandArgs::new(
            Box::leak(tiles.clone().into_boxed_slice()),
            Box::leak(Vec::new().into_boxed_slice()),
            Tile::parse("5m").unwrap(),
            true,
        )
        .with_lack_suit(Some(Suit::Bamboo))
    };

    let default = winning_hand_with_variant(&Variant::sichuan(), &make_args()).unwrap();
    let qing = default
        .patterns
        .iter()
        .find(|hit| hit.id == "Sichuan.QingYiSe")
        .unwrap();
    assert_eq!(qing.fan, 4);
    // 清一色 4 + 自摸 1 = 5。
    assert_eq!(default.fan, 5);

    let mut config = RuleConfig::by_preset("sichuan-chengdu").unwrap();
    config
        .apply(&RuleConfigPatch::overrides(&[(
            "sichuan.fans.qing_yi_se",
            ConfigValue::Int(6),
        )]))
        .unwrap();
    let overridden = winning_hand_with_config(&make_args(), &config).unwrap();
    let qing = overridden
        .patterns
        .iter()
        .find(|hit| hit.id == "Sichuan.QingYiSe")
        .unwrap();
    assert_eq!(qing.fan, 6);
    assert_eq!(overridden.fan, 7);
}

#[test]
fn sichuan_rejects_bonus_tiles_and_riichi_extras() {
    let args = ping_hu_args().with_bonus_tiles(2);
    let error = winning_hand_with_variant(&Variant::sichuan(), &args).unwrap_err();
    assert!(matches!(error, Error::Unsupported(_)), "{error:?}");

    let args = ping_hu_args().with_extra_patterns(ExtraPatterns {
        ready: true,
        ..ExtraPatterns::default()
    });
    let error = winning_hand_with_variant(&Variant::sichuan(), &args).unwrap_err();
    assert!(matches!(error, Error::Unsupported(_)), "{error:?}");

    let args = ping_hu_args().with_options(WinningHandOptions {
        allow_no_yaku: true,
        ..WinningHandOptions::default()
    });
    let error = winning_hand_with_variant(&Variant::sichuan(), &args).unwrap_err();
    assert!(matches!(error, Error::Unsupported(_)), "{error:?}");
}

#[test]
fn high_level_matches_sichuan_engine_directly() {
    // 高层入口与 SichuanEngine 直接计分逐项对拍。
    let variant = Variant::sichuan();
    let tiles = parse_tiles("111m222m333m55m999m").unwrap();
    let winning = Tile::parse("9m").unwrap();
    let args = WinningHandArgs::new(
        Box::leak(tiles.into_boxed_slice()),
        Box::leak(Vec::new().into_boxed_slice()),
        winning,
        true,
    )
    .with_lack_suit(Some(Suit::Bamboo));

    let high =
        analyze_winning_hand_with_config(&args, &RuleConfig::by_preset("sichuan-chengdu").unwrap())
            .unwrap();

    let hand = Hand::new(parse_tiles("111m222m333m55m999m").unwrap(), vec![], vec![]);
    let shapes = winning_shapes(
        &hand,
        winning,
        true,
        &variant,
        &HandContext {
            lack_suit: Some(Suit::Bamboo),
        },
    )
    .unwrap();
    let engine = SichuanEngine::default();
    let direct = engine
        .score(&shapes[0], &ScoreContext::default())
        .unwrap()
        .remove(0);

    assert_eq!(high.engine, direct.engine);
    assert_eq!(high.patterns, direct.patterns);
    assert_eq!(high.fan, direct.fan);
    assert_eq!(high.counted_fan, direct.counted_fan);
    assert_eq!(high.minipoints, direct.minipoints);
    assert_eq!(high.points, direct.points);
    // 清对：清一色 + 对对胡只计清对 8 番，另加自摸 1 番。
    assert!(high.pattern_ids().contains(&"Sichuan.QingDui"));
    assert_eq!(high.fan, 9);
}
