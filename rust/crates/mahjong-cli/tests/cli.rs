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
