//! 川麻定缺枚举：和牌照候选筛选，向听三门取最优，显式优先。

use std::cmp::Reverse;

use mahjong_core::{
    parse_tiles, EfficiencyInfo, Error, Hand, HandContext, MeldEfficiencyOptions, Suit, Tile,
    Variant,
};
use mahjong_variants::{
    hand_efficiency_with_config, hand_efficiency_with_lack_enumeration,
    meld_efficiency_with_config, meld_efficiency_with_lack_enumeration, winning_hand_with_config,
    winning_hand_with_variant, ConfigValue, LackSuitSource, RuleConfig, RuleConfigPatch,
    WinningHand, WinningHandArgs,
};

fn config() -> RuleConfig {
    RuleConfig::by_preset("sichuan-chengdu").unwrap()
}

fn winning_args(tiles: &'static [Tile], winning: &str) -> WinningHandArgs<'static> {
    WinningHandArgs::new(
        tiles,
        Box::leak(Vec::new().into_boxed_slice()),
        Tile::parse(winning).unwrap(),
        false,
    )
}

fn analyze(text: &str, winning: &str) -> WinningHand {
    let tiles: &'static [Tile] = Box::leak(parse_tiles(text).unwrap().into_boxed_slice());
    winning_hand_with_variant(&Variant::sichuan(), &winning_args(tiles, winning)).unwrap()
}

fn fields(hand: &WinningHand) -> (u16, u16, Option<u8>, Option<mahjong_core::Points>) {
    (hand.fan, hand.counted_fan, hand.minipoints, hand.points)
}

#[test]
fn winning_takes_the_only_cleared_suit() {
    let hand = analyze("123m456m789m123p11p", "1p");
    assert_eq!(hand.inputs.lack_suit, Some(Suit::Bamboo));
    assert_eq!(
        hand.inputs.lack_suit_source,
        Some(LackSuitSource::Enumerated)
    );
    assert_eq!(hand.inputs.lack_suit_candidates, vec![Suit::Bamboo]);
    assert_eq!(hand.fan, 1);
}

#[test]
fn single_suit_hand_dedupes_two_candidates() {
    let hand = analyze("123m234m456m789m11m", "1m");
    // 手牌只含万子：`p` 与 `s` 都满足，按 m < p < s 采用 `p`。
    assert_eq!(hand.inputs.lack_suit, Some(Suit::Dots));
    assert_eq!(
        hand.inputs.lack_suit_source,
        Some(LackSuitSource::Enumerated)
    );
    assert_eq!(
        hand.inputs.lack_suit_candidates,
        vec![Suit::Dots, Suit::Bamboo]
    );
}

#[test]
fn three_suits_have_no_solution() {
    let tiles: &'static [Tile] = Box::leak(
        parse_tiles("123m456m456p789s55p")
            .unwrap()
            .into_boxed_slice(),
    );
    let error =
        winning_hand_with_variant(&Variant::sichuan(), &winning_args(tiles, "5p")).unwrap_err();
    match error {
        Error::NoLackSuitSolution { counts } => assert_eq!(counts, [6, 5, 3]),
        other => panic!("应返回缺一门无解，实际 {other:?}"),
    }
    let message = error.to_string();
    for text in ["m 6 张", "p 5 张", "s 3 张", "定缺 m", "定缺 p", "定缺 s"] {
        assert!(message.contains(text), "{message}");
    }
}

#[test]
fn explicit_lack_suit_wins() {
    let tiles: &'static [Tile] = Box::leak(
        parse_tiles("123m456m789m123p11p")
            .unwrap()
            .into_boxed_slice(),
    );
    let explicit = winning_hand_with_variant(
        &Variant::sichuan(),
        &winning_args(tiles, "1p").with_lack_suit(Some(Suit::Bamboo)),
    )
    .unwrap();
    assert_eq!(
        explicit.inputs.lack_suit_source,
        Some(LackSuitSource::Explicit)
    );
    assert!(explicit.inputs.lack_suit_candidates.is_empty());

    let enumerated = analyze("123m456m789m123p11p", "1p");
    assert_eq!(fields(&explicit), fields(&enumerated));
    assert_eq!(explicit.pattern_ids(), enumerated.pattern_ids());
    assert_eq!(explicit.counted_fan, enumerated.counted_fan);
    assert_eq!(explicit.has_limit, enumerated.has_limit);
}

#[test]
fn non_sichuan_does_not_enumerate() {
    let tiles: &'static [Tile] = Box::leak(
        parse_tiles("123m456p789s111z22z")
            .unwrap()
            .into_boxed_slice(),
    );
    let args = WinningHandArgs::new(tiles, &[], Tile::parse("2z").unwrap(), false);
    let hand = winning_hand_with_variant(&Variant::mcr(), &args).unwrap();
    assert_eq!(hand.inputs.lack_suit, None);
    assert_eq!(hand.inputs.lack_suit_source, None);
    assert!(hand.inputs.lack_suit_candidates.is_empty());
}

fn better(a: &EfficiencyInfo, b: &EfficiencyInfo) -> bool {
    (a.distance, Reverse(a.advance_count), a.structural_distance)
        < (b.distance, Reverse(b.advance_count), b.structural_distance)
}

#[test]
fn hand_efficiency_takes_the_best_of_three() {
    let tiles: &'static [Tile] = Box::leak(
        parse_tiles("123m456m789p11s22p")
            .unwrap()
            .into_boxed_slice(),
    );
    let hand = Hand::new(tiles.to_vec(), Vec::new(), Vec::new());
    let (enumerated, choice) =
        hand_efficiency_with_lack_enumeration(&hand, &config(), None).unwrap();
    assert_eq!(choice.source, Some(LackSuitSource::Enumerated));
    assert_eq!(choice.suit, Some(Suit::Bamboo));

    let mut best: Option<(EfficiencyInfo, Suit)> = None;
    for suit in Suit::SUITED {
        let info = hand_efficiency_with_config(
            &hand,
            &config(),
            &HandContext {
                lack_suit: Some(suit),
            },
        )
        .unwrap();
        if best
            .as_ref()
            .is_none_or(|(current, _)| better(&info, current))
        {
            best = Some((info, suit));
        }
    }
    let (best_info, _) = best.unwrap();
    assert_eq!(enumerated, best_info);
}

#[test]
fn explicit_hand_efficiency_matches_single_run() {
    let tiles: &'static [Tile] = Box::leak(
        parse_tiles("123m456m789p11s22p")
            .unwrap()
            .into_boxed_slice(),
    );
    let hand = Hand::new(tiles.to_vec(), Vec::new(), Vec::new());
    let (explicit, choice) =
        hand_efficiency_with_lack_enumeration(&hand, &config(), Some(Suit::Bamboo)).unwrap();
    assert_eq!(choice.source, Some(LackSuitSource::Explicit));
    assert!(choice.candidates.is_empty());
    let single = hand_efficiency_with_config(
        &hand,
        &config(),
        &HandContext {
            lack_suit: Some(Suit::Bamboo),
        },
    )
    .unwrap();
    assert_eq!(explicit, single);
}

#[test]
fn meld_efficiency_takes_the_best_of_three() {
    let tiles: &'static [Tile] = Box::leak(parse_tiles("3467m119p").unwrap().into_boxed_slice());
    let hand = Hand::new(tiles.to_vec(), Vec::new(), Vec::new());
    let chance = Tile::parse("5m").unwrap();
    let options = MeldEfficiencyOptions::default();
    let (enumerated, choice) =
        meld_efficiency_with_lack_enumeration(&hand, chance, &config(), &options, None).unwrap();
    assert_eq!(choice.source, Some(LackSuitSource::Enumerated));

    let mut best: Option<(mahjong_core::MeldEfficiency, Suit)> = None;
    for suit in Suit::SUITED {
        let info = meld_efficiency_with_config(
            &hand,
            chance,
            &config(),
            &HandContext {
                lack_suit: Some(suit),
            },
            &options,
        )
        .unwrap();
        let rank = |value: &mahjong_core::MeldEfficiency| {
            (
                value.distance,
                Reverse(
                    value
                        .pass
                        .as_ref()
                        .map(|pass| pass.advance_count)
                        .unwrap_or(0),
                ),
                value.structural_distance,
            )
        };
        if best
            .as_ref()
            .is_none_or(|(current, _)| rank(&info) < rank(current))
        {
            best = Some((info, suit));
        }
    }
    let (best_info, best_suit) = best.unwrap();
    assert_eq!(enumerated, best_info);
    assert_eq!(choice.suit, Some(best_suit));
}

#[test]
fn explicit_meld_efficiency_matches_single_run() {
    let tiles: &'static [Tile] = Box::leak(parse_tiles("3467m119p").unwrap().into_boxed_slice());
    let hand = Hand::new(tiles.to_vec(), Vec::new(), Vec::new());
    let chance = Tile::parse("5m").unwrap();
    let options = MeldEfficiencyOptions::default();
    let (explicit, choice) =
        meld_efficiency_with_lack_enumeration(&hand, chance, &config(), &options, Some(Suit::Dots))
            .unwrap();
    assert_eq!(choice.source, Some(LackSuitSource::Explicit));
    let single = meld_efficiency_with_config(
        &hand,
        chance,
        &config(),
        &HandContext {
            lack_suit: Some(Suit::Dots),
        },
        &options,
    )
    .unwrap();
    assert_eq!(explicit, single);
}

#[test]
fn requires_lack_suit_metadata_does_not_change_enumeration() {
    let tiles: &'static [Tile] = Box::leak(
        parse_tiles("123m456m789p11s22p")
            .unwrap()
            .into_boxed_slice(),
    );
    let hand = Hand::new(tiles.to_vec(), Vec::new(), Vec::new());
    let on = config();
    let mut off = config();
    off.apply(&RuleConfigPatch::overrides(&[(
        "structural.requires_lack_suit",
        ConfigValue::Bool(false),
    )]))
    .unwrap();
    assert!(on.variant().requires_lack_suit);
    assert!(!off.variant().requires_lack_suit);

    let (info_on, choice_on) = hand_efficiency_with_lack_enumeration(&hand, &on, None).unwrap();
    let (info_off, choice_off) = hand_efficiency_with_lack_enumeration(&hand, &off, None).unwrap();
    assert_eq!(info_on, info_off);
    assert_eq!(choice_on, choice_off);
}

#[test]
fn requires_lack_suit_metadata_does_not_disable_winning_enumeration() {
    let tiles: &'static [Tile] = Box::leak(
        parse_tiles("123m456m456p789s55p")
            .unwrap()
            .into_boxed_slice(),
    );
    let mut off = config();
    off.apply(&RuleConfigPatch::overrides(&[(
        "structural.requires_lack_suit",
        ConfigValue::Bool(false),
    )]))
    .unwrap();
    let error = winning_hand_with_config(&winning_args(tiles, "5p"), &off).unwrap_err();
    assert!(
        matches!(error, Error::NoLackSuitSolution { .. }),
        "{error:?}"
    );
}
