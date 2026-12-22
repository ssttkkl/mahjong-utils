use mahjong_core::{
    parse_tiles, winning_shapes, Hand, HandContext, ScoreContext, ScoringEngine, Tile, Variant,
};
use mahjong_variants::{
    kong_payment, kong_payment_with, payment, ConfigValue, KongKind, RuleConfig, RuleConfigPatch,
    SichuanConfig, SichuanEngine, SichuanFans, SichuanKongRules, SichuanRules,
};

fn int(v: i64) -> ConfigValue {
    ConfigValue::Int(v)
}

fn boolean(v: bool) -> ConfigValue {
    ConfigValue::Bool(v)
}

fn sichuan_config_with(overrides: &[(&str, ConfigValue)]) -> RuleConfig {
    let mut config = RuleConfig::by_preset("sichuan-chengdu").unwrap();
    config
        .apply(&RuleConfigPatch::overrides(overrides))
        .unwrap();
    config
}

fn score_first(
    text: &str,
    winning_tile: &str,
    self_draw: bool,
    config: &RuleConfig,
) -> mahjong_variants::SichuanEngine {
    let variant = Variant::sichuan();
    let hand = Hand::parse(text, &variant.catalog).unwrap();
    let winning_tile = Tile::parse(winning_tile).unwrap();
    let shapes = winning_shapes(
        &hand,
        winning_tile,
        self_draw,
        &variant,
        &HandContext::default(),
    )
    .unwrap();
    let engine = SichuanEngine::from_config(config.sichuan_config().unwrap());
    let result = engine
        .score(&shapes[0], &ScoreContext::default())
        .unwrap()
        .remove(0);
    assert_eq!(result.engine, "sichuan");
    engine
}

fn fan_of(
    text: &str,
    winning_tile: &str,
    self_draw: bool,
    config: &RuleConfig,
) -> (u16, Vec<(String, u16)>) {
    let variant = Variant::sichuan();
    let hand = Hand::parse(text, &variant.catalog).unwrap();
    let winning_tile = Tile::parse(winning_tile).unwrap();
    let shapes = winning_shapes(
        &hand,
        winning_tile,
        self_draw,
        &variant,
        &HandContext::default(),
    )
    .unwrap();
    let engine = SichuanEngine::from_config(config.sichuan_config().unwrap());
    let result = engine
        .score(&shapes[0], &ScoreContext::default())
        .unwrap()
        .remove(0);
    let patterns = result
        .patterns
        .iter()
        .map(|hit| (hit.id.to_owned(), hit.fan))
        .collect();
    (result.fan, patterns)
}

#[test]
fn sichuan_config_default_matches_existing_rules() {
    // 默认对拍：SichuanConfig 与现有 SichuanRules / SichuanFans 逐字段相等。
    let config = SichuanConfig::default();
    let rules = SichuanRules::default();
    assert_eq!(config.to_rules(), rules);
    assert_eq!(SichuanConfig::from_rules(&rules), config);
    assert_eq!(config.fans, SichuanFans::default());
    assert_eq!(config.kong, SichuanKongRules::default());
    assert_eq!(config.base, 1);
    assert_eq!(config.cap, 0);
    assert_eq!(config.self_draw_fan, 1);
    assert_eq!(config.gen_fan, 1);

    let preset = RuleConfig::by_preset("sichuan-chengdu").unwrap();
    assert_eq!(preset.sichuan_config().unwrap().to_rules(), rules);
}

#[test]
fn overrides_map_to_every_declared_field() {
    let config = sichuan_config_with(&[
        ("sichuan.base", int(2)),
        ("sichuan.cap", int(4)),
        ("sichuan.self_draw_fan", int(2)),
        ("sichuan.gen_fan", int(3)),
        ("sichuan.fans.ping_hu", int(0)),
        ("sichuan.fans.dui_dui_hu", int(2)),
        ("sichuan.fans.qing_yi_se", int(6)),
        ("sichuan.fans.qi_dui", int(5)),
        ("sichuan.fans.long_qi_dui", int(10)),
        ("sichuan.fans.qing_dui", int(9)),
        ("sichuan.fans.jiang_dui", int(7)),
        ("sichuan.fans.yao_jiu", int(12)),
        ("sichuan.fans.dai_yao_jiu", int(5)),
        ("sichuan.fans.jin_gou_diao", int(6)),
        ("sichuan.fans.shi_ba_luo_han", int(18)),
        ("sichuan.kong.direct", int(5)),
        ("sichuan.kong.added", int(4)),
        ("sichuan.kong.concealed", int(3)),
        ("sichuan.kong.enabled", boolean(false)),
    ]);
    let config = config.sichuan_config().unwrap();
    let rules = config.to_rules();
    assert_eq!(rules.base, 2);
    assert_eq!(rules.cap, 4);
    assert_eq!(rules.self_draw_fan, 2);
    assert_eq!(rules.gen_fan, 3);
    assert_eq!(rules.fans.ping_hu, 0);
    assert_eq!(rules.fans.dui_dui_hu, 2);
    assert_eq!(rules.fans.qing_yi_se, 6);
    assert_eq!(rules.fans.qi_dui, 5);
    assert_eq!(rules.fans.long_qi_dui, 10);
    assert_eq!(rules.fans.qing_dui, 9);
    assert_eq!(rules.fans.jiang_dui, 7);
    assert_eq!(rules.fans.yao_jiu, 12);
    assert_eq!(rules.fans.dai_yao_jiu, 5);
    assert_eq!(rules.fans.jin_gou_diao, 6);
    assert_eq!(rules.fans.shi_ba_luo_han, 18);
    assert_eq!(rules.kong.direct, 5);
    assert_eq!(rules.kong.added, 4);
    assert_eq!(rules.kong.concealed, 3);
    assert!(!rules.kong.enabled);
}

#[test]
fn fan_value_override_changes_engine_result() {
    // 清一色手牌：默认 4 番，覆盖为 6 番。
    let hand = ("123m456m789m234m55m", "5m", false);
    let default = RuleConfig::by_preset("sichuan-chengdu").unwrap();
    let (fan, patterns) = fan_of(hand.0, hand.1, hand.2, &default);
    assert!(patterns.iter().any(|(id, _)| id == "Sichuan.QingYiSe"));
    assert_eq!(fan, 4);

    let overridden = sichuan_config_with(&[("sichuan.fans.qing_yi_se", int(6))]);
    let (fan, patterns) = fan_of(hand.0, hand.1, hand.2, &overridden);
    assert_eq!(
        patterns
            .iter()
            .find(|(id, _)| id == "Sichuan.QingYiSe")
            .unwrap()
            .1,
        6
    );
    assert_eq!(fan, 6);
}

#[test]
fn cap_limits_total_fan_and_payment() {
    // 原始总番 6，封顶 4 后有效总番为 4，支付按 4 番计算。
    let config =
        sichuan_config_with(&[("sichuan.fans.qing_yi_se", int(6)), ("sichuan.cap", int(4))]);
    let (fan, _) = fan_of("123m456m789m234m55m", "5m", false, &config);
    assert_eq!(fan, 4);

    let rules = config.sichuan_config().unwrap().to_rules();
    let pay = payment(6, &rules, false);
    assert_eq!(pay.total, 1 << 4);
    assert_eq!(pay.from_discarder, 16);

    // cap = 0 表示不封顶。
    let default = RuleConfig::by_preset("sichuan-chengdu").unwrap();
    let (fan, _) = fan_of("123m456m789m234m55m", "5m", false, &default);
    assert_eq!(fan, 4, "默认不封顶时清一色仍为 4 番");
}

#[test]
fn self_draw_and_gen_fan_are_configurable() {
    // 自摸平胡：默认平胡 1 + 自摸 1 = 2；self_draw_fan = 2 时为 3。
    let hand = ("123m456m789m123p11s", "1s", true);
    let default = RuleConfig::by_preset("sichuan-chengdu").unwrap();
    let (fan, patterns) = fan_of(hand.0, hand.1, hand.2, &default);
    assert!(patterns
        .iter()
        .any(|(id, v)| id == "Sichuan.PingHu" && *v == 1));
    assert!(patterns
        .iter()
        .any(|(id, v)| id == "Sichuan.SelfDraw" && *v == 1));
    assert_eq!(fan, 2);

    let overridden = sichuan_config_with(&[("sichuan.self_draw_fan", int(2))]);
    let (fan, patterns) = fan_of(hand.0, hand.1, hand.2, &overridden);
    assert!(patterns
        .iter()
        .any(|(id, v)| id == "Sichuan.SelfDraw" && *v == 2));
    assert_eq!(fan, 3);

    // 根：四张同牌，gen_fan 控制每根番值。
    let gen_hand = ("1111m23m456p789p55s", "5s", false);
    let default = RuleConfig::by_preset("sichuan-chengdu").unwrap();
    let (fan, patterns) = fan_of(gen_hand.0, gen_hand.1, gen_hand.2, &default);
    assert!(patterns
        .iter()
        .any(|(id, v)| id == "Sichuan.Gen" && *v == 1));
    let with_gen = sichuan_config_with(&[("sichuan.gen_fan", int(3))]);
    let (fan2, patterns) = fan_of(gen_hand.0, gen_hand.1, gen_hand.2, &with_gen);
    assert!(patterns
        .iter()
        .any(|(id, v)| id == "Sichuan.Gen" && *v == 3));
    assert_eq!(fan2, fan + 2);
}

#[test]
fn kong_payments_follow_config() {
    let default = RuleConfig::by_preset("sichuan-chengdu").unwrap();
    let rules = default.sichuan_config().unwrap().to_rules();
    // 默认倍率与旧入口一致。
    assert_eq!(kong_payment(KongKind::Direct, 2), (6, 0));
    assert_eq!(rules.kong_payment(KongKind::Direct, 2), (6, 0));
    assert_eq!(rules.kong_payment(KongKind::Added, 2), (0, 4));
    assert_eq!(rules.kong_payment(KongKind::Concealed, 2), (0, 4));

    let config = sichuan_config_with(&[
        ("sichuan.kong.direct", int(2)),
        ("sichuan.kong.added", int(1)),
        ("sichuan.kong.concealed", int(3)),
    ]);
    let kong = config.sichuan_config().unwrap().kong;
    assert_eq!(kong_payment_with(KongKind::Direct, 2, &kong), (4, 0));
    assert_eq!(kong_payment_with(KongKind::Added, 2, &kong), (0, 2));
    assert_eq!(kong_payment_with(KongKind::Concealed, 2, &kong), (0, 6));

    // 关闭杠分：所有杠分支付为 0。
    let disabled = sichuan_config_with(&[("sichuan.kong.enabled", boolean(false))]);
    let kong = disabled.sichuan_config().unwrap().kong;
    for kind in [KongKind::Direct, KongKind::Added, KongKind::Concealed] {
        assert_eq!(kong_payment_with(kind, 2, &kong), (0, 0));
    }
}

#[test]
fn structural_overrides_keep_catalog() {
    let config = sichuan_config_with(&[
        ("structural.min_fan", int(2)),
        ("structural.allows_chi", boolean(true)),
        ("structural.requires_lack_suit", boolean(false)),
        ("structural.seven_pairs_allows_quad", boolean(false)),
    ]);
    let variant = config.variant();
    assert_eq!(variant.min_fan, 2);
    assert!(variant.allows_chi);
    assert!(!variant.requires_lack_suit);
    assert!(!variant.seven_pairs_allows_quad);
    assert_eq!(variant.catalog.len(), 27, "川麻牌集必须保持 27 种");
    assert_eq!(variant.hand_size, 14);
    assert_eq!(variant.forms.len(), 2);
    config.validate().unwrap();

    // requires_lack_suit = false 时不再强制定缺约束。
    variant.validate_lack_suit(None).unwrap();
}

#[test]
fn default_sichuan_scores_are_unchanged() {
    // 默认 preset 的既有番型测试对拍。
    let default = RuleConfig::by_preset("sichuan-chengdu").unwrap();
    let (fan, patterns) = fan_of("111m222m333m55m999m", "9m", false, &default);
    assert!(patterns.iter().any(|(id, _)| id == "Sichuan.QingDui"));
    assert_eq!(fan, 8);

    let (fan, patterns) = fan_of("1111m2233p4455s66s", "6s", false, &default);
    assert!(patterns.iter().any(|(id, _)| id == "Sichuan.LongQiDui"));
    assert_eq!(fan, 8);

    let rules = default.sichuan_config().unwrap().to_rules();
    let ron = payment(3, &rules, false);
    assert_eq!(ron.total, 8);
    assert_eq!(ron.from_discarder, 8);
    let self_draw = payment(2, &rules, true);
    assert_eq!(self_draw.from_each, 4);
}

#[test]
fn score_first_returns_engine_from_config() {
    let _ = parse_tiles("11s").unwrap();
    let config = RuleConfig::by_preset("sichuan-chengdu").unwrap();
    let engine = score_first("123m456m789m123p11s", "1s", false, &config);
    assert_eq!(engine.id(), "sichuan");
}
