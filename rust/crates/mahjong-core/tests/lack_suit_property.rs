//! 定缺死牌的单调性：有效向听不低于结构向听，也不低于死牌张数。

use mahjong_core::{
    hand_efficiency, meld_efficiency, Error, Hand, HandContext, Meld, MeldEfficiencyOptions, Suit,
    Tile, Variant,
};

#[test]
fn dead_tiles_never_lower_effective_shanten() {
    let variant = Variant::sichuan();
    // 3n+1 张：有效向听为 max(结构向听, 死牌数)。3n+2 张的顶层取弃牌最小值，单独校验。
    for dead in [0usize, 3] {
        let base = "123m456m789m1p";
        let mut text = String::from(base);
        for _ in 0..dead {
            text.push_str("1s");
        }
        let hand = Hand::parse(&text, &variant.catalog).unwrap();
        let ctx = HandContext {
            lack_suit: Some(Suit::Bamboo),
        };
        let info = hand_efficiency(&hand, &variant, &ctx).unwrap();

        assert_eq!(info.dead_tiles as usize, dead, "{text}");
        assert!(info.distance >= info.structural_distance, "{text}");
        assert_eq!(
            info.distance,
            info.structural_distance.max(dead as i8),
            "有效向听应为 max(结构向听, 死牌数)：{text}"
        );
        assert!(
            !info
                .advance
                .iter()
                .any(|tile| tile.kind().suit() == Suit::Bamboo),
            "进张不得包含缺门花色：{text}"
        );
    }
}

#[test]
fn fourteen_tile_shanten_equals_min_discard() {
    let variant = Variant::sichuan();
    let hand = Hand::parse("123m456m789m1111s2p", &variant.catalog).unwrap();
    let ctx = HandContext {
        lack_suit: Some(Suit::Bamboo),
    };
    let info = hand_efficiency(&hand, &variant, &ctx).unwrap();

    let discards = info.discard_to_distance.as_ref().expect("14 张应有弃牌表");
    let min = discards.iter().map(|(_, sub)| sub.distance).min().unwrap();
    assert_eq!(info.distance, min, "顶层向听应等于弃牌表最小值");
    assert!(info.distance >= info.structural_distance);
}

#[test]
fn meld_in_lack_suit_is_rejected() {
    let variant = Variant::sichuan();
    let hand = Hand::parse("123m456m789m11p", &variant.catalog)
        .expect("手牌应可解析")
        .with_melds(vec![Meld::pung(Tile::parse("1s").expect("牌张应可解析"))]);
    let ctx = HandContext {
        lack_suit: Some(Suit::Bamboo),
    };

    assert_eq!(
        hand_efficiency(&hand, &variant, &ctx),
        Err(Error::LackSuitInMeld(Suit::Bamboo)),
        "副露含缺门花色应直接拒绝，不能当作有效面子"
    );
}

#[test]
fn furo_chance_in_lack_suit_cannot_be_called_or_ronned() {
    let variant = Variant::sichuan();
    let hand = Hand::parse("123m456m789p11s22p", &variant.catalog).expect("手牌应可解析");
    let ctx = HandContext {
        lack_suit: Some(Suit::Bamboo),
    };

    let info = meld_efficiency(
        &hand,
        Tile::parse("1s").expect("牌张应可解析"),
        &variant,
        &ctx,
        &MeldEfficiencyOptions::default(),
    )
    .expect("缺门机会牌不应报错");

    assert!(!info.can_discard_win, "缺门牌不能荣和");
    assert!(info.chows.is_empty(), "缺门牌不能吃");
    assert!(info.pungs.is_none(), "缺门牌不能碰");
    assert!(info.open_kongs.is_none(), "缺门牌不能明杠");
    assert!(info.distance >= 0, "不能返回已和牌的 -1");
    assert_eq!(
        info.distance,
        info.pass.as_ref().expect("应保留不副露结果").distance
    );
}
