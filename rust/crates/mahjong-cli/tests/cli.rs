use std::process::{Command, Output};

use serde_json::Value;

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mahjong"))
        .args(args)
        .output()
        .expect("CLI 应可启动")
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout 应为 UTF-8")
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr 应为 UTF-8")
}

fn json(output: &Output) -> Value {
    serde_json::from_str(stdout(output).trim()).expect("stdout 应为单个 JSON 对象")
}

#[test]
fn hand_efficiency_text_reports_number_and_advance() {
    let output = run(&["hand-efficiency", "113579m2246p579s", "--lang", "zh"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains("规则: riichi"), "{text}");
    assert!(text.contains("3向听"), "{text}");
    assert!(text.contains("进张"), "{text}");
    assert!(text.contains("1m2m4m6m8m2p3p5p6s8s"), "{text}");
}

#[test]
fn hand_efficiency_json_has_stable_fields() {
    let output = run(&["hand-efficiency", "113579m2246p579s", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["ok"], true);
    assert_eq!(value["command"], "hand-efficiency");
    assert_eq!(value["variant"], "riichi");
    assert_eq!(value["data"]["distance"], 3);
    assert!(value["data"]["advance"]
        .as_array()
        .expect("advance 应为数组")
        .contains(&Value::String("1m".to_owned())));
}

#[test]
fn sichuan_hand_efficiency_enumerates_missing_lack_suit() {
    let output = run(&[
        "hand-efficiency",
        "123m456m789p11s22p",
        "--variant",
        "sichuan",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["data"]["lack_suit_source"], "enumerated");
    let suit = value["data"]["lack_suit"]
        .as_str()
        .expect("lack_suit 应为字符串")
        .to_owned();
    assert!(matches!(suit.as_str(), "m" | "p" | "s"), "{suit}");
}

#[test]
fn sichuan_excludes_lack_suit_from_advance() {
    let output = run(&[
        "hand-efficiency",
        "123m456m789p11s22p",
        "--variant",
        "sichuan",
        "--lack-suit",
        "s",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["variant"], "sichuan");
    assert_eq!(value["data"]["dead_tiles"], 2);
    let advance = value["data"]["advance"]
        .as_array()
        .expect("advance 应为数组");
    assert!(!advance.is_empty());
    assert!(
        advance
            .iter()
            .all(|tile| !tile.as_str().unwrap_or_default().ends_with('s')),
        "缺门花色不应出现在进张：{advance:?}"
    );
}

#[test]
fn winning_hand_text_reports_patterns_and_points() {
    let output = run(&[
        "winning-hand",
        "123m456p789s111z22z",
        "--winning-tile",
        "1z",
        "--self-draw",
        "--round-wind",
        "E",
        "--seat-wind",
        "E",
        "--lang",
        "zh",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains("和牌张: 1z"), "{text}");
    assert!(text.contains("番种:"), "{text}");
    assert!(text.contains("番数:"), "{text}");
    assert!(text.contains("符数:"), "{text}");
    assert!(text.contains("亲家自摸:"), "{text}");
    assert!(text.contains("子家自摸:"), "{text}");
}

#[test]
fn winning_hand_sichuan_accepts_missing_lack_suit() {
    // 定缺可省略：缺省时枚举三门。
    let output = run(&[
        "winning-hand",
        "123m456m789m123p11p",
        "--winning-tile",
        "1p",
        "--variant",
        "sichuan",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["data"]["inputs"]["lack_suit"], "s");
    assert_eq!(value["data"]["inputs"]["lack_suit_source"], "enumerated");
}

#[test]
fn score_rejects_mcr_variant() {
    let output = run(&["score", "8", "30", "--variant", "mcr"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("MCR"), "{}", stderr(&output));
}

#[test]
fn mcr_winning_hand_text_reports_fan_without_minipoints() {
    let output = run(&[
        "winning-hand",
        "555z666z777z123m11p",
        "--winning-tile",
        "1p",
        "--variant",
        "mcr",
        "--self-draw",
        "--lang",
        "zh",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains("规则: mcr"), "{text}");
    assert!(text.contains("大三元"), "{text}");
    assert!(text.contains("番数:"), "{text}");
    assert!(text.contains("计入起和番:"), "{text}");
    assert!(text.contains("起和线: 8 (已达起和)"), "{text}");
    assert!(!text.contains("符数"), "{text}");
    assert!(!text.contains("点"), "{text}");
}

#[test]
fn mcr_winning_hand_json_has_engine_and_minimum_fan_fields() {
    let output = run(&[
        "winning-hand",
        "555z666z777z123m11p",
        "--winning-tile",
        "1p",
        "--variant",
        "mcr",
        "--self-draw",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["variant"], "mcr");
    let data = &value["data"];
    assert_eq!(data["engine"], "mcr");
    assert_eq!(data["minimum_fan"], 8);
    assert_eq!(data["minimum_fan_met"], true);
    assert_eq!(data["counted_fan"], data["fan"]);
    assert!(data["minipoints"].is_null());
    assert!(data["points"].is_null());
    let patterns = data["patterns"].as_array().expect("patterns 应为数组");
    assert!(patterns
        .iter()
        .any(|pattern| pattern["name"] == "大三元" && pattern["count"] == 1));
}

#[test]
fn mcr_below_minimum_fan_exits_zero_with_flag_false() {
    let output = run(&[
        "winning-hand",
        "123m234m567p789s11z",
        "--winning-tile",
        "1z",
        "--variant",
        "mcr",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["ok"], true);
    let data = &value["data"];
    assert_eq!(data["engine"], "mcr");
    assert_eq!(data["minimum_fan"], 8);
    assert_eq!(data["minimum_fan_met"], false);
    assert_eq!(data["counted_fan"], 3);
    // 低于起和仍保留番种明细。
    assert!(!data["patterns"].as_array().unwrap().is_empty());

    let output = run(&[
        "winning-hand",
        "123m234m567p789s11z",
        "--winning-tile",
        "1z",
        "--variant",
        "mcr",
        "--lang",
        "zh",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("起和线: 8 (未达起和，不能和牌)"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn mcr_flowers_are_listed_and_add_fan_but_not_counted() {
    let base = run(&[
        "winning-hand",
        "147m258p369s234m55m",
        "--winning-tile",
        "5m",
        "--variant",
        "mcr",
        "--json",
    ]);
    assert!(base.status.success(), "{}", stderr(&base));
    let with_flowers = run(&[
        "winning-hand",
        "147m258p369s234m55m1f2f",
        "--winning-tile",
        "5m",
        "--variant",
        "mcr",
        "--json",
    ]);
    assert!(with_flowers.status.success(), "{}", stderr(&with_flowers));
    let base = json(&base);
    let with_flowers = json(&with_flowers);
    assert_eq!(
        with_flowers["data"]["flowers"],
        serde_json::json!(["1f", "2f"])
    );
    // 每张花牌 1 番，计入总番但不计入起和番。
    assert_eq!(
        with_flowers["data"]["fan"].as_u64().unwrap(),
        base["data"]["fan"].as_u64().unwrap() + 2
    );
    assert_eq!(
        with_flowers["data"]["counted_fan"],
        base["data"]["counted_fan"]
    );
    let flower_hits = with_flowers["data"]["patterns"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|pattern| pattern["id"] == "Flower")
        .count();
    assert_eq!(flower_hits, 1);
    let flower = with_flowers["data"]["patterns"]
        .as_array()
        .unwrap()
        .iter()
        .find(|pattern| pattern["id"] == "Flower")
        .unwrap();
    assert_eq!(flower["count"], 2);
    assert_eq!(flower["fan"], 2);
}

#[test]
fn mcr_rejects_bonus_tiles_flower_winning_tile_and_riichi_flags() {
    let output = run(&[
        "winning-hand",
        "555z666z777z123m11p",
        "--winning-tile",
        "1p",
        "--variant",
        "mcr",
        "--bonus-tiles",
        "2",
    ]);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("--bonus-tiles"),
        "{}",
        stderr(&output)
    );

    let output = run(&[
        "winning-hand",
        "555z666z777z123m11p1f",
        "--winning-tile",
        "1f",
        "--variant",
        "mcr",
    ]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("花牌"), "{}", stderr(&output));

    let output = run(&[
        "winning-hand",
        "555z666z777z123m11p",
        "--winning-tile",
        "1p",
        "--variant",
        "mcr",
        "--riichi",
    ]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("额外役种"), "{}", stderr(&output));
}

#[test]
fn score_text_and_json_match_fan_minipoints_table() {
    let output = run(&["score", "2", "30", "--lang", "zh"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains("亲家荣和: 2900点"), "{text}");
    assert!(text.contains("子家荣和: 2000点"), "{text}");

    let output = run(&["score", "2", "30", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["data"]["fan"], 2);
    assert_eq!(value["data"]["minipoints"], 30);
    assert_eq!(value["data"]["points"]["dealer_discard_win"], 2900);
    assert_eq!(value["data"]["points"]["child_discard_win"], 2000);
}

#[test]
fn meld_efficiency_text_and_no_chow() {
    let output = run(&["meld-efficiency", "3467m119p", "5m", "--lang", "zh"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains("机会牌: 5m"), "{text}");
    assert!(text.contains("Pass: 1向听"), "{text}");
    assert!(text.contains("吃:"), "{text}");

    let output = run(&[
        "meld-efficiency",
        "3467m119p",
        "5m",
        "--no-chow",
        "--lang",
        "zh",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(!stdout(&output).contains("吃:"));
}

#[test]
fn unknown_command_exits_two_without_result() {
    let output = run(&["unknown", "123m"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stdout(&output).trim().is_empty());
    assert!(!stderr(&output).is_empty());
}

#[test]
fn json_error_is_single_object_and_usage_kind() {
    let output = run(&["hand-efficiency", "123m", "--json"]);
    assert_eq!(output.status.code(), Some(2));
    let value = json(&output);
    assert_eq!(value["ok"], false);
    assert_eq!(value["error"]["kind"], "usage");
    assert!(!value["error"]["message"]
        .as_str()
        .unwrap_or_default()
        .is_empty());
}

#[test]
fn language_detection_uses_lang_env() {
    let output = Command::new(env!("CARGO_BIN_EXE_mahjong"))
        .args(["hand-efficiency", "113579m2246p579s"])
        .env("LANG", "ja_JP.UTF-8")
        .env_remove("LC_ALL")
        .output()
        .expect("CLI 应可启动");
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("3向聴"), "{}", stdout(&output));
}

#[test]
fn hand_efficiency_supports_mcr_variant() {
    let output = run(&[
        "hand-efficiency",
        "113579m2246p579s",
        "--variant",
        "mcr",
        "--lang",
        "en",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains("Variant: mcr"), "{text}");
    assert!(text.contains("shanten"), "{text}");
}

#[test]
fn unknown_variant_is_usage_error() {
    let output = run(&[
        "hand-efficiency",
        "113579m2246p579s",
        "--variant",
        "unknown",
    ]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("unknown"), "{}", stderr(&output));
}

#[test]
fn lack_suit_is_rejected_outside_sichuan() {
    let output = run(&[
        "hand-efficiency",
        "113579m2246p579s",
        "--variant",
        "riichi",
        "--lack-suit",
        "s",
    ]);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("--lack-suit"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn winning_hand_json_has_scores_and_points() {
    let output = run(&[
        "winning-hand",
        "123m456p789s111z22z",
        "--winning-tile",
        "1z",
        "--self-draw",
        "--round-wind",
        "E",
        "--seat-wind",
        "E",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["command"], "winning-hand");
    assert_eq!(value["data"]["winning_tile"], "1z");
    assert_eq!(value["data"]["self_draw"], true);
    assert!(value["data"]["fan"].as_u64().unwrap_or(0) >= 2);
    assert!(
        value["data"]["points"]["dealer_self_draw_each"]
            .as_u64()
            .unwrap_or(0)
            > 0
    );
}

#[test]
fn score_dealer_self_draw_only_prints_dealer_tier() {
    let output = run(&[
        "score",
        "2",
        "30",
        "--self-draw",
        "--dealer",
        "--lang",
        "zh",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains("亲家自摸: 1000点"), "{text}");
    assert!(!text.contains("子家自摸"), "{text}");
}

#[test]
fn meld_efficiency_json_reports_can_discard_win() {
    let output = run(&["meld-efficiency", "1112345678999m", "9m", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["data"]["can_discard_win"], true);
    assert_eq!(value["data"]["distance"], -1);
}

#[test]
fn thirteen_tile_winning_hand_requires_winning_tile() {
    let output = run(&["winning-hand", "123m456p789s11z22z"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("--winning-tile"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn shanten_alias_maps_to_canonical_command() {
    let output = run(&["shanten", "113579m2246p579s", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["command"], "hand-efficiency");
}

#[test]
fn tsumo_and_dora_aliases_map_to_canonical_options() {
    let output = run(&[
        "winning-hand",
        "123m456p789s111z22z",
        "--winning-tile",
        "1z",
        "--tsumo",
        "--dora",
        "2",
        "--round-wind",
        "E",
        "--seat-wind",
        "E",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["data"]["self_draw"], true);
}

#[test]
fn ron_alias_maps_to_discard_win() {
    let output = run(&[
        "winning-hand",
        "123m456p789s111z22z",
        "--winning-tile",
        "1z",
        "--ron",
        "--round-wind",
        "E",
        "--seat-wind",
        "E",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["data"]["self_draw"], false);
}

#[test]
fn app_invisible_old_commands_are_not_aliases() {
    let output = run(&["hora", "123m456p789s1122z"]);
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn aliases_are_hidden_from_help() {
    let output = run(&["--help"]);
    assert!(output.status.success());
    assert!(!stdout(&output).contains("shanten"), "{}", stdout(&output));

    let output = run(&["winning-hand", "--help"]);
    assert!(output.status.success());
    let text = stdout(&output);
    // 别名必须整体不出现在帮助中；按词元精确匹配，避免误伤 --ron-winning-pung-concealed 等正式参数。
    let tokens: Vec<&str> = text.split_whitespace().collect();
    assert!(!tokens.contains(&"--tsumo"), "{text}");
    assert!(!tokens.contains(&"--ron"), "{text}");
    assert!(!tokens.contains(&"--dora"), "{text}");
}

#[test]
fn winning_hand_accepts_extra_yaku_flags() {
    let base = run(&[
        "winning-hand",
        "123m456p789s111z22z",
        "--winning-tile",
        "1z",
        "--self-draw",
        "--round-wind",
        "E",
        "--seat-wind",
        "E",
        "--json",
    ]);
    assert!(base.status.success(), "{}", stderr(&base));
    let base = json(&base);

    let output = run(&[
        "winning-hand",
        "123m456p789s111z22z",
        "--winning-tile",
        "1z",
        "--self-draw",
        "--round-wind",
        "E",
        "--seat-wind",
        "E",
        "--riichi",
        "--ippatsu",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    let ids: Vec<&str> = value["data"]["patterns"]
        .as_array()
        .expect("patterns 应为数组")
        .iter()
        .filter_map(|pattern| pattern["id"].as_str())
        .collect();
    assert!(ids.contains(&"Richi"), "{ids:?}");
    assert!(ids.contains(&"Ippatsu"), "{ids:?}");
    assert_eq!(
        value["data"]["fan"].as_u64().unwrap_or(0),
        base["data"]["fan"].as_u64().unwrap_or(0) + 2
    );
}

#[test]
fn winning_hand_rejects_no_yaku_by_default() {
    let args = [
        "winning-hand",
        "12323467m11z5m",
        "--melds",
        "789p",
        "--winning-tile",
        "5m",
        "--self-draw",
        "--json",
    ];
    let output = run(&args);
    assert_eq!(output.status.code(), Some(2));
    let value = json(&output);
    assert_eq!(value["ok"], false);
    assert_eq!(value["error"]["kind"], "usage");
    assert!(value.get("data").is_none(), "{value}");

    let mut allowed = args.to_vec();
    allowed.insert(allowed.len() - 1, "--allow-no-yaku");
    let output = run(&allowed);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["data"]["fan"], 0);
    assert_eq!(value["data"]["points"]["dealer_discard_win"], 0);

    // 宝牌和青天井可以增加 fan，但不会让无役手牌通过默认门禁。
    for extra in [
        vec!["--bonus-tiles", "3"],
        vec!["--bonus-tiles", "3", "--unlimited-points"],
    ] {
        let mut command = args.to_vec();
        command.splice(command.len() - 1..command.len() - 1, extra.iter().copied());
        let output = run(&command);
        assert_eq!(output.status.code(), Some(2), "{extra:?}");
        assert_eq!(json(&output)["error"]["kind"], "usage", "{extra:?}");
    }
}

#[test]
fn winning_hand_real_yakuman_ignores_counted_limit_flag() {
    let output = run(&[
        "winning-hand",
        "19m19s19p12345677z",
        "--winning-tile",
        "1z",
        "--no-counted-limit",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["data"]["patterns"][0]["id"], "Kokushi");
    assert_eq!(value["data"]["points"]["dealer_discard_win"], 48000);
    assert_eq!(value["data"]["points"]["child_discard_win"], 32000);
}

#[test]
fn score_accepts_point_options() {
    let output = run(&["score", "3", "60", "--round-up-mangan", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["data"]["points"]["dealer_discard_win"], 12000);
    assert_eq!(value["data"]["points"]["child_discard_win"], 8000);

    let output = run(&["score", "18", "30", "--no-counted-limit", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["data"]["points"]["dealer_discard_win"], 36000);
    assert_eq!(value["data"]["points"]["child_discard_win"], 24000);

    let output = run(&["score", "5", "30", "--unlimited-points", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["data"]["points"]["dealer_discard_win"], 23100);
}

#[test]
fn conflicting_extra_yaku_flags_exit_two() {
    for args in [
        vec!["--riichi", "--double-riichi"],
        vec!["--tenhou", "--chiihou"],
        vec!["--tenhou", "--riichi"],
        vec!["--ippatsu"],
        vec!["--rinshan", "--chankan"],
        vec!["--haitei", "--houtei"],
    ] {
        let mut command = vec![
            "winning-hand",
            "123m456p789s111z22z",
            "--winning-tile",
            "1z",
            "--json",
        ];
        command.extend(args.iter().copied());
        let output = run(&command);
        assert_eq!(output.status.code(), Some(2), "参数 {args:?}");
        let value = json(&output);
        assert_eq!(value["error"]["kind"], "usage");
        assert!(value.get("data").is_none(), "{value}");
    }
}

#[test]
fn riichi_is_rejected_with_open_melds() {
    let output = run(&[
        "winning-hand",
        "12323467m11z5m",
        "--melds",
        "789p",
        "--winning-tile",
        "5m",
        "--self-draw",
        "--riichi",
        "--json",
    ]);
    assert_eq!(output.status.code(), Some(2));
    let value = json(&output);
    assert_eq!(value["error"]["kind"], "usage");
    assert!(
        value["error"]["message"]
            .as_str()
            .unwrap_or_default()
            .contains("明副露"),
        "{value}"
    );
}

#[test]
fn score_text_uses_requested_language() {
    let output = run(&["score", "2", "30", "--lang", "en"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("Parent Ron: 2900"),
        "{}",
        stdout(&output)
    );

    let output = run(&["score", "2", "30", "--lang", "ja"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("親のロン: 2900点"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn meld_whitespace_and_red_five_are_accepted() {
    let output = run(&[
        "hand-efficiency",
        "123m456p7s",
        "--melds",
        "123m, 456p",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));

    let output = run(&["hand-efficiency", "123m406p789s11z22z", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["ok"], true);
}

#[test]
fn meld_parser_accepts_empty_single_and_multiple_forms() {
    let output = run(&[
        "hand-efficiency",
        "123m456p789s1122z",
        "--melds",
        "",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));

    let output = run(&[
        "hand-efficiency",
        "123m456p789s1z",
        "--melds",
        "123m",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));

    let output = run(&[
        "hand-efficiency",
        "12m4p7s",
        "--melds",
        "123m, 456p , 789s",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
}

#[test]
fn strict_tile_parser_rejects_old_permissive_inputs() {
    for input in ["", "mpsz", "123456"] {
        let output = run(&["hand-efficiency", input]);
        assert_eq!(output.status.code(), Some(2), "输入 {input:?}");
        assert!(!stderr(&output).is_empty(), "输入 {input:?}");
    }
}

#[test]
fn extra_yaku_flags_map_to_extra_patterns() {
    let cases: &[(&[&str], &str, bool)] = &[
        (&["--tenhou"], "Tenhou", true),
        (&["--chiihou"], "Chihou", true),
        (&["--double-riichi", "--ippatsu"], "WRichi", true),
        (&["--rinshan"], "Rinshan", true),
        (&["--haitei"], "Haitei", true),
        (&["--chankan"], "Chankan", false),
        (&["--houtei"], "Houtei", false),
    ];
    for (flags, expected, self_draw) in cases {
        let mut command = vec![
            "winning-hand",
            "123m456p789s111z22z",
            "--winning-tile",
            "1z",
            "--round-wind",
            "E",
            "--seat-wind",
            "E",
            "--json",
        ];
        if *self_draw {
            command.push("--self-draw");
        }
        command.extend(flags.iter().copied());
        let output = run(&command);
        assert!(output.status.success(), "{flags:?}: {}", stderr(&output));
        let value = json(&output);
        let ids: Vec<&str> = value["data"]["patterns"]
            .as_array()
            .expect("patterns 应为数组")
            .iter()
            .filter_map(|pattern| pattern["id"].as_str())
            .collect();
        assert!(ids.contains(expected), "{flags:?}: {ids:?}");
    }
}

#[test]
fn rule_option_flags_map_to_library_options() {
    let no_kuitan = [
        "winning-hand",
        "2233p",
        "--melds",
        "234s,456s,567s",
        "--winning-tile",
        "3p",
        "--self-draw",
        "--allow-no-yaku",
        "--json",
    ];
    for flag in ["--no-kuitan", "--no-open-all-simples"] {
        let mut command = no_kuitan.to_vec();
        command.insert(command.len() - 1, flag);
        let output = run(&command);
        assert!(output.status.success(), "{flag}: {}", stderr(&output));
        assert_eq!(json(&output)["data"]["fan"], 0, "{flag}");
    }

    let base = [
        "winning-hand",
        "111456p123456s11z",
        "--winning-tile",
        "1s",
        "--round-wind",
        "E",
        "--seat-wind",
        "E",
        "--allow-no-yaku",
        "--json",
    ];
    let output = run(&base);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(json(&output)["data"]["minipoints"], 50);

    let mut two_fu = base.to_vec();
    two_fu.insert(two_fu.len() - 1, "--double-wind-pair-two-fu");
    let output = run(&two_fu);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(json(&output)["data"]["minipoints"], 40);

    let output = run(&[
        "winning-hand",
        "11122233344455z",
        "--winning-tile",
        "5z",
        "--self-draw",
        "--no-multiple-limits",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(json(&output)["data"]["fan"], 39);

    let output = run(&[
        "winning-hand",
        "11122233344455z",
        "--winning-tile",
        "5z",
        "--self-draw",
        "--no-compound-limits",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(json(&output)["data"]["fan"], 26);
}

#[test]
fn extra_yaku_flags_reject_wrong_win_type() {
    let cases: &[(&[&str], bool)] = &[
        (&["--rinshan"], false),
        (&["--haitei"], false),
        (&["--tenhou"], false),
        (&["--chiihou"], false),
        (&["--chankan"], true),
        (&["--houtei"], true),
    ];
    for (flags, self_draw) in cases {
        let mut command = vec![
            "winning-hand",
            "123m456p789s111z22z",
            "--winning-tile",
            "1z",
            "--json",
        ];
        if *self_draw {
            command.push("--self-draw");
        }
        command.extend(flags.iter().copied());
        let output = run(&command);
        assert_eq!(output.status.code(), Some(2), "{flags:?}");
        let value = json(&output);
        assert_eq!(value["error"]["kind"], "usage");
        assert!(
            value["error"]["message"]
                .as_str()
                .unwrap_or_default()
                .contains("参数冲突"),
            "{flags:?}: {value}"
        );
    }
}

fn write_rules_file(name: &str, content: &str) -> String {
    let path =
        std::env::temp_dir().join(format!("mahjong-test-{}-{name}.json", std::process::id()));
    std::fs::write(&path, content).expect("临时规则配置文件应可写");
    path.to_string_lossy().into_owned()
}

#[test]
fn rules_command_lists_presets_and_riichi_schema() {
    let output = run(&["rules", "--variant", "riichi", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["command"], "rules");
    assert_eq!(value["variant"], "riichi");
    let presets = value["data"]["presets"]
        .as_array()
        .expect("presets 应为数组");
    assert!(presets.contains(&Value::String("riichi-standard".to_owned())));
    assert!(presets.contains(&Value::String("sichuan-chengdu".to_owned())));
    assert!(presets.contains(&Value::String("mcr-official".to_owned())));
    assert_eq!(value["data"]["engine_available"], true);
    let options = value["data"]["options"]
        .as_array()
        .expect("options 应为数组");
    let round_up = options
        .iter()
        .find(|option| option["key"] == "riichi.round_up_mangan")
        .expect("options 应含 riichi.round_up_mangan");
    assert_eq!(round_up["kind"], "bool");
    assert_eq!(round_up["default"], false);
    assert_eq!(round_up["available"], true);
    // rules 不执行分析。
    assert!(value["data"].get("distance").is_none());
}

#[test]
fn rules_command_marks_mcr_schema_availability() {
    let output = run(&["rules", "--variant", "mcr", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["data"]["engine_available"], true);
    let options = value["data"]["options"]
        .as_array()
        .expect("options 应为数组");
    let min_fan = options
        .iter()
        .find(|option| option["key"] == "structural.min_fan")
        .expect("options 应含 structural.min_fan");
    assert_eq!(min_fan["default"], 8);
    assert_eq!(min_fan["available"], true);
    for key in [
        "mcr.flower_value",
        "mcr.no_fan_hand_value",
        "mcr.one_open_one_concealed_kong_five_fan",
    ] {
        let option = options
            .iter()
            .find(|option| option["key"] == key)
            .unwrap_or_else(|| panic!("options 应含 {key}"));
        assert_eq!(option["available"], true, "{key} 应标记可用");
    }
}

#[test]
fn rules_command_text_output_is_rendered() {
    let output = run(&["rules", "--variant", "sichuan", "--lang", "zh"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains("预设"), "{text}");
    assert!(text.contains("sichuan.cap"), "{text}");
    assert!(text.contains("选项"), "{text}");
}

#[test]
fn analysis_accepts_rule_preset_and_echoes_it() {
    let output = run(&[
        "hand-efficiency",
        "123m456m789p11s22p",
        "--variant",
        "sichuan",
        "--lack-suit",
        "s",
        "--rule-preset",
        "sichuan-chengdu",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["data"]["distance"], 2);
    assert_eq!(value["rule_config"]["preset"], "sichuan-chengdu");
    assert_eq!(value["rule_config"]["id"], "sichuan-chengdu");
    assert_eq!(
        value["rule_config"]["overrides"].as_array().unwrap().len(),
        0
    );
}

#[test]
fn rule_preset_must_match_variant() {
    let output = run(&[
        "hand-efficiency",
        "113579m2246p579s",
        "--variant",
        "riichi",
        "--rule-preset",
        "sichuan-chengdu",
        "--json",
    ]);
    assert_eq!(output.status.code(), Some(2));
    let value = json(&output);
    assert_eq!(value["error"]["kind"], "usage");
    assert!(
        value["error"]["message"]
            .as_str()
            .unwrap()
            .contains("不匹配"),
        "{value}"
    );
    assert!(value.get("data").is_none());
}

#[test]
fn rules_file_overrides_take_effect_and_are_echoed() {
    let path = write_rules_file(
        "sichuan-cap",
        r#"{"version": 1, "preset": "sichuan-chengdu", "overrides": {"sichuan.cap": 4}}"#,
    );
    let output = run(&[
        "hand-efficiency",
        "123m456m789p11s22p",
        "--variant",
        "sichuan",
        "--lack-suit",
        "s",
        "--rules",
        &path,
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["rule_config"]["preset"], "sichuan-chengdu");
    assert_eq!(value["rule_config"]["id"], "custom");
    let overrides = value["rule_config"]["overrides"].as_array().unwrap();
    assert!(overrides.contains(&Value::String("sichuan.cap".to_owned())));
}

#[test]
fn rules_file_version_and_unknown_fields_are_rejected() {
    let bad_version = write_rules_file("v2", r#"{"version": 2}"#);
    let output = run(&["score", "3", "60", "--rules", &bad_version, "--json"]);
    assert_eq!(output.status.code(), Some(2));
    let value = json(&output);
    assert!(
        value["error"]["message"]
            .as_str()
            .unwrap()
            .contains("只支持版本 1"),
        "{value}"
    );
    assert!(stdout(&output).contains("\"ok\":false"));

    let unknown_field = write_rules_file("unknown-field", r#"{"version": 1, "extra": 1}"#);
    let output = run(&["score", "3", "60", "--rules", &unknown_field, "--json"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(json(&output)["error"]["message"]
        .as_str()
        .unwrap()
        .contains("extra"));

    let missing_version = write_rules_file("no-version", r#"{"overrides": {}}"#);
    let output = run(&["score", "3", "60", "--rules", &missing_version, "--json"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(json(&output)["error"]["message"]
        .as_str()
        .unwrap()
        .contains("version"));
}

#[test]
fn rules_file_unknown_key_rejected_and_mcr_override_echoed() {
    let unknown_key = write_rules_file(
        "unknown-key",
        r#"{"version": 1, "overrides": {"riichi.unknown": true}}"#,
    );
    let output = run(&[
        "winning-hand",
        "123m456p789s111z22z",
        "--winning-tile",
        "1z",
        "--rules",
        &unknown_key,
        "--json",
    ]);
    assert_eq!(output.status.code(), Some(2));
    let value = json(&output);
    assert_eq!(value["error"]["kind"], "usage");
    assert!(
        value["error"]["message"]
            .as_str()
            .unwrap()
            .contains("riichi.unknown"),
        "{value}"
    );
    assert!(value.get("data").is_none());

    // mcr.* 选项已接线：覆盖成功并回显，不再返回 UnsupportedOption。
    let mcr_flower = write_rules_file(
        "mcr-flower",
        r#"{"version": 1, "overrides": {"mcr.flower_value": 2}}"#,
    );
    let output = run(&[
        "hand-efficiency",
        "113579m2246p579s",
        "--variant",
        "mcr",
        "--rules",
        &mcr_flower,
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["rule_config"]["id"], "custom");
    assert!(value["rule_config"]["overrides"]
        .as_array()
        .unwrap()
        .contains(&Value::String("mcr.flower_value".to_owned())));
}

#[test]
fn rules_file_override_changes_winning_hand_and_score() {
    let path = write_rules_file(
        "round-up",
        r#"{"version": 1, "overrides": {"riichi.round_up_mangan": true}}"#,
    );
    // score：3 番 60 符按切上满贯计。
    let output = run(&["score", "3", "60", "--rules", &path, "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["data"]["points"]["dealer_discard_win"], 12000);
    assert_eq!(value["rule_config"]["id"], "custom");

    // CLI 显式参数优先于文件值。
    let path_false = write_rules_file(
        "round-up-false",
        r#"{"version": 1, "overrides": {"riichi.round_up_mangan": false}}"#,
    );
    let output = run(&["score", "3", "60", "--rules", &path_false, "--json"]);
    assert_eq!(json(&output)["data"]["points"]["dealer_discard_win"], 11600);
    let output = run(&[
        "score",
        "3",
        "60",
        "--rules",
        &path_false,
        "--round-up-mangan",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(json(&output)["data"]["points"]["dealer_discard_win"], 12000);
}

#[test]
fn winning_hand_accepts_rule_preset_and_keeps_legacy_output() {
    let base = run(&[
        "winning-hand",
        "123m456p789s111z22z",
        "--winning-tile",
        "1z",
        "--self-draw",
        "--round-wind",
        "E",
        "--seat-wind",
        "E",
        "--json",
    ]);
    let with_preset = run(&[
        "winning-hand",
        "123m456p789s111z22z",
        "--winning-tile",
        "1z",
        "--self-draw",
        "--round-wind",
        "E",
        "--seat-wind",
        "E",
        "--rule-preset",
        "riichi-standard",
        "--json",
    ]);
    assert!(base.status.success() && with_preset.status.success());
    let base = json(&base);
    let with_preset = json(&with_preset);
    // 未提供配置参数时不新增 rule_config 字段，旧字段完全一致。
    assert!(base.get("rule_config").is_none());
    assert_eq!(base["data"], with_preset["data"]);
    assert_eq!(with_preset["rule_config"]["preset"], "riichi-standard");
}

#[test]
fn structural_override_via_rules_file_changes_analysis() {
    let path = write_rules_file(
        "allow-chi",
        r#"{"version": 1, "overrides": {"structural.allows_chi": true}}"#,
    );
    let base_args = [
        "meld-efficiency",
        "3467m119p",
        "5m",
        "--variant",
        "sichuan",
        "--lack-suit",
        "s",
        "--json",
    ];
    let output = run(&base_args);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(json(&output)["data"]["chows"]
        .as_array()
        .unwrap()
        .is_empty());

    let mut with_rules = base_args.to_vec();
    with_rules.push("--rules");
    with_rules.push(path.as_str());
    let output = run(&with_rules);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert!(!value["data"]["chows"].as_array().unwrap().is_empty());
    assert!(value["rule_config"]["overrides"]
        .as_array()
        .unwrap()
        .contains(&Value::String("structural.allows_chi".to_owned())));
}

#[test]
fn ron_winning_pung_default_counts_open_and_concealed_flag_changes_fu() {
    let base = &[
        "winning-hand",
        "123m222p333p44m55s",
        "--winning-tile",
        "5s",
        "--allow-no-yaku",
        "--json",
    ];
    let output = run(base);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["data"]["minipoints"], 40, "默认按明刻 2 符，40 符");
    assert!(!value["data"]["patterns"]
        .as_array()
        .unwrap()
        .iter()
        .any(|p| p["id"] == "Sananko"));

    let output = run(&[
        "winning-hand",
        "123m222p333p44m55s",
        "--winning-tile",
        "5s",
        "--allow-no-yaku",
        "--ron-winning-pung-concealed",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(
        value["data"]["minipoints"], 50,
        "按暗刻 4 符，42 符向上取整 50 符"
    );
    assert!(value["data"]["patterns"]
        .as_array()
        .unwrap()
        .iter()
        .any(|p| p["id"] == "Sananko"));
}

#[test]
fn score_true_yakuman_ignores_counted_limit_and_rejects_low_fan() {
    // 真实役满：即使关闭累计役满，13 番仍按役满 48000 而不是三倍满 36000。
    let output = run(&[
        "score",
        "13",
        "30",
        "--true-yakuman",
        "--no-counted-limit",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["data"]["points"]["dealer_discard_win"], 48_000);

    let counted = run(&["score", "13", "30", "--no-counted-limit", "--json"]);
    let value = json(&counted);
    assert_eq!(value["data"]["points"]["dealer_discard_win"], 36_000);

    // 真实役满声明 + 番数不足 13：退出码 2。
    let output = run(&["score", "8", "30", "--true-yakuman", "--json"]);
    assert_eq!(output.status.code(), Some(2));
    let value = json(&output);
    assert_eq!(value["ok"], false);
    assert_eq!(value["error"]["kind"], "usage");
}

fn mcr_hand_patterns(extra_args: &[&str]) -> Value {
    let mut args = vec![
        "winning-hand",
        "555z666z777z123m11p",
        "--winning-tile",
        "1p",
        "--variant",
        "mcr",
        "--json",
    ];
    args.extend_from_slice(extra_args);
    let output = run(&args);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["variant"], "mcr");
    value
}

fn pattern_ids(value: &Value) -> Vec<&str> {
    value["data"]["patterns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["id"].as_str().unwrap())
        .collect()
}

#[test]
fn mcr_after_kan_hits_kong_blossom_and_requires_self_draw() {
    let value = mcr_hand_patterns(&["--self-draw", "--after-kan"]);
    assert!(pattern_ids(&value).contains(&"KongBlossom"));

    let output = run(&[
        "winning-hand",
        "555z666z777z123m11p",
        "--winning-tile",
        "1p",
        "--variant",
        "mcr",
        "--after-kan",
    ]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("--self-draw"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn mcr_robbing_kan_hits_robbing_kong_and_requires_ron() {
    let value = mcr_hand_patterns(&["--robbing-kan"]);
    assert!(pattern_ids(&value).contains(&"RobbingKong"));

    let output = run(&[
        "winning-hand",
        "555z666z777z123m11p",
        "--winning-tile",
        "1p",
        "--variant",
        "mcr",
        "--self-draw",
        "--robbing-kan",
    ]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
}

#[test]
fn mcr_last_tile_is_draw_or_discard_by_self_draw() {
    let tsumo = mcr_hand_patterns(&["--self-draw", "--last-tile"]);
    assert!(pattern_ids(&tsumo).contains(&"LastTileDraw"));
    let ron = mcr_hand_patterns(&["--last-tile"]);
    assert!(pattern_ids(&ron).contains(&"LastTileDiscard"));
}

#[test]
fn mcr_last_copy_hits_last_copy() {
    let value = mcr_hand_patterns(&["--last-copy"]);
    assert!(pattern_ids(&value).contains(&"LastTile")); // 和绝张的稳定 id 是 LastTile
}

#[test]
fn mcr_context_flags_rejected_outside_mcr() {
    for flag in ["--after-kan", "--robbing-kan", "--last-tile", "--last-copy"] {
        let output = run(&[
            "winning-hand",
            "123m456p789s1122z",
            "--winning-tile",
            "2z",
            flag,
        ]);
        assert_eq!(output.status.code(), Some(2), "flag {flag}");
        assert!(
            stderr(&output).contains("mcr"),
            "flag {flag}: {}",
            stderr(&output)
        );
    }
}

#[test]
fn mcr_context_flags_do_not_change_default_result() {
    let plain = mcr_hand_patterns(&["--self-draw"]);
    let value = json(&run(&[
        "winning-hand",
        "555z666z777z123m11p",
        "--winning-tile",
        "1p",
        "--variant",
        "mcr",
        "--self-draw",
        "--json",
    ]));
    assert_eq!(plain["data"]["fan"], value["data"]["fan"]);
    assert_eq!(plain["data"]["patterns"], value["data"]["patterns"]);
}

#[test]
fn sichuan_winning_hand_reports_patterns_and_null_points() {
    let output = run(&[
        "winning-hand",
        "123m456m789m123p11p",
        "--winning-tile",
        "1p",
        "--variant",
        "sichuan",
        "--lack-suit",
        "s",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["variant"], "sichuan");
    assert_eq!(value["data"]["engine"], "sichuan");
    assert_eq!(value["data"]["minipoints"], Value::Null);
    assert_eq!(value["data"]["points"], Value::Null);
    assert_eq!(value["data"]["minimum_fan"], Value::Null);
    assert!(value["data"]["fan"].as_u64().unwrap_or(0) >= 1);
    let ids: Vec<&str> = value["data"]["patterns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["id"].as_str().unwrap())
        .collect();
    assert!(ids.contains(&"Sichuan.PingHu"), "{ids:?}");
}

#[test]
fn sichuan_winning_hand_enumerates_missing_lack_suit() {
    let output = run(&[
        "winning-hand",
        "123m456m789m123p11p",
        "--winning-tile",
        "1p",
        "--variant",
        "sichuan",
        "--self-draw",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["data"]["inputs"]["lack_suit"], "s");
    assert_eq!(value["data"]["inputs"]["lack_suit_source"], "enumerated");
    assert_eq!(
        value["data"]["inputs"]["lack_suit_candidates"],
        serde_json::json!(["s"])
    );
}

#[test]
fn sichuan_winning_hand_allows_missing_lack_suit_when_config_disables_it() {
    let path = write_rules_file(
        "sichuan-no-lack",
        r#"{"version":1,"preset":"sichuan-chengdu","overrides":{"structural.requires_lack_suit":false}}"#,
    );
    let output = run(&[
        "winning-hand",
        "123m456m789m123p11p",
        "--winning-tile",
        "1p",
        "--variant",
        "sichuan",
        "--rules",
        &path,
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["variant"], "sichuan");
    assert_eq!(value["data"]["engine"], "sichuan");
    assert_eq!(value["rule_config"]["preset"], "sichuan-chengdu");
}

#[test]
fn sichuan_winning_hand_rejects_bonus_tiles_and_riichi_flags() {
    let bonus = run(&[
        "winning-hand",
        "123m456m789m123p11p",
        "--winning-tile",
        "1p",
        "--variant",
        "sichuan",
        "--lack-suit",
        "s",
        "--bonus-tiles",
        "2",
    ]);
    assert_eq!(bonus.status.code(), Some(2));
    assert!(stderr(&bonus).contains("宝牌"), "{}", stderr(&bonus));

    let riichi_flag = run(&[
        "winning-hand",
        "123m456m789m123p11p",
        "--winning-tile",
        "1p",
        "--variant",
        "sichuan",
        "--lack-suit",
        "s",
        "--riichi",
    ]);
    assert_eq!(riichi_flag.status.code(), Some(2));
}

#[test]
fn sichuan_winning_hand_text_lists_patterns_without_fu_or_points() {
    let output = run(&[
        "winning-hand",
        "111m222m333m55m999m",
        "--winning-tile",
        "9m",
        "--variant",
        "sichuan",
        "--lack-suit",
        "s",
        "--lang",
        "zh",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains("规则: sichuan"), "{text}");
    assert!(text.contains("清对"), "{text}");
    assert!(text.contains("番数:"), "{text}");
    assert!(!text.contains("符数:"), "{text}");
    assert!(!text.contains("亲家荣和:"), "{text}");
}

#[test]
fn lack_suit_still_rejected_outside_sichuan_and_on_score() {
    let riichi = run(&[
        "winning-hand",
        "123m456p789s1122z",
        "--winning-tile",
        "2z",
        "--lack-suit",
        "s",
    ]);
    assert_eq!(riichi.status.code(), Some(2));
    assert!(
        stderr(&riichi).contains("--lack-suit"),
        "{}",
        stderr(&riichi)
    );

    let mcr = run(&[
        "winning-hand",
        "147m258p369s234m55m",
        "--winning-tile",
        "5m",
        "--variant",
        "mcr",
        "--lack-suit",
        "s",
    ]);
    assert_eq!(mcr.status.code(), Some(2));
}

#[test]
fn sichuan_hand_efficiency_allows_missing_lack_suit_when_config_disables_it() {
    let path = write_rules_file(
        "sichuan-eff-no-lack",
        r#"{"version":1,"preset":"sichuan-chengdu","overrides":{"structural.requires_lack_suit":false}}"#,
    );
    let output = run(&[
        "hand-efficiency",
        "123m456m789p11s22p",
        "--variant",
        "sichuan",
        "--rules",
        &path,
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(json(&output)["variant"], "sichuan");
}

#[test]
fn sichuan_cli_matches_library_winning_hand() {
    use mahjong_core::{parse_tiles, Tile};
    use mahjong_variants::{winning_hand_with_config, RuleConfig, WinningHandArgs};

    let text = "111m222m333m55m999m";
    let winning = "9m";
    let output = run(&[
        "winning-hand",
        text,
        "--winning-tile",
        winning,
        "--variant",
        "sichuan",
        "--lack-suit",
        "s",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let cli = json(&output);

    let tiles = parse_tiles(text).unwrap();
    let melds: Vec<mahjong_core::Meld> = Vec::new();
    let args = WinningHandArgs::new(
        Box::leak(tiles.into_boxed_slice()),
        Box::leak(melds.into_boxed_slice()),
        Tile::parse(winning).unwrap(),
        false,
    )
    .with_lack_suit(Some(mahjong_core::Suit::Bamboo));
    let config = RuleConfig::by_preset("sichuan-chengdu").unwrap();
    let lib = winning_hand_with_config(&args, &config).unwrap();

    let mut cli_ids: Vec<&str> = cli["data"]["patterns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["id"].as_str().unwrap())
        .collect();
    cli_ids.sort_unstable();
    assert_eq!(cli_ids, lib.pattern_ids());
    assert_eq!(cli["data"]["fan"], lib.fan);
    assert_eq!(cli["data"]["counted_fan"], lib.counted_fan);
    assert_eq!(cli["data"]["minipoints"], Value::Null);
    assert_eq!(cli["data"]["points"], Value::Null);
}

#[test]
fn rules_schema_exposes_ron_winning_pung_key_and_sichuan_engine() {
    let output = run(&["rules", "--variant", "riichi", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    let option = value["data"]["options"]
        .as_array()
        .unwrap()
        .iter()
        .find(|option| option["key"] == "riichi.ron_winning_pung_open")
        .expect("schema 应含 riichi.ron_winning_pung_open");
    assert_eq!(option["kind"], "bool");
    assert_eq!(option["default"], true);
    assert_eq!(option["available"], true);

    let sichuan = run(&["rules", "--variant", "sichuan", "--json"]);
    assert!(sichuan.status.success(), "{}", stderr(&sichuan));
    let value = json(&sichuan);
    assert_eq!(value["data"]["engine_available"], true);
    let keys: Vec<&str> = value["data"]["options"]
        .as_array()
        .unwrap()
        .iter()
        .map(|option| option["key"].as_str().unwrap())
        .collect();
    assert!(
        keys.iter().any(|key| key.starts_with("sichuan.")),
        "{keys:?}"
    );
    assert!(
        keys.iter().any(|key| key.starts_with("structural.")),
        "{keys:?}"
    );
}

// ===== 手牌分析边界：缺参说明 =====

fn limitation_inputs(value: &Value, path: &[&str]) -> Vec<String> {
    let mut node = value;
    for key in path {
        node = &node[*key];
    }
    node.as_array()
        .expect("limitations 应为数组")
        .iter()
        .map(|item| {
            item["input"]
                .as_str()
                .expect("limitations[].input 应为字符串")
                .to_owned()
        })
        .collect()
}

#[test]
fn winning_hand_no_yaku_text_states_missing_winds() {
    let output = run(&[
        "winning-hand",
        "111z234m567p789s22m",
        "--winning-tile",
        "2m",
        "--lang",
        "zh",
    ]);
    assert_eq!(output.status.code(), Some(2));
    let text = stderr(&output);
    assert!(text.contains("无役"), "{text}");
    assert!(text.contains("局限"), "{text}");
    assert!(text.contains("自风"), "{text}");
    assert!(text.contains("场风"), "{text}");
}

#[test]
fn winning_hand_no_yaku_json_states_missing_winds() {
    let output = run(&[
        "winning-hand",
        "111z234m567p789s22m",
        "--winning-tile",
        "2m",
        "--json",
    ]);
    assert_eq!(output.status.code(), Some(2));
    let value = json(&output);
    assert_eq!(value["ok"], false);
    assert_eq!(value["error"]["kind"], "usage");
    assert_eq!(
        limitation_inputs(&value, &["error", "limitations"]),
        vec!["seat_wind", "round_wind"]
    );
    assert!(value.get("data").is_none(), "{value}");
}

#[test]
fn winning_hand_mcr_text_states_missing_winds() {
    let output = run(&[
        "winning-hand",
        "111z222z345m678p99s",
        "--winning-tile",
        "9s",
        "--variant",
        "mcr",
        "--lang",
        "zh",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains("番数: 7"), "{text}");
    assert!(text.contains("未达起和"), "{text}");
    assert!(text.contains("局限"), "{text}");
    assert!(text.contains("圈风刻"), "{text}");
    assert!(text.contains("门风刻"), "{text}");
    assert!(text.contains("4 番"), "{text}");
}

#[test]
fn winning_hand_mcr_json_states_missing_winds() {
    let output = run(&[
        "winning-hand",
        "111z222z345m678p99s",
        "--winning-tile",
        "9s",
        "--variant",
        "mcr",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    let data = &value["data"];
    assert_eq!(data["counted_fan"], 7);
    assert_eq!(data["minimum_fan_met"], false);
    assert_eq!(
        limitation_inputs(&value, &["data", "limitations"]),
        vec!["seat_wind", "round_wind"]
    );
    assert_eq!(data["inputs"]["bonus_tiles"], 0);
    assert!(data["inputs"]["seat_wind"].is_null());
    assert!(data["inputs"]["round_wind"].is_null());
}

#[test]
fn winning_hand_json_echoes_inputs_and_empty_limitations() {
    let output = run(&[
        "winning-hand",
        "123m456p789s111z22z",
        "--winning-tile",
        "1z",
        "--self-draw",
        "--seat-wind",
        "E",
        "--round-wind",
        "E",
        "--bonus-tiles",
        "2",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    let data = &value["data"];
    assert_eq!(data["inputs"]["bonus_tiles"], 2);
    assert_eq!(data["inputs"]["seat_wind"], "1z");
    assert_eq!(data["inputs"]["round_wind"], "1z");
    assert!(data["inputs"]["lack_suit"].is_null());
    assert_eq!(data["limitations"].as_array().unwrap().len(), 0);
    // 旧字段保持原名。
    for key in [
        "engine",
        "winning_tile",
        "self_draw",
        "wait",
        "patterns",
        "fan",
        "counted_fan",
        "minimum_fan",
        "minimum_fan_met",
        "minipoints",
        "points",
        "flowers",
    ] {
        assert!(data.get(key).is_some(), "缺少旧字段 {key}: {value}");
    }
}

#[test]
fn efficiency_json_labels_self_view_scope() {
    let hand = run(&["hand-efficiency", "113579m2246p579s", "--json"]);
    assert!(hand.status.success(), "{}", stderr(&hand));
    let value = json(&hand);
    assert_eq!(value["data"]["advance_count_scope"], "self_view");

    let meld = run(&["meld-efficiency", "3467m119p", "5m", "--json"]);
    assert!(meld.status.success(), "{}", stderr(&meld));
    let value = json(&meld);
    assert_eq!(value["data"]["advance_count_scope"], "self_view");
}

#[test]
fn error_json_always_has_limitations_array() {
    // 无风手牌：无役错误仍保留，但没有局限项时也要给出空数组。
    let output = run(&[
        "winning-hand",
        "123m456m789p11s234s",
        "--winning-tile",
        "1s",
        "--json",
    ]);
    assert_eq!(output.status.code(), Some(2));
    let value = json(&output);
    assert_eq!(value["error"]["kind"], "usage");
    assert!(value["error"]["limitations"]
        .as_array()
        .expect("limitations 应为数组")
        .is_empty());
}

#[test]
fn winning_hand_sichuan_rejects_winds() {
    let output = run(&[
        "winning-hand",
        "123m456m789m11p234p",
        "--winning-tile",
        "4p",
        "--variant",
        "sichuan",
        "--lack-suit",
        "s",
        "--seat-wind",
        "E",
    ]);
    assert_eq!(output.status.code(), Some(2));
    let text = stderr(&output);
    assert!(text.contains("川麻"), "{text}");
    assert!(text.contains("--seat-wind"), "{text}");
}

// ===== 川麻定缺枚举 =====

#[test]
fn sichuan_winning_text_shows_enumerated_lack_suit() {
    let output = run(&[
        "winning-hand",
        "123m456m789m123p11p",
        "--winning-tile",
        "1p",
        "--variant",
        "sichuan",
        "--self-draw",
        "--lang",
        "zh",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains("定缺: s（枚举三门）"), "{text}");
}

#[test]
fn sichuan_single_suit_hand_lists_two_candidates() {
    let output = run(&[
        "winning-hand",
        "123m234m456m789m11m",
        "--winning-tile",
        "1m",
        "--variant",
        "sichuan",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["data"]["inputs"]["lack_suit"], "p");
    assert_eq!(
        value["data"]["inputs"]["lack_suit_candidates"],
        serde_json::json!(["p", "s"])
    );
    // 同值去重：结果只输出一份，番型不因定缺重复。
    assert!(value["data"]["patterns"].is_array());
    assert!(value["data"]["fan"].is_number());

    let text = run(&[
        "winning-hand",
        "123m234m456m789m11m",
        "--winning-tile",
        "1m",
        "--variant",
        "sichuan",
        "--lang",
        "zh",
    ]);
    assert!(text.status.success(), "{}", stderr(&text));
    assert!(
        stdout(&text).contains("定缺: p（枚举三门，候选 p/s）"),
        "{}",
        stdout(&text)
    );
}

#[test]
fn sichuan_three_suit_hand_has_no_lack_suit_solution() {
    let output = run(&[
        "winning-hand",
        "123m456m456p789s55p",
        "--winning-tile",
        "5p",
        "--variant",
        "sichuan",
        "--lang",
        "zh",
    ]);
    assert_eq!(output.status.code(), Some(2));
    let text = stderr(&output);
    for needle in ["缺一门无解", "m 6 张", "p 5 张", "s 3 张"] {
        assert!(text.contains(needle), "{text}");
    }
}

#[test]
fn sichuan_hand_efficiency_matches_best_explicit_suit() {
    let base = [
        "hand-efficiency",
        "123m456m789p11s22p",
        "--variant",
        "sichuan",
    ];
    let mut evaluated = Vec::new();
    for suit in ["m", "p", "s"] {
        let mut args = base.to_vec();
        args.extend(["--lack-suit", suit, "--json"]);
        let output = run(&args);
        assert!(output.status.success(), "{}", stderr(&output));
        let value = json(&output);
        let key = (
            value["data"]["distance"].as_i64().unwrap(),
            value["data"]["advance_count"].as_u64().unwrap() as i64,
            value["data"]["structural_distance"].as_i64().unwrap(),
            suit,
        );
        evaluated.push((key, value));
    }
    evaluated.sort_by_key(|(key, _)| (key.0, std::cmp::Reverse(key.1), key.2));

    let mut args = base.to_vec();
    args.push("--json");
    let output = run(&args);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    let (best_key, best_value) = &evaluated[0];
    assert_eq!(value["data"]["lack_suit_source"], "enumerated");
    assert_eq!(value["data"]["lack_suit"], best_key.3);
    assert_eq!(value["data"]["distance"], best_value["data"]["distance"]);
    assert_eq!(
        value["data"]["advance_count"],
        best_value["data"]["advance_count"]
    );
    assert_eq!(
        value["data"]["structural_distance"],
        best_value["data"]["structural_distance"]
    );
}

#[test]
fn sichuan_meld_efficiency_enumerates_missing_lack_suit() {
    let output = run(&[
        "meld-efficiency",
        "3467m119p",
        "5m",
        "--variant",
        "sichuan",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["data"]["lack_suit_source"], "enumerated");
    assert!(matches!(
        value["data"]["lack_suit"].as_str(),
        Some("m") | Some("p") | Some("s")
    ));
}

#[test]
fn sichuan_explicit_lack_suit_is_used_verbatim() {
    let output = run(&[
        "hand-efficiency",
        "123m456m789p11s22p",
        "--variant",
        "sichuan",
        "--lack-suit",
        "m",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let value = json(&output);
    assert_eq!(value["data"]["lack_suit"], "m");
    assert_eq!(value["data"]["lack_suit_source"], "explicit");

    let explicit = value["data"].clone();
    let output = run(&[
        "hand-efficiency",
        "123m456m789p11s22p",
        "--variant",
        "sichuan",
        "--lack-suit",
        "m",
        "--json",
    ]);
    let again = json(&output)["data"].clone();
    assert_eq!(explicit, again);
}
