use std::collections::BTreeMap;

use mahjong_core::Variant;
use mahjong_variants::{
    engine_available_for_analysis, ConfigErrorKind, ConfigValue, EngineConfig, McrConfig,
    RiichiConfig, RuleConfig, RuleConfigPatch, SichuanConfig, PRESET_NAMES,
};

fn int(v: i64) -> ConfigValue {
    ConfigValue::Int(v)
}

fn boolean(v: bool) -> ConfigValue {
    ConfigValue::Bool(v)
}

#[test]
fn schema_keys_are_unique_per_variant_and_typed() {
    for name in PRESET_NAMES {
        let config = RuleConfig::by_preset(name).expect("内置 preset 应可加载");
        let specs = config.specs();
        assert!(!specs.is_empty());
        let mut keys: Vec<&str> = specs.iter().map(|spec| spec.key).collect();
        let count = keys.len();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), count, "{name} 的配置 key 必须唯一");
        for spec in specs {
            let prefix_ok = spec.key.starts_with("structural.")
                || spec.key.starts_with("riichi.")
                || spec.key.starts_with("sichuan.")
                || spec.key.starts_with("mcr.");
            assert!(prefix_ok, "{} 的前缀不合法", spec.key);
            let default_matches = matches!(
                (&spec.kind, &spec.default),
                (mahjong_variants::OptionKind::Bool, ConfigValue::Bool(_))
                    | (
                        mahjong_variants::OptionKind::Int { .. },
                        ConfigValue::Int(_)
                    )
                    | (mahjong_variants::OptionKind::Enum(_), ConfigValue::Text(_))
            );
            assert!(default_matches, "{} 的默认值类型应与 schema 一致", spec.key);
        }
    }
}

#[test]
fn specs_are_scoped_to_variant() {
    let riichi = RuleConfig::by_preset("riichi-standard").unwrap();
    assert!(riichi
        .specs()
        .iter()
        .any(|s| s.key == "riichi.round_up_mangan"));
    assert!(!riichi.specs().iter().any(|s| s.key.starts_with("sichuan.")));

    let sichuan = RuleConfig::by_preset("sichuan-chengdu").unwrap();
    assert!(sichuan.specs().iter().any(|s| s.key == "sichuan.cap"));
    assert!(sichuan
        .specs()
        .iter()
        .any(|s| s.key == "sichuan.kong.direct"));
    assert!(!sichuan.specs().iter().any(|s| s.key.starts_with("riichi.")));
}

#[test]
fn preset_defaults_match_variant_structural_fields() {
    for name in PRESET_NAMES {
        let config = RuleConfig::by_preset(name).unwrap();
        let effective = config.effective();
        assert_eq!(
            effective["structural.min_fan"],
            int(i64::from(config.variant.min_fan))
        );
        assert_eq!(
            effective["structural.allows_chi"],
            boolean(config.variant.allows_chi)
        );
        assert_eq!(
            effective["structural.requires_lack_suit"],
            boolean(config.variant.requires_lack_suit)
        );
        assert_eq!(
            effective["structural.seven_pairs_allows_quad"],
            boolean(config.variant.seven_pairs_allows_quad)
        );
    }
    let mcr = RuleConfig::by_preset("mcr-official").unwrap();
    assert_eq!(mcr.effective()["structural.min_fan"], int(8));
}

#[test]
fn by_preset_is_case_insensitive_and_unknown_preset_fails() {
    let config = RuleConfig::by_preset("Riichi-Standard").unwrap();
    assert_eq!(config.id, "riichi-standard");
    assert_eq!(config.variant().name, "riichi");

    let error = RuleConfig::by_preset("unknown-local-rule").unwrap_err();
    assert_eq!(error.kind, ConfigErrorKind::UnknownPreset);
    assert!(error.key.contains("unknown-local-rule"));
    assert!(error.message.contains("unknown-local-rule"));
}

#[test]
fn patch_overrides_only_declared_keys() {
    let mut config = RuleConfig::by_preset("sichuan-chengdu").unwrap();
    let before = config.effective();
    config
        .apply(&RuleConfigPatch::overrides(&[("sichuan.cap", int(4))]))
        .unwrap();
    let after = config.effective();
    assert_eq!(after["sichuan.cap"], int(4));
    for (key, value) in &before {
        if key != "sichuan.cap" {
            assert_eq!(&after[key], value, "{key} 不应被修改");
        }
    }
    assert_eq!(config.id, "custom");
}

#[test]
fn unknown_key_fails_atomically() {
    let mut config = RuleConfig::by_preset("sichuan-chengdu").unwrap();
    let before = config.effective();
    let error = config
        .apply(&RuleConfigPatch::overrides(&[(
            "sichuan.unknown",
            boolean(true),
        )]))
        .unwrap_err();
    assert_eq!(error.kind, ConfigErrorKind::UnknownKey);
    assert!(error.message.contains("sichuan.unknown"));
    assert_eq!(config.effective(), before, "失败的补丁不得部分应用");
}

#[test]
fn out_of_range_and_type_mismatch_are_rejected() {
    let mut config = RuleConfig::by_preset("sichuan-chengdu").unwrap();
    let error = config
        .apply(&RuleConfigPatch::overrides(&[(
            "sichuan.fans.qing_yi_se",
            int(300),
        )]))
        .unwrap_err();
    assert_eq!(error.kind, ConfigErrorKind::OutOfRange);
    assert!(error.message.contains("sichuan.fans.qing_yi_se"));

    let error = config
        .apply(&RuleConfigPatch::overrides(&[("sichuan.base", int(0))]))
        .unwrap_err();
    assert_eq!(error.kind, ConfigErrorKind::OutOfRange);

    let error = config
        .apply(&RuleConfigPatch::overrides(&[(
            "sichuan.cap",
            boolean(true),
        )]))
        .unwrap_err();
    assert_eq!(error.kind, ConfigErrorKind::TypeMismatch);
}

#[test]
fn structural_whitelist_rejects_catalog_and_forms() {
    let mut config = RuleConfig::by_preset("riichi-standard").unwrap();
    for key in ["structural.catalog", "structural.forms"] {
        let error = config
            .apply(&RuleConfigPatch::overrides(&[(key, int(1))]))
            .unwrap_err();
        assert_eq!(error.kind, ConfigErrorKind::UnknownKey, "{key}");
    }
    // 牌集、手牌张数、和牌形态、副露上限不受任何结构覆盖影响。
    config
        .apply(&RuleConfigPatch::overrides(&[
            ("structural.min_fan", int(2)),
            ("structural.allows_chi", boolean(false)),
            ("structural.seven_pairs_allows_quad", boolean(true)),
        ]))
        .unwrap();
    assert_eq!(config.variant().catalog.len(), 34);
    assert_eq!(config.variant().hand_size, 14);
    assert_eq!(config.variant().max_melds, 4);
    assert_eq!(config.variant().forms.len(), 3);
    assert_eq!(config.variant().min_fan, 2);
    assert!(!config.variant().allows_chi);
    assert!(config.variant().seven_pairs_allows_quad);
}

#[test]
fn requires_lack_suit_needs_support() {
    let mut config = RuleConfig::by_preset("riichi-standard").unwrap();
    let error = config
        .apply(&RuleConfigPatch::overrides(&[(
            "structural.requires_lack_suit",
            boolean(true),
        )]))
        .unwrap_err();
    assert_eq!(error.kind, ConfigErrorKind::IncompatibleVariant);
    assert!(error.message.contains("structural.requires_lack_suit"));
}

#[test]
fn mcr_unsupported_options_are_rejected() {
    let mut config = RuleConfig::by_preset("mcr-official").unwrap();
    assert_eq!(config.effective()["structural.min_fan"], int(8));
    for (key, value) in [
        ("mcr.flower_value", int(2)),
        ("mcr.no_fan_hand_value", int(4)),
        ("mcr.one_open_one_concealed_kong_five_fan", boolean(true)),
    ] {
        let error = config
            .apply(&RuleConfigPatch::overrides(&[(key, value.clone())]))
            .unwrap_err();
        assert_eq!(error.kind, ConfigErrorKind::UnsupportedOption, "{key}");
        assert!(error.message.contains(key));
    }
    // 不可用选项在 schema 中标记为不可用。
    for key in [
        "mcr.flower_value",
        "mcr.no_fan_hand_value",
        "mcr.one_open_one_concealed_kong_five_fan",
    ] {
        let spec = config.specs().iter().find(|s| s.key == key).unwrap();
        assert!(!spec.available, "{key} 应标记不可用");
    }
    assert!(
        config
            .specs()
            .iter()
            .find(|s| s.key == "structural.min_fan")
            .unwrap()
            .available
    );
}

#[test]
fn mcr_min_fan_maps_to_engine() {
    let mut config = RuleConfig::by_preset("mcr-official").unwrap();
    config
        .apply(&RuleConfigPatch::overrides(&[(
            "structural.min_fan",
            int(6),
        )]))
        .unwrap();
    let engine = config.mcr_engine().unwrap();
    assert_eq!(engine.minimum_fan, 6);
    assert_eq!(config.variant().min_fan, 6);
}

#[test]
fn effective_is_deterministic_sorted_and_rebuildable() {
    let mut config = RuleConfig::by_preset("sichuan-chengdu").unwrap();
    config
        .apply(&RuleConfigPatch::overrides(&[
            ("sichuan.cap", int(4)),
            ("sichuan.fans.qing_yi_se", int(6)),
            ("structural.min_fan", int(1)),
        ]))
        .unwrap();

    let first = config.effective();
    let second = config.effective();
    assert_eq!(first, second, "两次 effective 必须完全一致");
    let keys: Vec<&String> = first.keys().collect();
    let mut sorted = keys.clone();
    sorted.sort();
    assert_eq!(keys, sorted, "effective 必须按 key 排序");

    // 用 effective 重建同变种配置，结果逐项相等。
    let mut rebuilt = RuleConfig::by_preset("sichuan-chengdu").unwrap();
    let patch = RuleConfigPatch {
        preset: None,
        overrides: first.clone(),
    };
    rebuilt.apply(&patch).unwrap();
    assert_eq!(rebuilt.effective(), first);
    assert_eq!(rebuilt.variant().catalog.len(), 27, "重建不得改变牌集");
}

#[test]
fn patch_preset_must_match_variant_family() {
    let mut config = RuleConfig::by_preset("riichi-standard").unwrap();
    let error = config
        .apply(&RuleConfigPatch {
            preset: Some("sichuan-chengdu".to_owned()),
            overrides: BTreeMap::new(),
        })
        .unwrap_err();
    assert_eq!(error.kind, ConfigErrorKind::IncompatibleVariant);

    config
        .apply(&RuleConfigPatch {
            preset: Some("riichi-standard".to_owned()),
            overrides: RuleConfigPatch::overrides(&[("riichi.round_up_mangan", boolean(true))])
                .overrides,
        })
        .unwrap();
    assert_eq!(config.id, "custom");
    assert!(config
        .effective()
        .get("riichi.round_up_mangan")
        .eq(&Some(&boolean(true))));
}

#[test]
fn validate_rejects_mismatched_engine_family() {
    let config = RuleConfig {
        id: "custom".to_owned(),
        variant: Variant::sichuan(),
        engine: EngineConfig::Riichi(RiichiConfig::default()),
    };
    let error = config.validate().unwrap_err();
    assert_eq!(error.kind, ConfigErrorKind::IncompatibleVariant);

    let ok = RuleConfig {
        id: "custom".to_owned(),
        variant: Variant::sichuan(),
        engine: EngineConfig::Sichuan(SichuanConfig::default()),
    };
    assert!(ok.validate().is_ok());
    let _mcr = EngineConfig::Mcr(McrConfig::default());
}

#[test]
fn engine_available_marks_mcr_unavailable() {
    assert!(engine_available_for_analysis("riichi"));
    assert!(engine_available_for_analysis("sichuan"));
    assert!(!engine_available_for_analysis("mcr"));
}
