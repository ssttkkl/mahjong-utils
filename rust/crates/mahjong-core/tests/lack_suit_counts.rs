//! 川麻定缺枚举的基础计数：手牌（含副露）每门数牌的张数，顺序 m、p、s。

use mahjong_core::{parse_tiles, Hand, Meld, Suit, Variant};

fn parse_hand(text: &str) -> Hand {
    Hand::parse(text, &Variant::sichuan().catalog).expect("手牌应可解析")
}

#[test]
fn counts_each_suited_suit() {
    let hand = parse_hand("123m456m789p11s22s");
    assert_eq!(hand.suit_counts().unwrap(), [6, 3, 4]);
}

#[test]
fn melds_count_toward_the_total() {
    let melds = vec![Meld::parse("111m").unwrap(), Meld::parse("9999p").unwrap()];
    let hand = parse_hand("234p567p99s").with_melds(melds);
    // m: 副露 3；p: 门清 6 + 杠 4；s: 2。
    assert_eq!(hand.suit_counts().unwrap(), [3, 10, 2]);
}

#[test]
fn honors_and_flowers_do_not_count() {
    let hand = Hand::parse("123m456p11z1f", &Variant::mcr().catalog).unwrap();
    assert_eq!(hand.suit_counts().unwrap(), [3, 3, 0]);
}

#[test]
fn empty_hand_counts_zero() {
    let hand = Hand::new(Vec::new(), Vec::new(), Vec::new());
    assert_eq!(hand.suit_counts().unwrap(), [0, 0, 0]);
}

#[test]
fn suit_order_is_m_p_s() {
    assert_eq!(Suit::SUITED, [Suit::Characters, Suit::Dots, Suit::Bamboo]);
    assert_eq!(parse_tiles("1m1p1s").unwrap().len(), 3);
}
