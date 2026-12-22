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
fn sichuan_requires_lack_suit() {
    let output = run(&[
        "hand-efficiency",
        "123m456m789p11s22p",
        "--variant",
        "sichuan",
    ]);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("--lack-suit"),
        "{}",
        stderr(&output)
    );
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
fn winning_hand_rejects_non_riichi_variant() {
    let output = run(&["winning-hand", "123m456p789s1122z", "--variant", "mcr"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("mcr"), "{}", stderr(&output));
    assert!(stdout(&output).trim().is_empty());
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
    assert!(!text.contains("--tsumo"), "{text}");
    assert!(!text.contains("--ron"), "{text}");
    assert!(!text.contains("--dora"), "{text}");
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
