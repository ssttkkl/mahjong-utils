use mahjong_core::{
    parse_tiles, Hand, HandContext, Meld, MeldEfficiencyOptions, Tile, TileKind, Variant,
};
use mahjong_variants::{
    hand_efficiency_with_config, meld_efficiency_with_config, points_by_fan_minipoints_with,
    winning_hand, winning_hand_with_config, ConfigValue, RiichiConfig, RuleConfig, RuleConfigPatch,
    WinningHandArgs, WinningHandOptions,
};

fn boolean(v: bool) -> ConfigValue {
    ConfigValue::Bool(v)
}

fn wind(text: &str) -> Option<TileKind> {
    Some(TileKind::parse(text).expect("风牌文本应可解析"))
}

fn riichi_config_with(overrides: &[(&str, ConfigValue)]) -> RuleConfig {
    let mut config = RuleConfig::by_preset("riichi-standard").unwrap();
    config
        .apply(&RuleConfigPatch::overrides(overrides))
        .unwrap();
    config
}

#[test]
fn riichi_config_default_matches_winning_hand_options_default() {
    let options = RiichiConfig::default().to_options();
    assert_eq!(options, WinningHandOptions::DEFAULT);
    assert_eq!(RiichiConfig::from_options(options), RiichiConfig::default());
}

#[test]
fn config_options_drive_winning_hand_analysis() {
    // 食断：副露断幺手牌，默认允许食断得 1 番；关闭后无役。
    let melds = vec![
        Meld::parse_with_concealed_kong("234s", false).unwrap(),
        Meld::parse_with_concealed_kong("456s", false).unwrap(),
        Meld::parse_with_concealed_kong("567s", false).unwrap(),
    ];
    let tiles = parse_tiles("2233p").unwrap();
    let winning = Tile::parse("3p").unwrap();

    let open = riichi_config_with(&[("riichi.allow_no_yaku", boolean(true))]);
    let no_kuitan = riichi_config_with(&[
        ("riichi.allow_no_yaku", boolean(true)),
        ("riichi.allow_open_all_simples", boolean(false)),
    ]);

    let args = WinningHandArgs::new(&tiles, &melds, winning, true);
    let with_kuitan = winning_hand_with_config(&args, &open).unwrap();
    let without = winning_hand_with_config(&args, &no_kuitan).unwrap();
    assert!(with_kuitan.pattern_ids().contains(&"Tanyao"));
    assert_eq!(with_kuitan.fan, 1);
    assert!(!without.pattern_ids().contains(&"Tanyao"));
    assert_eq!(without.fan, 0);
}

#[test]
fn no_yaku_is_rejected_by_default_and_allowed_by_config() {
    let melds = vec![Meld::parse_with_concealed_kong("789p", false).unwrap()];
    let tiles = parse_tiles("12323467m11z").unwrap();
    let winning = Tile::parse("5m").unwrap();
    // 手牌是东雀头；给出南风后仍无役，缺风说明不参与这条断言。
    let args =
        WinningHandArgs::new(&tiles, &melds, winning, true).with_winds(wind("2z"), wind("2z"));

    let default = RuleConfig::by_preset("riichi-standard").unwrap();
    let error = winning_hand_with_config(&args, &default).unwrap_err();
    assert_eq!(error, mahjong_core::Error::NoYaku);

    let allowed = riichi_config_with(&[("riichi.allow_no_yaku", boolean(true))]);
    let result = winning_hand_with_config(&args, &allowed).unwrap();
    assert_eq!(result.fan, 0);
}

#[test]
fn config_path_matches_options_path_on_all_switches() {
    // 同一手牌上，八个开关的各种组合下，配置入口与旧 options 入口结果一致。
    let cases: Vec<Vec<(&str, ConfigValue)>> = vec![
        vec![],
        vec![("riichi.round_up_mangan", boolean(true))],
        vec![("riichi.unlimited_points", boolean(true))],
        vec![("riichi.counted_limit", boolean(false))],
        vec![("riichi.multiple_limits", boolean(false))],
        vec![("riichi.compound_limits", boolean(false))],
        vec![("riichi.double_wind_pair_four_fu", boolean(false))],
        vec![("riichi.allow_no_yaku", boolean(true))],
        vec![
            ("riichi.round_up_mangan", boolean(true)),
            ("riichi.unlimited_points", boolean(true)),
            ("riichi.multiple_limits", boolean(false)),
            ("riichi.compound_limits", boolean(false)),
            ("riichi.allow_no_yaku", boolean(true)),
        ],
    ];
    let hands: Vec<(&str, &str, bool)> = vec![
        ("11122233344455z", "5z", true),
        ("111456p123456s11z", "1s", false),
        ("123m456p789s111z22z", "1z", true),
        ("19m19s19p12345677z", "1z", false),
    ];
    for (tiles_text, winning_text, self_draw) in hands {
        let tiles = parse_tiles(tiles_text).unwrap();
        let winning = Tile::parse(winning_text).unwrap();
        for overrides in &cases {
            let config = riichi_config_with(overrides);
            let options = config.riichi_config().unwrap().to_options();
            let args = || {
                WinningHandArgs::new(&tiles, &[], winning, self_draw).with_winds(
                    Some(Tile::parse("1z").unwrap().kind()),
                    Some(Tile::parse("1z").unwrap().kind()),
                )
            };
            let via_options = winning_hand(&args().with_options(options));
            let via_config = winning_hand_with_config(&args(), &config);
            match (&via_options, &via_config) {
                (Ok(a), Ok(b)) => {
                    assert_eq!(a.fan, b.fan, "{tiles_text} {overrides:?}");
                    assert_eq!(a.minipoints, b.minipoints, "{tiles_text} {overrides:?}");
                    assert_eq!(a.points, b.points, "{tiles_text} {overrides:?}");
                    assert_eq!(
                        a.pattern_ids(),
                        b.pattern_ids(),
                        "{tiles_text} {overrides:?}"
                    );
                }
                (Err(a), Err(b)) => assert_eq!(a, b, "{tiles_text} {overrides:?}"),
                _ => panic!("两条路径结果不一致：{tiles_text} {overrides:?}"),
            }
        }
    }
}

#[test]
fn round_up_mangan_and_unlimited_points_reach_point_table() {
    // 切上满贯：3 番 60 符按满贯计。
    let config = riichi_config_with(&[("riichi.round_up_mangan", boolean(true))]);
    let options = config.riichi_config().unwrap().to_options().point_options();
    let points = points_by_fan_minipoints_with(3, 60, options).unwrap();
    assert_eq!(points.dealer_discard_win, 12000);
    assert_eq!(points.child_discard_win, 8000);

    // 默认无切上：3 番 60 符仍为跳满档。
    let default_points =
        points_by_fan_minipoints_with(3, 60, WinningHandOptions::DEFAULT.point_options()).unwrap();
    assert_eq!(default_points.dealer_discard_win, 11600);

    // 青天井：5 番 30 符不封顶。
    let unlimited = riichi_config_with(&[("riichi.unlimited_points", boolean(true))]);
    let options = unlimited
        .riichi_config()
        .unwrap()
        .to_options()
        .point_options();
    let points = points_by_fan_minipoints_with(5, 30, options).unwrap();
    assert_eq!(points.dealer_discard_win, 23100);
}

#[test]
fn structural_seven_pairs_quad_follows_config() {
    let tiles = parse_tiles("1111m22334455p66m").unwrap();
    let winning = Tile::parse("6m").unwrap();
    let args = WinningHandArgs::new(&tiles, &[], winning, true);

    // 默认日麻：七对不允许四张同牌，该手牌不构成七对和牌形。
    let default = RuleConfig::by_preset("riichi-standard").unwrap();
    assert!(winning_hand_with_config(&args, &default).is_err());

    // 覆盖结构选项后同一手牌可分解为七对。
    let quad = riichi_config_with(&[("structural.seven_pairs_allows_quad", boolean(true))]);
    let result = winning_hand_with_config(&args, &quad).unwrap();
    assert!(result.pattern_ids().contains(&"Chitoi"));
    assert!(result.pattern_ids().contains(&"Tsumo"));
    assert_eq!(result.fan, 3);
    assert!(quad.effective()["structural.seven_pairs_allows_quad"] == boolean(true));
}

#[test]
fn structural_allows_chi_controls_meld_efficiency() {
    let hand = Hand::parse("3467m119p", &Variant::sichuan().catalog).unwrap();
    let chance = Tile::parse("5m").unwrap();
    let ctx = HandContext::default();
    let options = MeldEfficiencyOptions::default();

    let default = RuleConfig::by_preset("sichuan-chengdu").unwrap();
    let info = meld_efficiency_with_config(&hand, chance, &default, &ctx, &options).unwrap();
    assert!(info.chows.is_empty(), "川麻默认不可吃");

    let mut allow_chi = RuleConfig::by_preset("sichuan-chengdu").unwrap();
    allow_chi
        .apply(&RuleConfigPatch::overrides(&[(
            "structural.allows_chi",
            boolean(true),
        )]))
        .unwrap();
    let info = meld_efficiency_with_config(&hand, chance, &allow_chi, &ctx, &options).unwrap();
    assert!(!info.chows.is_empty(), "覆盖 allows_chi 后应允许吃");
    assert_eq!(allow_chi.variant().catalog.len(), 27, "牌集不得变化");
}

#[test]
fn hand_efficiency_with_config_uses_variant_structure() {
    // 只有允许四张同牌时才能七对和牌的手牌。
    let hand = Hand::parse("1111m2222p3333s44z", &Variant::riichi().catalog).unwrap();
    let ctx = HandContext::default();
    let default = RuleConfig::by_preset("riichi-standard").unwrap();
    let quad = riichi_config_with(&[("structural.seven_pairs_allows_quad", boolean(true))]);

    let strict = hand_efficiency_with_config(&hand, &default, &ctx).unwrap();
    let relaxed = hand_efficiency_with_config(&hand, &quad, &ctx).unwrap();
    assert_eq!(
        relaxed.distance, -1,
        "允许四张同牌时应为和牌形：{relaxed:?}"
    );
    assert!(
        strict.distance > relaxed.distance,
        "默认严格七对：{strict:?}"
    );
}
