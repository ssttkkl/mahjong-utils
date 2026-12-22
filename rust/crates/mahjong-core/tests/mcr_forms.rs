//! 国标新和牌形的核心类型契约：组合龙顺子、无将分解、无待牌。

use mahjong_core::decompose::{KnittedStraight, MeldSlotKind};
use mahjong_core::{
    parse_tiles, winning_shapes, Decomposition, Hand, HandContext, Meld, MeldSlot, MeldSource,
    Tile, TileKind, Variant, Wait,
};

fn tiles(text: &str) -> Vec<Tile> {
    parse_tiles(text).unwrap()
}

fn slot(kind: MeldSlotKind, text: &str) -> MeldSlot {
    MeldSlot {
        kind,
        tile: Tile::parse(text).unwrap(),
        source: MeldSource::Concealed,
    }
}

#[test]
fn knitted_chow_expands_three_ranks() {
    let knitted = slot(MeldSlotKind::KnittedChow, "1m");
    assert_eq!(
        knitted
            .tiles()
            .iter()
            .map(|tile| tile.to_string())
            .collect::<Vec<_>>(),
        vec!["1m", "4m", "7m"]
    );
    assert_eq!(knitted.tile_count(), 3);

    for (start, expect) in [
        ("2p", vec!["2p", "5p", "8p"]),
        ("3s", vec!["3s", "6s", "9s"]),
    ] {
        let expanded: Vec<String> = slot(MeldSlotKind::KnittedChow, start)
            .tiles()
            .iter()
            .map(|tile| tile.to_string())
            .collect();
        assert_eq!(expanded, expect);
    }
}

#[test]
fn knitted_chow_is_sequence_but_not_chow() {
    let knitted = slot(MeldSlotKind::KnittedChow, "1m");
    assert!(!knitted.is_chow(), "组合龙顺子不是普通顺子");
    assert!(knitted.is_sequence(), "组合龙顺子仍属顺子面子");
    assert!(!knitted.is_pung());
    assert!(!knitted.is_kong());

    let chow = slot(MeldSlotKind::Chow, "1m");
    assert!(chow.is_chow());
    assert!(chow.is_sequence());
}

#[test]
fn knitted_chow_cannot_be_declared_as_meld() {
    for text in ["147m", "258p", "369s"] {
        assert!(
            Meld::parse(text).is_err(),
            "{text} 不能声明为副露，组合龙顺子只存在于和牌视图"
        );
    }
}

#[test]
fn meld_slot_kind_maps_from_meld_kind() {
    assert_eq!(
        MeldSlotKind::from_meld(mahjong_core::MeldKind::Chow),
        MeldSlotKind::Chow
    );
    assert_eq!(
        MeldSlotKind::from_meld(mahjong_core::MeldKind::Pung),
        MeldSlotKind::Pung
    );
    assert_eq!(
        MeldSlotKind::from_meld(mahjong_core::MeldKind::Kong),
        MeldSlotKind::Kong
    );
    assert_eq!(
        MeldSlotKind::from_meld(mahjong_core::MeldKind::ConcealedKong),
        MeldSlotKind::ConcealedKong
    );
}

#[test]
fn knitted_straight_detects_six_permutations() {
    // 三花色 147/258/369 不错位的唯一映射。
    let straight = KnittedStraight::detect(&tiles("147m258p369s")).unwrap();
    assert_eq!(straight.start_of(mahjong_core::Suit::Characters), Some(1));
    assert_eq!(straight.start_of(mahjong_core::Suit::Dots), Some(2));
    assert_eq!(straight.start_of(mahjong_core::Suit::Bamboo), Some(3));
    assert!(KnittedStraight::is_complete(&tiles("147m258p369s")));

    // 错位：147m + 147p 不能同时成立。
    assert!(KnittedStraight::detect(&tiles("147m147p369s")).is_none());
    // 未集齐九张不算组合龙。
    assert!(!KnittedStraight::is_complete(&tiles("147m258p3s")));
}

#[test]
fn no_pair_decomposition_has_no_pair() {
    let variant = Variant::mcr();
    let hand = Hand::parse("147m258p369s12345z", &variant.catalog).unwrap();
    let winning_tile = Tile::parse("5z").unwrap();
    assert_eq!(hand.tiles().len(), 14);
    let shapes =
        winning_shapes(&hand, winning_tile, true, &variant, &HandContext::default()).unwrap();
    let no_pair = shapes
        .iter()
        .find(|shape| matches!(shape.decomposition, Decomposition::NoPair { .. }))
        .expect("国标应产出无将和牌形");
    assert_eq!(no_pair.pair(), None);
    assert!(no_pair.melds().is_empty());
    assert_eq!(no_pair.wait, Wait::NoWait);
    assert_eq!(no_pair.all_tiles().len(), 14);
    assert!(!no_pair.decomposition.is_standard());
    assert!(no_pair.decomposition.is_no_pair());
}

#[test]
fn riichi_never_produces_no_pair() {
    let variant = Variant::riichi();
    let hand = Hand::parse("147m258p369s12345z", &variant.catalog).unwrap();
    let winning_tile = Tile::parse("5z").unwrap();
    let shapes =
        winning_shapes(&hand, winning_tile, true, &variant, &HandContext::default()).unwrap();
    assert!(
        shapes
            .iter()
            .all(|shape| !matches!(shape.decomposition, Decomposition::NoPair { .. })),
        "日麻不应产出无将和牌形"
    );
}

#[test]
fn chow_starts_excludes_knitted_chow() {
    let variant = Variant::mcr();
    let hand = Hand::parse("147m258p369s234m55m", &variant.catalog).unwrap();
    let winning_tile = Tile::parse("5m").unwrap();
    let shapes =
        winning_shapes(&hand, winning_tile, true, &variant, &HandContext::default()).unwrap();
    let knitted = shapes
        .iter()
        .find(|shape| {
            shape
                .melds()
                .iter()
                .any(|meld| meld.kind == MeldSlotKind::KnittedChow)
        })
        .expect("国标应产出组合龙标准形分解");
    // 组合龙三副 + 普通顺子 234m；普通顺子查询只返回 234m。
    assert_eq!(knitted.chow_starts().len(), 1);
    assert_eq!(knitted.melds().len(), 4);
    assert_eq!(knitted.all_tiles().len(), 14);
}

#[test]
fn knitted_chow_wait_is_no_wait() {
    let variant = Variant::mcr();
    // 和牌张 4m 落在组合龙 147m 内。
    let hand = Hand::parse("147m258p369s234m55m", &variant.catalog).unwrap();
    let winning_tile = Tile::parse("4m").unwrap();
    let shapes =
        winning_shapes(&hand, winning_tile, true, &variant, &HandContext::default()).unwrap();
    let matched: Vec<Wait> = shapes
        .iter()
        .filter(|shape| {
            shape
                .melds()
                .iter()
                .any(|meld| meld.kind == MeldSlotKind::KnittedChow)
        })
        .map(|shape| shape.wait)
        .collect();
    assert!(!matched.is_empty(), "应产出组合龙分解");
    assert!(
        matched.iter().all(|wait| *wait == Wait::NoWait),
        "和牌张落在组合龙内时不得计边张/坎张/单钓将，实际 {matched:?}"
    );
}

#[test]
fn winning_tile_outside_knitted_keeps_normal_wait() {
    let variant = Variant::mcr();
    // 和牌张 5m 完成 55m 将牌 → 单钓将。
    let hand = Hand::parse("147m258p369s234m55m", &variant.catalog).unwrap();
    let winning_tile = Tile::parse("5m").unwrap();
    let shapes =
        winning_shapes(&hand, winning_tile, true, &variant, &HandContext::default()).unwrap();
    let waits: Vec<Wait> = shapes
        .iter()
        .filter(|shape| {
            shape
                .melds()
                .iter()
                .any(|meld| meld.kind == MeldSlotKind::KnittedChow)
        })
        .map(|shape| shape.wait)
        .collect();
    assert!(waits.contains(&Wait::Pair), "实际 {waits:?}");
}

#[test]
fn mcr_variant_declares_no_pair_and_knitted() {
    let mcr = Variant::mcr();
    assert!(mcr.forms.contains(&mahjong_core::Form::NoPair));
    assert!(mcr.supports_knitted_straight);
    assert!(!Variant::riichi()
        .forms
        .contains(&mahjong_core::Form::NoPair));
    assert!(!Variant::riichi().supports_knitted_straight);
    assert!(!Variant::sichuan()
        .forms
        .contains(&mahjong_core::Form::NoPair));
    assert!(!Variant::sichuan().supports_knitted_straight);
}

#[test]
fn misaligned_suited_tiles_are_rejected() {
    // 148p 不落在任一 147/258/369 映射上。
    let straight = KnittedStraight::detect(&tiles("147m148p369s"));
    assert!(straight.is_none(), "错位的序数牌不能构成组合龙映射");
    // 字牌不参与映射，全不靠可以带字牌。
    let with_honors = KnittedStraight::detect(&tiles("147m258p369s1z2z3z"));
    assert!(with_honors.is_some(), "字牌应被忽略：{:?}", with_honors);
    let _ = TileKind::from_parts(mahjong_core::Suit::Honor, 1).unwrap();
}

fn mcr_shapes(text: &str, winning_tile: &str) -> Vec<mahjong_core::WinningShape> {
    let variant = Variant::mcr();
    let hand = Hand::parse(text, &variant.catalog).unwrap();
    let winning_tile = Tile::parse(winning_tile).unwrap();
    winning_shapes(&hand, winning_tile, true, &variant, &HandContext::default()).unwrap()
}

#[test]
fn all_legal_decompositions_are_retained() {
    // 111222333m 既可拆成三刻子也可拆成三顺子，不得只返回第一个。
    let shapes = mcr_shapes("111222333m456p55z", "5z");
    assert!(shapes.len() > 1, "应保留全部合法分解：{}", shapes.len());
}

#[test]
fn knitted_standard_decomposition_shape() {
    // 4.2.1：147m258p369s + 234m + 55m（和 5m）产出 3 个 KnittedChow + 1 普通顺子 + 将牌。
    let shapes = mcr_shapes("147m258p369s234m55m", "5m");
    let knitted = shapes
        .iter()
        .find(|shape| {
            shape
                .melds()
                .iter()
                .filter(|meld| meld.kind == MeldSlotKind::KnittedChow)
                .count()
                == 3
        })
        .expect("应产出组合龙标准形");
    assert_eq!(knitted.melds().len(), 4);
    assert_eq!(knitted.pair(), Some(Tile::parse("5m").unwrap()));
    assert_eq!(knitted.all_tiles().len(), 14);
}

#[test]
fn no_pair_thirteen_plus_winning_tile() {
    let shapes = mcr_shapes("147m258p369s1234z", "5z");
    assert!(shapes.iter().any(|shape| shape.decomposition.is_no_pair()));
}

#[test]
fn no_pair_rejects_duplicates_and_misaligned_suits() {
    // 14 张内有重复牌。
    assert!(!mcr_shapes("147m258p369s1233z", "3z")
        .iter()
        .any(|shape| shape.decomposition.is_no_pair()));
    // 万 1/3/4/6/7/9 不落在任一 147/258/369 映射。
    assert!(!mcr_shapes("147m369m258p12345z", "5z")
        .iter()
        .any(|shape| shape.decomposition.is_no_pair()));
}

#[test]
fn seven_honors_no_pair_is_produced() {
    // 七星不靠：七种字牌齐全 + 7 张合法序数牌。
    let shapes = mcr_shapes("147m258p3s1234567z", "7z");
    assert!(shapes.iter().any(|shape| shape.decomposition.is_no_pair()));
}
