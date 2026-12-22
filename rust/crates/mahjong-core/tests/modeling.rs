use mahjong_core::{parse_tiles, Hand, HandContext, Meld, Suit, Tile, Variant};

fn tile(text: &str) -> Tile {
    Tile::parse(text).unwrap()
}

#[test]
fn deck_composition_of_each_variant() {
    let riichi = Variant::riichi();
    let sichuan = Variant::sichuan();
    let mcr = Variant::mcr();

    assert_eq!(riichi.catalog.total_tiles(), 136);
    assert_eq!(sichuan.catalog.total_tiles(), 108);
    assert_eq!(mcr.catalog.total_tiles(), 144);

    assert_eq!(riichi.catalog.kinds().len(), 34);
    assert_eq!(sichuan.catalog.kinds().len(), 27);
    assert_eq!(mcr.catalog.kinds().len(), 42);
    assert_eq!(mcr.catalog.flower_kinds().count(), 8);
}

#[test]
fn sichuan_rejects_honors_and_flowers() {
    let sichuan = Variant::sichuan();
    assert!(Hand::parse("11z", &sichuan.catalog).is_err());
    assert!(Hand::parse("1f", &sichuan.catalog).is_err());

    let hand = Hand::parse("123m456m789m11p", &sichuan.catalog).unwrap();
    assert!(sichuan.validate(&hand).is_ok());
}

#[test]
fn mcr_accepts_flowers_and_enforces_one_copy_each() {
    let mcr = Variant::mcr();
    let hand = Hand::parse("123m456p789s11z", &mcr.catalog)
        .unwrap()
        .with_flowers(parse_tiles("1f2f").unwrap());
    assert!(mcr.validate(&hand).is_ok());

    let duplicated = hand.clone().with_flowers(parse_tiles("1f1f").unwrap());
    assert!(mcr.validate(&duplicated).is_err(), "每种花牌只有一张");
}

#[test]
fn riichi_rejects_flowers() {
    let riichi = Variant::riichi();
    let hand = Hand::parse("123m456p789s11z", &riichi.catalog)
        .unwrap()
        .with_flowers(parse_tiles("1f").unwrap());
    assert!(riichi.validate(&hand).is_err());
}

#[test]
fn meld_composition_is_validated() {
    let riichi = Variant::riichi();

    assert!(Meld::chow(tile("1m")).validate(&riichi.catalog).is_ok());
    assert!(Meld::chow(tile("7m")).validate(&riichi.catalog).is_ok());
    assert!(Meld::chow(tile("8m")).validate(&riichi.catalog).is_err());
    assert!(Meld::chow(tile("1z")).validate(&riichi.catalog).is_err());
    assert!(Meld::pung(tile("5p")).validate(&riichi.catalog).is_ok());
    assert!(Meld::kong(tile("5p")).validate(&riichi.catalog).is_ok());
    assert!(Meld::concealed_kong(tile("5p"))
        .validate(&riichi.catalog)
        .is_ok());
}

#[test]
fn hand_rejects_malformed_meld() {
    let variant = Variant::riichi();
    let hand = Hand::parse("123m456m789m11p", &variant.catalog)
        .unwrap()
        .with_melds(vec![Meld::chow(tile("8m"))]);
    assert!(variant.validate(&hand).is_err());
}

#[test]
fn lack_suit_is_sichuan_only() {
    let sichuan = Variant::sichuan();
    let riichi = Variant::riichi();
    let mcr = Variant::mcr();

    assert!(sichuan.validate_lack_suit(Some(Suit::Bamboo)).is_ok());
    assert!(sichuan.validate_lack_suit(None).is_ok());
    assert!(riichi.validate_lack_suit(Some(Suit::Bamboo)).is_err());
    assert!(mcr.validate_lack_suit(Some(Suit::Bamboo)).is_err());
    assert!(
        sichuan.validate_lack_suit(Some(Suit::Honor)).is_err(),
        "字牌不在川麻牌集中"
    );
}

#[test]
fn shanten_rejects_unsupported_lack_suit() {
    let riichi = Variant::riichi();
    let hand = Hand::parse("34568m235p68s", &riichi.catalog).unwrap();
    let ctx = HandContext {
        lack_suit: Some(Suit::Bamboo),
    };
    assert!(mahjong_core::hand_efficiency(&hand, &riichi, &ctx).is_err());
}

#[test]
fn hand_size_is_rule_driven() {
    let sichuan = Variant::sichuan();
    let too_many = Hand::parse("123m456m789m123p123s", &sichuan.catalog).unwrap();
    assert!(sichuan.validate(&too_many).is_err(), "15 张超过手牌上限");
}

#[test]
fn kan_hand_uses_normalized_tile_count() {
    let riichi = Variant::riichi();
    let hand = Hand::parse("123m456m789m11p", &riichi.catalog)
        .unwrap()
        .with_melds(vec![Meld::kong(tile("5s"))]);

    assert_eq!(hand.tile_count(), 15, "物理张数包含杠的第 4 张");
    assert_eq!(hand.normalized_tile_count(), 14);
    assert!(
        riichi.validate(&hand).is_ok(),
        "含杠的 14 张规范手牌必须合法"
    );

    let info = mahjong_core::hand_efficiency(&hand, &riichi, &HandContext::default()).unwrap();
    assert_eq!(info.distance, -1);

    let shapes =
        mahjong_core::winning_shapes(&hand, tile("1p"), false, &riichi, &HandContext::default())
            .unwrap();
    assert!(!shapes.is_empty(), "含杠的和牌必须产出和牌形");
}

#[test]
fn flower_text_enters_flower_channel() {
    let mcr = Variant::mcr();
    let hand = Hand::parse("123m456p789s11z1f", &mcr.catalog).unwrap();
    assert_eq!(hand.tiles().len(), 11);
    assert_eq!(hand.flowers().len(), 1);
    assert_eq!(hand.tile_count(), 11);
    assert!(mcr.validate(&hand).is_ok());

    let fourteen = Hand::parse("123m456p789s11122z", &mcr.catalog)
        .unwrap()
        .with_flowers(parse_tiles("1f2f").unwrap());
    assert_eq!(fourteen.tile_count(), 14);
    assert_eq!(fourteen.flowers().len(), 2);
    assert!(mcr.validate(&fourteen).is_ok(), "花牌不增加手牌张数");
}

#[test]
fn requires_lack_suit_is_declared_by_variant() {
    assert!(Variant::sichuan().supports_lack_suit);
    assert!(Variant::sichuan().requires_lack_suit);
    assert!(!Variant::riichi().requires_lack_suit);
    assert!(!Variant::mcr().requires_lack_suit);
}

#[test]
fn dragon_and_wind_sets_follow_catalog() {
    let riichi = Variant::riichi();
    assert_eq!(riichi.catalog.dragon_kinds().count(), 3);
    assert_eq!(riichi.catalog.wind_kinds().count(), 4);

    let sichuan = Variant::sichuan();
    assert_eq!(sichuan.catalog.dragon_kinds().count(), 0);
    assert_eq!(sichuan.catalog.wind_kinds().count(), 0);
}

#[test]
fn meld_expansion_rejects_invalid_chi() {
    assert!(Meld::chow(tile("1f")).tiles().is_err());
    assert!(Meld::chow(tile("8m")).tiles().is_err());
    assert!(Meld::chow(tile("7z")).tiles().is_err());
    assert_eq!(Meld::chow(tile("3m")).tiles().unwrap().len(), 3);
}

#[test]
fn hora_rejects_agari_not_in_fourteen_tiles() {
    let riichi = Variant::riichi();
    // 14 张手牌不含 9s，和牌张必须是手中已有的牌。
    let hand = Hand::parse("123m456m789p11z234s", &riichi.catalog).unwrap();
    let error =
        mahjong_core::winning_shapes(&hand, tile("9s"), false, &riichi, &HandContext::default())
            .unwrap_err();
    assert_eq!(error, mahjong_core::Error::WinningTileNotInHand(tile("9s")));
}
