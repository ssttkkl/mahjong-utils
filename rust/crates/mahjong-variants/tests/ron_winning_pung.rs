//! 日麻荣和双碰完成刻子的明暗配置：`riichi.ron_winning_pung_open`。
//!
//! 默认 `true` 与旧行为对拍（明刻计符、不计暗刻）；`false` 时同一手牌
//! 符数按暗刻增加，三暗刻/四暗刻计数同步变化。

use mahjong_core::{parse_tiles, Tile, Variant};
use mahjong_variants::{
    analyze_winning_hand_with_variant, winning_hand_with_config, ConfigValue, RuleConfig,
    RuleConfigPatch, WinningHandArgs, WinningHandOptions,
};

// 对碰荣和手牌：`123m222p333p44m55s` + 和牌张 `5s`，荣和完成刻子 `555s`。
fn ron_args() -> WinningHandArgs<'static> {
    let tiles = parse_tiles("123m222p333p44m55s").unwrap();
    WinningHandArgs::new(
        Box::leak(tiles.into_boxed_slice()),
        Box::leak(Vec::new().into_boxed_slice()),
        Tile::parse("5s").unwrap(),
        false,
    )
}

fn options_with(ron_winning_pung_open: bool) -> WinningHandOptions {
    WinningHandOptions {
        ron_winning_pung_open,
        // 分析接口在无役时仍走 NoYaku 门禁，这里只关心符数与暗刻口径。
        allow_no_yaku: true,
        ..WinningHandOptions::default()
    }
}

#[test]
fn default_true_counts_ron_pung_as_open() {
    let args = ron_args().with_options(options_with(true));
    let result = analyze_winning_hand_with_variant(&Variant::riichi(), &args).unwrap();
    // 20 底符 + 门清荣和 10 符 + 暗刻 222p/333p 各 4 符 + 明刻 555s 2 符 = 40 符。
    assert_eq!(result.minipoints, Some(40));
    // 荣和完成刻子不计暗刻：只有 2 个暗刻，三暗刻不成立。
    assert!(!result.pattern_ids().contains(&"Sananko"));
    assert!(!result.pattern_ids().contains(&"Suanko"));
}

#[test]
fn false_counts_ron_pung_as_concealed_in_fu_and_anko() {
    let args = ron_args();
    let args = args.with_options(options_with(false));
    let result = analyze_winning_hand_with_variant(&Variant::riichi(), &args).unwrap();
    // 555s 改按暗刻 4 符：20 + 10 + 4 + 4 + 4 = 42，向上取整 50 符。
    assert_eq!(result.minipoints, Some(50));
    // 暗刻变为 3 个：三暗刻成立，且符数与暗刻数读同一开关。
    assert!(result.pattern_ids().contains(&"Sananko"));
    assert!(!result.pattern_ids().contains(&"Suanko"));
}

#[test]
fn four_concealed_pungs_become_suanko_when_switch_is_false() {
    // 对碰荣和补上第 4 副刻子：`222m333m444p44s55s` + `5s`。
    let tiles = parse_tiles("222m333m444p44s55s").unwrap();
    let args = WinningHandArgs::new(
        Box::leak(tiles.into_boxed_slice()),
        Box::leak(Vec::new().into_boxed_slice()),
        Tile::parse("5s").unwrap(),
        false,
    );

    let open = analyze_winning_hand_with_variant(
        &Variant::riichi(),
        &args.clone().with_options(options_with(true)),
    )
    .unwrap();
    assert!(open.pattern_ids().contains(&"Sananko"));
    assert!(!open.pattern_ids().contains(&"Suanko"));

    let concealed = analyze_winning_hand_with_variant(
        &Variant::riichi(),
        &args.with_options(options_with(false)),
    )
    .unwrap();
    // 四暗刻役满替代三暗刻；符数两档都向上取整到 50，但役种不同。
    assert!(concealed.pattern_ids().contains(&"Suanko"));
    assert!(!concealed.pattern_ids().contains(&"Sananko"));
    assert_eq!(concealed.fan, 13);
    assert_eq!(concealed.minipoints, Some(50));
}

#[test]
fn config_key_drives_the_same_switch() {
    let args = ron_args();
    let mut config = RuleConfig::by_preset("riichi-standard").unwrap();
    config
        .apply(&RuleConfigPatch::overrides(&[(
            "riichi.ron_winning_pung_open",
            ConfigValue::Bool(false),
        )]))
        .unwrap();
    assert!(!config.riichi_config().unwrap().ron_winning_pung_open);
    let result = winning_hand_with_config(&args, &config).unwrap();
    // 无役门禁：默认 allow_no_yaku=false，本手牌仅三暗刻，可以和牌。
    assert_eq!(result.minipoints, Some(50));
    assert!(result.pattern_ids().contains(&"Sananko"));
}

#[test]
fn config_schema_exposes_the_key_with_default_true() {
    let config = RuleConfig::by_preset("riichi-standard").unwrap();
    let spec = config
        .specs()
        .iter()
        .find(|spec| spec.key == "riichi.ron_winning_pung_open")
        .expect("schema MUST 含 riichi.ron_winning_pung_open");
    assert!(spec.available);
    assert_eq!(spec.default, ConfigValue::Bool(true));
    assert_eq!(
        config.effective()["riichi.ron_winning_pung_open"],
        ConfigValue::Bool(true)
    );
}

#[test]
fn yaochu_ron_winning_pung_uses_the_high_fu_bracket() {
    // 幺九暗刻 111p：明刻口径 4 符 / 暗刻口径 8 符。`123m789p111p44m55s` + `5s` 荣和。
    let tiles = parse_tiles("123m789p111p44m55s").unwrap();
    let args = WinningHandArgs::new(
        Box::leak(tiles.into_boxed_slice()),
        Box::leak(Vec::new().into_boxed_slice()),
        Tile::parse("5s").unwrap(),
        false,
    );

    let open = analyze_winning_hand_with_variant(
        &Variant::riichi(),
        &args.clone().with_options(options_with(true)),
    )
    .unwrap();
    // 20 底符 + 门清荣和 10 + 111p 门内暗刻 8 + 555s 荣和完成按明刻 2 = 40 符。
    assert_eq!(open.minipoints, Some(40));

    let concealed = analyze_winning_hand_with_variant(
        &Variant::riichi(),
        &args.with_options(options_with(false)),
    )
    .unwrap();
    // 111p 8 + 555s 改按暗刻 4 + 底符 20 + 门清荣和 10 = 42 → 50 符；暗刻数 2，三暗刻仍不成立。
    assert_eq!(concealed.minipoints, Some(50));
    assert!(!concealed.pattern_ids().contains(&"Sananko"));
}

#[test]
fn yaochu_winning_pung_uses_the_high_fu_bracket_for_the_completed_meld() {
    // 荣和完成的那副刻子本身是幺九：`123m789p222p44m11s` + `1s` 荣和，完成 111s。
    let tiles = parse_tiles("123m789p222p44m11s").unwrap();
    let args = WinningHandArgs::new(
        Box::leak(tiles.into_boxed_slice()),
        Box::leak(Vec::new().into_boxed_slice()),
        Tile::parse("1s").unwrap(),
        false,
    );

    let open = analyze_winning_hand_with_variant(
        &Variant::riichi(),
        &args.clone().with_options(options_with(true)),
    )
    .unwrap();
    // 20 + 门清荣和 10 + 222p 暗刻 4 + 111s 明刻 4 = 38 → 40 符。
    assert_eq!(open.minipoints, Some(40));

    let concealed = analyze_winning_hand_with_variant(
        &Variant::riichi(),
        &args.with_options(options_with(false)),
    )
    .unwrap();
    // 111s 改按暗刻 8：20 + 10 + 4 + 8 = 42 → 50 符。
    assert_eq!(concealed.minipoints, Some(50));
}
