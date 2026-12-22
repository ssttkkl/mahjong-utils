use mahjong_core::{analyze, winning_shapes, Hand, HandContext, ScoreContext, Tile, Variant};
use mahjong_variants::{
    engine_available_for_analysis, ConfigValue, McrConfig, McrEngine, RuleConfig,
    RuleConfigPatch,
};

fn int(v: i64) -> ConfigValue {
    ConfigValue::Int(v)
}

fn boolean(v: bool) -> ConfigValue {
    ConfigValue::Bool(v)
}

fn score(text: &str, winning_tile: &str, engine: &McrEngine) -> mahjong_core::ScoreResult {
    let variant = Variant::mcr();
    let hand = Hand::parse(text, &variant.catalog).unwrap();
    let winning_tile = Tile::parse(winning_tile).unwrap();
    let shapes =
        winning_shapes(&hand, winning_tile, true, &variant, &HandContext::default()).unwrap();
    let analyses = analyze(shapes, engine, &ScoreContext::default()).unwrap();
    analyses[0].results[0].clone()
}

#[test]
fn mcr_official_preset_loads_with_min_fan_wired() {
    let config = RuleConfig::by_preset("mcr-official").unwrap();
    assert_eq!(config.id, "mcr-official");
    assert_eq!(config.variant().name, "mcr");
    assert_eq!(config.effective()["structural.min_fan"], int(8));
    assert_eq!(config.mcr_config().unwrap(), &McrConfig::default());

    // structural.min_fan 与 McrEngine::minimum_fan 使用同一来源。
    let engine = config.mcr_engine().unwrap();
    assert_eq!(engine.minimum_fan, 8);

    // 覆盖起和番后，引擎字段同步变化。
    let mut config = config;
    config
        .apply(&RuleConfigPatch::overrides(&[(
            "structural.min_fan",
            int(6),
        )]))
        .unwrap();
    assert_eq!(config.variant().min_fan, 6);
    assert_eq!(config.mcr_engine().unwrap().minimum_fan, 6);
}

#[test]
fn mcr_options_are_wired_and_change_effective_config() {
    let mut config = RuleConfig::by_preset("mcr-official").unwrap();
    // 默认值对拍。
    assert_eq!(config.effective()["mcr.flower_value"], int(1));
    assert_eq!(config.effective()["mcr.no_fan_hand_value"], int(8));
    assert_eq!(
        config.effective()["mcr.one_open_one_concealed_kong_five_fan"],
        boolean(false)
    );
    for spec in config.specs() {
        if spec.key.starts_with("mcr.") {
            assert!(spec.available, "{} 应可用", spec.key);
        }
    }
    // 覆盖后生效：不再返回 UnsupportedOption。
    config
        .apply(&RuleConfigPatch::overrides(&[("mcr.flower_value", int(2))]))
        .unwrap();
    assert_eq!(config.effective()["mcr.flower_value"], int(2));
    let engine = config.mcr_engine().unwrap();
    assert_eq!(engine.flower_value, 2);
    config
        .apply(&RuleConfigPatch::overrides(&[(
            "mcr.no_fan_hand_value",
            int(4),
        )]))
        .unwrap();
    assert_eq!(config.mcr_engine().unwrap().no_fan_hand_value, 4);
    config
        .apply(&RuleConfigPatch::overrides(&[(
            "mcr.one_open_one_concealed_kong_five_fan",
            boolean(true),
        )]))
        .unwrap();
    assert!(
        config
            .mcr_engine()
            .unwrap()
            .one_open_one_concealed_kong_five_fan
    );
}

#[test]
fn mcr_config_does_not_change_engine_results() {
    // 配置默认值与默认引擎一致。
    let config = RuleConfig::by_preset("mcr-official").unwrap();
    let engine = config.mcr_engine().unwrap();
    let via_config = score("555z666z777z123m11p", "1p", &engine);
    let via_default = score("555z666z777z123m11p", "1p", &McrEngine::default());
    assert_eq!(via_config.fan, via_default.fan);
    assert_eq!(pattern_ids(&via_config), pattern_ids(&via_default));
    assert!(via_config.fan >= 88);

    // 起和番覆盖只改变 minimum_fan 字段，不改变番种与总番。
    let mut config = config;
    config
        .apply(&RuleConfigPatch::overrides(&[(
            "structural.min_fan",
            int(6),
        )]))
        .unwrap();
    let engine = config.mcr_engine().unwrap();
    let result = score("123m456p789s11z234s", "4s", &engine);
    let default_result = score("123m456p789s11z234s", "4s", &McrEngine::default());
    assert_eq!(result.fan, default_result.fan);
    assert_eq!(engine.minimum_fan, 6);
}

#[test]
fn mcr_engine_available_for_cli_analysis() {
    assert!(engine_available_for_analysis("mcr"));
    assert!(engine_available_for_analysis("riichi"));
    assert!(engine_available_for_analysis("sichuan"));
}

fn pattern_ids(result: &mahjong_core::ScoreResult) -> Vec<&'static str> {
    let mut ids: Vec<&'static str> = result.patterns.iter().map(|hit| hit.id).collect();
    ids.sort_unstable();
    ids
}
