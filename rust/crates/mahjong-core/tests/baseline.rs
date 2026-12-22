use mahjong_core::{
    hand_efficiency, parse_tiles, tiles_to_string, Hand, HandContext, Suit, Variant,
};

fn analyze(text: &str, variant: &Variant, ctx: &HandContext) -> mahjong_core::EfficiencyInfo {
    let hand = Hand::parse(text, &variant.catalog).expect("可解析手牌");
    hand_efficiency(&hand, variant, ctx).expect("可分析手牌")
}

fn advance_text(info: &mahjong_core::EfficiencyInfo) -> Vec<String> {
    let mut text: Vec<String> = info.advance.iter().map(|tile| tile.to_string()).collect();
    text.sort();
    text
}

#[test]
fn riichi_baseline_matches_existing_implementation() {
    let variant = Variant::riichi();
    let info = analyze("34568m235p68s", &variant, &HandContext::default());

    assert_eq!(info.distance, 2);
    assert_eq!(info.structural_distance, 2);
    assert_eq!(info.dead_tiles, 0);

    let mut expected: Vec<String> = parse_tiles("7m1p4p5p6s8s7s2p3p6m8m3m")
        .unwrap()
        .iter()
        .map(|tile| tile.to_string())
        .collect();
    expected.sort();
    assert_eq!(advance_text(&info), expected);
}

#[test]
fn four_copies_in_hand_raise_effective_shanten() {
    let variant = Variant::riichi();
    let info = analyze("111z222z333z4444z", &variant, &HandContext::default());

    assert_eq!(info.structural_distance, 0, "结构上已听牌");
    assert_eq!(info.distance, 1, "等待的第五张牌不存在");
    assert!(info.advance.is_empty());
}

#[test]
fn fourteen_tile_hand_is_complete() {
    let variant = Variant::riichi();
    let info = analyze("123m456m789m111p22s", &variant, &HandContext::default());

    assert_eq!(info.structural_distance, -1);
    assert_eq!(info.distance, -1);
    assert!(info.advance.is_empty());
}

#[test]
fn sichuan_catalog_never_offers_honor_advance() {
    let variant = Variant::sichuan();
    let info = analyze("123m456m789m11p23s", &variant, &HandContext::default());

    assert!(!info.advance.is_empty());
    assert!(
        info.advance
            .iter()
            .all(|tile| tile.kind().suit() != Suit::Honor),
        "108 张牌集不应产生字牌进张：{:?}",
        advance_text(&info)
    );
    assert!(info
        .advance
        .iter()
        .all(|tile| tile.kind().suit().is_suited()));

    assert!(Hand::parse("11z", &variant.catalog).is_err());
}

#[test]
fn lack_suit_counts_dead_tiles() {
    let variant = Variant::sichuan();
    let ctx = HandContext {
        lack_suit: Some(Suit::Bamboo),
    };

    let one_dead = analyze("123m456m789m123p1s", &variant, &ctx);
    assert_eq!(one_dead.dead_tiles, 1);
    assert_eq!(one_dead.structural_distance, 0);
    assert_eq!(one_dead.distance, 1);
    assert!(
        one_dead
            .advance
            .iter()
            .all(|tile| tile.kind().suit() != Suit::Bamboo),
        "缺门不应出现在进张中：{:?}",
        advance_text(&one_dead)
    );

    let four_dead = analyze("123m456m789m1234s", &variant, &ctx);
    assert_eq!(four_dead.dead_tiles, 4);
    assert_eq!(four_dead.structural_distance, 2);
    assert_eq!(four_dead.distance, 4);
}

#[test]
fn flowers_stay_out_of_shape_analysis() {
    let variant = Variant::mcr();
    let plain = analyze("123m456p789s1122z", &variant, &HandContext::default());

    let hand = Hand::parse("123m456p789s1122z", &variant.catalog)
        .unwrap()
        .with_flowers(parse_tiles("1f2f8f").unwrap());
    let with_flowers = hand_efficiency(&hand, &variant, &HandContext::default()).unwrap();

    assert_eq!(plain.distance, with_flowers.distance);
    assert_eq!(plain.structural_distance, with_flowers.structural_distance);
    assert_eq!(advance_text(&plain), advance_text(&with_flowers));
    assert!(with_flowers
        .advance
        .iter()
        .all(|tile| !tile.kind().is_flower()));
}

#[test]
fn tile_text_round_trip() {
    let tiles = parse_tiles("1m0p9s1z2f").unwrap();
    assert_eq!(tiles_to_string(&tiles), "1m0p9s1z2f");
}

#[test]
fn unsupported_variant_is_explicit() {
    let error = Variant::by_name("taiwan").unwrap_err();
    assert!(error.to_string().contains("尚未实现"));
}
