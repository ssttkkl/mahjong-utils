//! mcr-complete-support 4.4/4.5 验收测试：可复计、互斥选择、缺失番种与判定修正。

use mahjong_core::{analyze, winning_shapes, Hand, HandContext, Meld, ScoreContext, Tile, Variant};
use mahjong_variants::McrEngine;

fn tile(text: &str) -> Tile {
    Tile::parse(text).unwrap()
}

fn score(text: &str, winning_tile: &str) -> mahjong_core::ScoreResult {
    score_full(text, winning_tile, &[], true)
}

fn score_ron(text: &str, winning_tile: &str) -> mahjong_core::ScoreResult {
    score_full(text, winning_tile, &[], false)
}

/// 取最优结果中标准形分解的计分（七对等其他形态优先时跳过）。
fn score_standard(text: &str, winning_tile: &str) -> mahjong_core::ScoreResult {
    let variant = Variant::mcr();
    let hand = Hand::parse(text, &variant.catalog).unwrap();
    let winning_tile = tile(winning_tile);
    let shapes =
        winning_shapes(&hand, winning_tile, true, &variant, &HandContext::default()).unwrap();
    let analyses = analyze(shapes, &McrEngine::default(), &ScoreContext::default()).unwrap();
    analyses
        .iter()
        .find(|a| a.shape.decomposition.is_standard())
        .or(analyses.first())
        .expect("应有标准形")
        .results[0]
        .clone()
}

fn score_with_melds(text: &str, winning_tile: &str, melds: &[&str]) -> mahjong_core::ScoreResult {
    score_full(text, winning_tile, melds, true)
}

fn score_full(
    text: &str,
    winning_tile: &str,
    melds: &[&str],
    self_draw: bool,
) -> mahjong_core::ScoreResult {
    let variant = Variant::mcr();
    let hand = Hand::parse(text, &variant.catalog)
        .unwrap()
        .with_melds(melds.iter().map(|m| Meld::parse(m).unwrap()).collect());
    let winning_tile = tile(winning_tile);
    let shapes = winning_shapes(
        &hand,
        winning_tile,
        self_draw,
        &variant,
        &HandContext::default(),
    )
    .unwrap();
    let analyses = analyze(shapes, &McrEngine::default(), &ScoreContext::default()).unwrap();
    analyses[0].results[0].clone()
}

fn hit<'a>(
    result: &'a mahjong_core::ScoreResult,
    id: &str,
) -> Option<&'a mahjong_core::PatternHit> {
    result.patterns.iter().find(|p| p.id == id)
}

fn ids(result: &mahjong_core::ScoreResult) -> Vec<&'static str> {
    result.patterns.iter().map(|p| p.id).collect()
}

// ===== 4.4.0 形态分派 =====

#[test]
fn seven_pairs_does_not_count_standard_only_fans() {
    // 七对：将牌为幺九牌，但不得因空面子集合误计全带幺/全带五/全求人/碰碰和/平和。
    let result = score("1122334455m1199p", "9p");
    assert!(hit(&result, "SevenPairs").is_some());
    for id in [
        "TerminalHonorsEachSet",
        "AllFives",
        "AllClaims",
        "AllPungs",
        "AllChows",
    ] {
        assert!(
            hit(&result, id).is_none(),
            "七对不应计 {id}: {:?}",
            ids(&result)
        );
    }
}

#[test]
fn seven_pairs_counts_flush_simple_no_honors() {
    let result = score("2233445566778m", "8m");
    for id in ["SevenPairs", "FullFlush", "AllSimples", "NoHonors"] {
        assert!(
            hit(&result, id).is_some(),
            "七对应计 {id}: {:?}",
            ids(&result)
        );
    }
}

#[test]
fn no_pair_does_not_count_pung_or_chow_fans() {
    let result = score("147m258p369s12345z", "5z");
    for id in [
        "AllPungs",
        "AllChows",
        "FiveGates",
        "FullyConcealedSelfDraw",
        "ConcealedHand",
        "TerminalHonorsEachSet",
    ] {
        assert!(
            hit(&result, id).is_none(),
            "无将不应计 {id}: {:?}",
            ids(&result)
        );
    }
    assert!(hit(&result, "LesserHonorsKnitted").is_some());
    assert!(
        hit(&result, "SelfDrawn").is_some(),
        "全不靠自摸只计自摸：{:?}",
        ids(&result)
    );
}

#[test]
fn thirteen_orphans_only_counts_itself_and_situation_fans() {
    let result = score("19m19p19s1234567z1z", "1z");
    assert!(hit(&result, "ThirteenOrphans").is_some());
    for id in [
        "AllPungs",
        "TerminalHonorsEachSet",
        "AllTerminalsHonors",
        "AllClaims",
        "FiveGates",
    ] {
        assert!(
            hit(&result, id).is_none(),
            "十三幺不应计 {id}: {:?}",
            ids(&result)
        );
    }
}

// ===== 4.4.1 可复计 =====

#[test]
fn terminal_pung_counts_twice() {
    let result = score("111m999p234s678s55z", "5z");
    let hit = hit(&result, "TerminalPung").expect("应计幺九刻");
    assert_eq!(hit.count, 2, "{:?}", ids(&result));
    assert_eq!(hit.fan, 2);
}

#[test]
fn pure_double_chow_counts_twice() {
    let result = score_standard("123m123m456p456p55z", "5z");
    let hit = hit(&result, "PureDoubleChow").expect("应计一般高");
    assert_eq!(hit.count, 2, "{:?}", ids(&result));
    assert_eq!(hit.fan, 2);
}

#[test]
fn two_open_kongs_beats_single_open_kongs() {
    // 两个明杠：双明杠 4 番选中，不再叠加明杠。
    let result = score_with_melds("33s456s55z", "5z", &["1111m", "2222p"]);
    assert!(hit(&result, "TwoOpenKongs").is_some(), "{:?}", ids(&result));
    assert!(hit(&result, "OpenKong").is_none(), "双明杠选中时不叠加明杠");
}

#[test]
fn one_open_one_concealed_kong_is_three_fan() {
    let result = score_with_melds("234m567s55z", "5z", &["1111s", "0550p"]);
    let open = hit(&result, "OpenKong").expect("一明杠应计 1 番");
    let concealed = hit(&result, "ConcealedKong").expect("一暗杠应计 2 番");
    assert_eq!(open.fan, 1);
    assert_eq!(concealed.fan, 2);
    assert!(hit(&result, "TwoOpenKongs").is_none());
    assert!(hit(&result, "TwoConcealedKongs").is_none());
}

#[test]
fn two_concealed_kongs_beats_two_single_concealed_kongs() {
    // 2222p 与 meld 0550p 之外还需一组：用 1111m 明杠会变成一明一暗。
    // 纯双暗杠：两组暗杠副露 + 门清 456s + 55z。
    let result = score_with_melds("234m567s55z", "5z", &["0550p", "0660m"]);
    assert!(
        hit(&result, "TwoConcealedKongs").is_some(),
        "{:?}",
        ids(&result)
    );
    assert!(
        hit(&result, "ConcealedKong").is_none(),
        "双暗杠选中时不叠加单暗杠"
    );
}

#[test]
fn double_dragon_pungs_beats_single_dragon_pungs() {
    let result = score("555z666z123m456p22s", "2s");
    assert!(hit(&result, "TwoDragonPungs").is_some());
    assert!(
        hit(&result, "DragonPung").is_none(),
        "双箭刻选中时不叠加箭刻"
    );
}

#[test]
fn tile_hog_counts_each_quad() {
    // 1111m 未开杠计四归一；另有 2222p 开杠不计。
    let result = score("1111m23m456p789s55z", "5z");
    let hit = hit(&result, "TileHog").expect("应计四归一");
    assert_eq!(hit.count, 1, "{:?}", ids(&result));
}

// ===== 4.4.3 已知错误互斥已修复 =====

#[test]
fn full_flush_with_pinfu_and_concealed_coexist() {
    let result = score("123m456m789m123m55m", "5m");
    for id in ["FullFlush", "AllChows", "FullyConcealedSelfDraw"] {
        assert!(
            hit(&result, id).is_some(),
            "应同时计 {id}: {:?}",
            ids(&result)
        );
    }
}

#[test]
fn full_flush_with_all_pungs_coexists() {
    let result = score("111m222m333m888m55m", "5m");
    assert!(hit(&result, "FullFlush").is_some());
    assert!(hit(&result, "AllPungs").is_some(), "{:?}", ids(&result));
}

#[test]
fn all_pungs_with_concealed_hand_coexists() {
    // 门前清（荣和）+ 碰碰和可以并存；四暗刻自摸时不计不求人。
    let result = score_ron("111m222m333m444p55z", "5z");
    assert!(hit(&result, "AllPungs").is_some(), "{:?}", ids(&result));
    assert!(
        hit(&result, "ConcealedHand").is_some(),
        "{:?}",
        ids(&result)
    );
    let tsumo = score("111m222m333m444p55z", "5z");
    assert!(hit(&tsumo, "AllPungs").is_some());
    assert!(hit(&tsumo, "ConcealedHand").is_none(), "自摸不计门前清");
}

// ===== 4.4.4 低番套算与不循环组合 =====

#[test]
fn hua_long_low_fan_overlap_picks_one() {
    // 花龙 123m/456p/789s + 余牌 123p：喜相逢(123m) 与连六(456p) 只能选一项。
    let result = score("123m456p789s123p55z", "5z");
    assert!(
        hit(&result, "MixedStraight").is_some(),
        "{:?}",
        ids(&result)
    );
    let mixed = hit(&result, "MixedDoubleChow")
        .map(|h| h.count)
        .unwrap_or(0);
    let short = hit(&result, "ShortStraight").map(|h| h.count).unwrap_or(0);
    assert_eq!(mixed + short, 1, "套算只能选一项: {:?}", ids(&result));
}

#[test]
fn canonical_double_six_chows_counts() {
    // 234567p + 234567s + 55m：喜相逢 ×2、连六 ×1。
    let result = score("234567p234567s55m", "5m");
    let mixed = hit(&result, "MixedDoubleChow").expect("应计喜相逢");
    let short = hit(&result, "ShortStraight").expect("应计连六");
    assert_eq!(mixed.count, 2, "{:?}", ids(&result));
    assert_eq!(short.count, 1, "{:?}", ids(&result));
}

// ===== 4.4.5 按副露来源排除幺九刻 =====

#[test]
fn big_three_dragons_excludes_its_terminal_pungs_only() {
    // 大三元的三副箭刻不计幺九刻，第 4 副幺九刻（111m）仍计。
    let result = score("555z666z777z111m22p", "2p");
    assert!(hit(&result, "BigThreeDragons").is_some());
    let hit = hit(&result, "TerminalPung").expect("第 4 副幺九刻应计");
    assert_eq!(hit.count, 1, "{:?}", ids(&result));
}

#[test]
fn nine_gates_win_middle_keeps_one_terminal_pung() {
    let result = score("1112345678999m", "5m");
    assert!(hit(&result, "NineGates").is_some(), "{:?}", ids(&result));
    let hit = hit(&result, "TerminalPung").expect("和 2/5/8 保留另一副幺九刻");
    assert_eq!(hit.count, 1, "{:?}", ids(&result));
}

#[test]
fn nine_gates_win_one_counts_no_terminal_pung() {
    let result = score("1112345678999m", "1m");
    assert!(hit(&result, "NineGates").is_some(), "{:?}", ids(&result));
    assert!(
        hit(&result, "TerminalPung").is_none(),
        "和 1/9 不计幺九刻: {:?}",
        ids(&result)
    );
}

// ===== 4.5 缺失番种 =====

#[test]
fn lesser_honors_knitted_and_knitted_straight() {
    let result = score("147m258p369s12345z", "5z");
    let knitted = hit(&result, "KnittedStraight").expect("集齐组合龙 9 张应加计组合龙");
    assert_eq!(knitted.fan, 12);
    let lesser = hit(&result, "LesserHonorsKnitted").expect("应计全不靠");
    assert_eq!(lesser.fan, 12);
}

#[test]
fn seven_honors_24_not_stacked_with_lesser() {
    let result = score("147m258p3s1234567z", "7z");
    assert!(hit(&result, "SevenHonors").is_some(), "{:?}", ids(&result));
    assert!(
        hit(&result, "LesserHonorsKnitted").is_none(),
        "七星不靠不再叠加全不靠"
    );
}

#[test]
fn no_pair_with_duplicate_is_not_lesser_honors() {
    // 14 张内有重复牌（3z 两张），不能产出无将，也就没有全不靠。
    let variant = Variant::mcr();
    let hand = Hand::parse("147m258p369s1233z", &variant.catalog).unwrap();
    let shapes =
        winning_shapes(&hand, tile("3z"), true, &variant, &HandContext::default()).unwrap();
    assert!(shapes.iter().all(|s| !s.decomposition.is_no_pair()));
}

#[test]
fn combination_dragon_standard_form() {
    // 147m258p369s + 234m + 55m，和 5m：组合龙 12 + 平和 2 + 单钓将 1。
    let result = score("147m258p369s234m55m", "5m");
    let dragon = hit(&result, "KnittedStraight").expect("应计组合龙");
    assert_eq!(dragon.fan, 12);
    assert!(
        hit(&result, "AllChows").is_some(),
        "组合龙基本形可叠平和：{:?}",
        ids(&result)
    );
    assert!(
        hit(&result, "SingleWait").is_some(),
        "和牌张在将牌上照常计单钓将"
    );
    assert!(
        hit(&result, "PureStraight").is_none(),
        "不得把组合龙误作清龙"
    );
}

#[test]
fn combination_dragon_winning_tile_inside_skips_wait_fans() {
    // 和牌张 4m 落在组合龙 147m 内：不计边张/坎张/单钓将，仍可计平和。
    let result = score("147m258p369s234m55m", "4m");
    assert!(hit(&result, "KnittedStraight").is_some());
    assert!(hit(&result, "AllChows").is_some(), "{:?}", ids(&result));
    for id in ["EdgeWait", "ClosedWait", "SingleWait"] {
        assert!(
            hit(&result, id).is_none(),
            "和牌张在组合龙内不计 {id}: {:?}",
            ids(&result)
        );
    }
}

// ===== 4.5.5 判定修正 =====

#[test]
fn pinfu_does_not_require_two_sided() {
    // 四副顺子 + 序数将，和牌张单钓：仍计平和，并可同时计单钓将。
    let result = score("123m456p789s234m55p", "5p");
    assert!(hit(&result, "AllChows").is_some(), "{:?}", ids(&result));
    assert!(hit(&result, "SingleWait").is_some(), "{:?}", ids(&result));
}

#[test]
fn reversible_tiles_excludes_6p_7p() {
    let ok = score("123p123p888s999s77z", "7z");
    assert!(hit(&ok, "ReversibleTiles").is_some(), "{:?}", ids(&ok));
    let bad = score("123p123p777s999s77z", "7z");
    assert!(
        hit(&bad, "ReversibleTiles").is_none(),
        "含 7s（非推不倒）不应计: {:?}",
        ids(&bad)
    );
}

#[test]
fn mixed_shifted_chows_requires_step_one() {
    let step2 = score("123m345p567s111z22z", "2z");
    assert!(
        hit(&step2, "MixedShiftedChows").is_none(),
        "递增 2 不计三色三步高: {:?}",
        ids(&step2)
    );
    let step1 = score("123m234p345s111z22z", "2z");
    assert!(
        hit(&step1, "MixedShiftedChows").is_some(),
        "{:?}",
        ids(&step1)
    );
}

#[test]
fn all_even_pungs_excludes_honors() {
    let suited = score("222m444m666p888s44p", "4p");
    assert!(hit(&suited, "AllEvenPungs").is_some(), "{:?}", ids(&suited));
    let with_honor = score("222m444m666p888s44z", "4z");
    assert!(
        hit(&with_honor, "AllEvenPungs").is_none(),
        "字牌不算全双刻: {:?}",
        ids(&with_honor)
    );
}

#[test]
fn all_fives_excludes_honor_five() {
    let positive = score("345m456p567s555p55m", "5m");
    assert!(
        hit(&positive, "AllFives").is_some(),
        "对照组应计全带五: {:?}",
        ids(&positive)
    );
    let result = score("345m456p567s555p55z", "5z");
    assert!(
        hit(&result, "AllFives").is_none(),
        "将牌 5z 不应计全带五: {:?}",
        ids(&result)
    );
}

#[test]
fn all_claims_requires_four_melds() {
    // 只有 3 组副露（222s 为门清暗刻），不计全求人。
    let result = score_with_melds("222s55z", "5z", &["123m", "456m", "789p"]);
    assert!(
        hit(&result, "AllClaims").is_none(),
        "3 组副露不计全求人: {:?}",
        ids(&result)
    );
}

// ===== 总番一致性 =====

#[test]
fn fan_equals_sum_of_pattern_fans() {
    for (text, win) in [
        ("555z666z777z123m11p", "1p"),
        ("147m258p369s234m55m", "5m"),
        ("147m258p3s1234567z", "7z"),
        ("234567p234567s55m", "5m"),
        ("1112345678999m", "5m"),
    ] {
        let result = score(text, win);
        let sum: u16 = result.patterns.iter().map(|p| p.fan).sum();
        assert_eq!(sum, result.fan, "{text} 的番种之和应等于总番");
    }
}
