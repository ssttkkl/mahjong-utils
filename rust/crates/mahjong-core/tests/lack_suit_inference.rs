//! 川麻定缺推断：手牌（含副露）里张数最少的一门，并列按 `m` < `p` < `s`。

use mahjong_core::{parse_tiles, Hand, Meld, Suit, Variant};

fn parse_hand(text: &str) -> Hand {
    Hand::parse(text, &Variant::sichuan().catalog).expect("手牌应可解析")
}

#[test]
fn picks_the_fewest_suit() {
    // m 5 张、p 5 张、s 3 张：最少是 s。
    let hand = parse_hand("12345m12345p789s");
    assert_eq!(hand.infer_lack_suit().unwrap(), Some(Suit::Bamboo));
}

#[test]
fn ties_take_m_then_p_then_s() {
    // m、p、s 都是 5 张：并列取 m。
    let hand = parse_hand("12345m12345p67899s");
    assert_eq!(hand.infer_lack_suit().unwrap(), Some(Suit::Characters));

    // p 与 s 都是 3 张、m 6 张：并列取 p。
    let hand = parse_hand("123456m123p123s");
    assert_eq!(hand.infer_lack_suit().unwrap(), Some(Suit::Dots));

    // 三门一样多：取 m。
    let hand = parse_hand("123m456p789s");
    assert_eq!(hand.infer_lack_suit().unwrap(), Some(Suit::Characters));
}

#[test]
fn melds_count_toward_the_total() {
    let catalog = Variant::sichuan().catalog;
    let melds = vec![Meld::parse("111m").unwrap()];
    // 门清 p 6 张、s 2 张；加上 m 副露 3 张后，s 仍最少。
    let hand = Hand::parse("234p567p99s", &catalog)
        .unwrap()
        .with_melds(melds);
    assert_eq!(hand.infer_lack_suit().unwrap(), Some(Suit::Bamboo));
}

#[test]
fn honors_and_flowers_do_not_count() {
    let catalog = Variant::riichi().catalog;
    // 三门各 3 张，字牌 2 张不参与：并列取 m。
    let hand = Hand::parse("123m456p789s11z", &catalog).unwrap();
    assert_eq!(hand.infer_lack_suit().unwrap(), Some(Suit::Characters));
}

#[test]
fn empty_hand_has_nothing_to_infer() {
    let hand = Hand::new(Vec::new(), Vec::new(), Vec::new());
    assert_eq!(hand.infer_lack_suit().unwrap(), None);
}

#[test]
fn parsed_tiles_are_reusable() {
    assert_eq!(parse_tiles("123m").unwrap().len(), 3);
}
