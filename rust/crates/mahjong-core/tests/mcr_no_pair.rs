//! 国标无将（全不靠/七星不靠）向听契约测试：对应 change mcr-complete-support §4.9。

use mahjong_core::{
    hand_efficiency, meld_efficiency, no_pair_distance, parse_tiles, Hand, HandContext, Meld,
    MeldEfficiencyOptions, Tile, Variant,
};

fn mcr_hand(text: &str) -> Hand {
    let variant = Variant::mcr();
    Hand::parse(text, &variant.catalog)
        .unwrap_or_else(|error| panic!("手牌 {text} 应可解析：{error}"))
}

fn ctx() -> HandContext {
    HandContext::default()
}

fn advance_strings(tiles: &[Tile]) -> Vec<String> {
    let mut list: Vec<String> = tiles.iter().map(|tile| tile.to_string()).collect();
    list.sort();
    list
}

#[test]
fn thirteen_distinct_no_pair_is_tenpai_with_three_advance_kinds() {
    // 13 张互不重复：147m 258p 369s + 1z..4z，落在排列 [1,2,3] 的 16 张候选池内。
    let hand = mcr_hand("147m258p369s1234z");
    let info = hand_efficiency(&hand, &Variant::mcr(), &ctx()).expect("应可分析");
    assert_eq!(info.distance, 0, "无将听牌距离应为 0：{info:?}");
    assert_eq!(info.structural_distance, 0);
    // 池内剩余 3 种：5z 6z 7z。
    assert_eq!(advance_strings(&info.advance), vec!["5z", "6z", "7z"]);
    assert_eq!(info.advance_count, 12, "每种剩余 4 张");
    // 无将不计算好型进张与改良（并集在 distance==0 时按契约补空改良，故对分项入口断言）。
    assert!(info.good_shape_advance.is_none());
    let solo = no_pair_distance(&hand, &Variant::mcr(), &ctx()).expect("分项应可分析");
    assert!(solo.good_shape_advance.is_none());
    assert!(solo.improvement.is_none());
    assert!(solo.good_shape_improvement.is_none());
}

#[test]
fn fourteen_distinct_no_pair_is_winning() {
    let hand = mcr_hand("147m258p369s12345z");
    let info = hand_efficiency(&hand, &Variant::mcr(), &ctx()).expect("应可分析");
    assert_eq!(info.distance, -1, "14 张互不重复无将应已和：{info:?}");
    let entries = info.discard_to_distance.as_ref().expect("已摸牌应有弃牌表");
    assert_eq!(entries.len(), 14, "每种可弃牌都应有子结果");
    for (discard, sub) in entries {
        assert_eq!(
            sub.distance, 0,
            "弃一张后 13 种不同牌应听牌：{discard} {sub:?}"
        );
        assert_eq!(
            sub.advance.len(),
            3,
            "弃牌后应有 3 种进张：{discard} {sub:?}"
        );
    }
}

#[test]
fn thirteen_with_one_pair_has_distance_one() {
    // 13 张但只有 12 种不同牌（1z 重复）。
    let hand = mcr_hand("147m258p369s11z2z3z");
    let info = no_pair_distance(&hand, &Variant::mcr(), &ctx()).expect("应可分析");
    assert_eq!(info.distance, 1, "重复牌只计 1 种：{info:?}");
    assert_eq!(info.structural_distance, 1);
}

#[test]
fn fourteen_with_one_pair_discards_duplicate_to_tenpai() {
    // 14 张、13 种不同牌（1z 成对）。
    let hand = mcr_hand("147m258p369s11z2z3z4z");
    let info = hand_efficiency(&hand, &Variant::mcr(), &ctx()).expect("应可分析");
    assert_eq!(info.distance, 0, "14 张有一对重复距离应为 0：{info:?}");
    let entries = info.discard_to_distance.as_ref().expect("已摸牌应有弃牌表");
    let discard_dup = entries
        .iter()
        .find(|(tile, _)| tile.to_string() == "1z")
        .expect("应有弃 1z 的子结果");
    assert_eq!(discard_dup.1.distance, 0, "弃重复牌后听牌");
    assert_eq!(
        advance_strings(&discard_dup.1.advance),
        vec!["5z", "6z", "7z"]
    );
}

#[test]
fn misaligned_suits_produce_no_no_pair_result() {
    // 1m2m3m 同花色内不满足 147/258/369 任一起始。
    let hand = mcr_hand("123m258p369s1234z");
    let result = no_pair_distance(&hand, &Variant::mcr(), &ctx());
    assert!(result.is_err(), "错位不应产出无将结果：{result:?}");
}

#[test]
fn riichi_and_sichuan_do_not_produce_no_pair() {
    for variant in [Variant::riichi(), Variant::sichuan()] {
        let hand = Hand::parse("147m258p369s12m", &variant.catalog)
            .unwrap_or_else(|error| panic!("应可解析：{error}"));
        let result = no_pair_distance(&hand, &variant, &ctx());
        assert!(result.is_err(), "{} 不应产出无将结果", variant.name);
    }
}

#[test]
fn no_pair_standalone_entry_matches_union_result() {
    let hand = mcr_hand("147m258p369s1234z");
    let union = hand_efficiency(&hand, &Variant::mcr(), &ctx()).expect("并集应可分析");
    let solo = no_pair_distance(&hand, &Variant::mcr(), &ctx()).expect("分项应可分析");
    assert_eq!(union.distance, solo.distance);
    assert_eq!(union.structural_distance, solo.structural_distance);
    assert_eq!(
        advance_strings(&union.advance),
        advance_strings(&solo.advance)
    );
    assert_eq!(union.advance_count, solo.advance_count);
}

#[test]
fn no_pair_wins_over_standard_form_when_lower() {
    // 标准形向听高于无将向听时，顶层 MUST 取无将。
    let hand = mcr_hand("147m258p369s1234z");
    let regular = mahjong_core::regular_distance(&hand, &Variant::mcr(), &ctx()).expect("标准形");
    let union = hand_efficiency(&hand, &Variant::mcr(), &ctx()).expect("并集");
    assert!(regular.distance > 0, "该手牌标准形应高于 0：{regular:?}");
    assert_eq!(union.distance, 0);
}

#[test]
fn melds_disable_no_pair_and_meld_efficiency_unaffected() {
    // 带一副露：无将不产出。
    let variant = Variant::mcr();
    let tiles = parse_tiles("147m258p369s1z").unwrap();
    let melds = vec![Meld::pung(Tile::parse("1p").unwrap())];
    let hand = Hand::new(tiles, melds, Vec::new());
    let result = no_pair_distance(&hand, &variant, &ctx());
    assert!(result.is_err(), "带副露不应产出无将结果：{result:?}");

    // meld_efficiency 不受无将影响，正常返回。
    let tiles = parse_tiles("8999m").unwrap();
    let hand = Hand::new(tiles, Vec::new(), Vec::new());
    let chance = Tile::parse("8m").unwrap();
    let info = meld_efficiency(
        &hand,
        chance,
        &variant,
        &ctx(),
        &MeldEfficiencyOptions::default(),
    )
    .expect("meld 效率应可计算");
    let _ = info.distance;
}
