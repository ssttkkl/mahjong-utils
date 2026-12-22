//! 冻结实现参照：Kotlin `mahjong-utils/src/commonMain/kotlin/mahjongutils/models/Furo.kt`。
//!
//! Kotlin 的 `commonTest` 没有 `TestFuro`，本文件的期望值取自：
//!
//! - `Furo.parse(text, ankan)` 的判定顺序（三张同种为碰、三张同花色连续为吃、
//!   四张同种为明杠或暗杠、`0dd0t` 恒为暗杠）；
//! - `Furo.toString()` 的文本形式（吃为最小牌、碰与明杠重复数字、暗杠为 `0dd0t`）；
//! - `openspec/specs/tile-model/spec.md` 的「暗杠文本」场景：`0550m` 展开为 4 张 `5m`；
//! - Kotlin 测试中实际出现的 `Furo("...")` 语料（`TestYaku`、`TestYakuman`、
//!   `TestArgsValidation`、`TestWinningHand` 等）。
//!
//! Kotlin 侧的映射：
//!
//! | Kotlin | Rust | 文本 |
//! |--------|------|------|
//! | `Chi(Tile["1m"])` | `Meld::chow(tile("1m"))` | `123m` |
//! | `Pon(Tile["1z"])` | `Meld::pung(tile("1z"))` | `111z` |
//! | `Kan(Tile["1z"])` | `Meld::kong(tile("1z"))` | `1111z` |
//! | `Ankan(Tile["1z"])` | `Meld::concealed_kong(tile("1z"))` | `0110z` |
//!
//! 赤五的数字位在文本里写作 `0`：碰为 `000m`，暗杠为 `0000m`；吃的首位用 `Tile.num`、
//! 后两位用 `realNum`，因此 `0m` 起头的吃写作 `067m`。这与 Kotlin 的 `Furo.toString()`
//! 逐字符一致。

use mahjong_core::{parse_tiles, Error, Meld, MeldKind, Suit, Tile};

/// 单张牌的文本，例如 `1m`、`0p`、`7z`。
fn tile(text: &str) -> Tile {
    let tiles = parse_tiles(text).expect("牌文本应可解析");
    assert_eq!(1, tiles.len(), "{text} 应为单张牌");
    tiles[0]
}

/// Kotlin `Tile.allExcludeAkaDora` 的 34 个牌种。
fn kinds() -> Vec<(Suit, u8)> {
    let mut out = Vec::new();
    for suit in Suit::SUITED {
        for rank in 1..=9 {
            out.push((suit, rank));
        }
    }
    for rank in 1..=7 {
        out.push((Suit::Honor, rank));
    }
    out
}

/// Kotlin `Furo.parse(text)`：非法组合必须返回 `Error::InvalidMeld`。
fn assert_invalid_meld(text: &str) {
    match Meld::parse(text) {
        Ok(meld) => panic!("{text} 不应解析为副露，实际得到 {meld:?}"),
        Err(Error::InvalidMeld(_)) => {}
        Err(other) => panic!("{text} 的错误种类应为 InvalidMeld，实际为 {other:?}"),
    }
}

/// 牌张文本本身非法时，错误来自牌张解析，不 panic。
fn assert_invalid_tile_text(text: &str) {
    match Meld::parse(text) {
        Ok(meld) => panic!("{text} 不应解析为副露，实际得到 {meld:?}"),
        Err(Error::InvalidTileText(_)) => {}
        Err(other) => panic!("{text} 的错误种类应为 InvalidTileText，实际为 {other:?}"),
    }
}

/// 吃：最小牌 + 两张后继牌，文本为三张连续同花色数字加花色字母。
#[test]
fn chi_text_round_trip() {
    for suit in Suit::SUITED {
        for start in 1..=7u8 {
            let text = format!("{start}{}{}{}", start + 1, start + 2, suit.to_char());
            let first = tile(&format!("{start}{}", suit.to_char()));

            let meld = Meld::parse(&text).expect("可解析");
            assert_eq!(MeldKind::Chow, meld.kind(), "{text}");
            assert_eq!(first, meld.tile(), "{text} 以最小牌表示");
            assert_eq!(Meld::chow(first), meld, "{text}");
            assert_eq!(text, meld.to_string(), "{text} 应原样输出");
            assert_eq!(
                parse_tiles(&text).expect("可解析"),
                meld.tiles().expect("可展开")
            );
            assert_eq!(3, meld.tile_count());
            assert!(!meld.is_concealed());
        }
    }
}

/// 碰：三张同种，文本为重复三次的数字加花色字母。
#[test]
fn pon_text_round_trip() {
    for (suit, rank) in kinds() {
        let text = format!("{rank}{rank}{rank}{}", suit.to_char());
        let expected = tile(&format!("{rank}{}", suit.to_char()));

        let meld = Meld::parse(&text).expect("可解析");
        assert_eq!(MeldKind::Pung, meld.kind(), "{text}");
        assert_eq!(expected, meld.tile(), "{text}");
        assert_eq!(Meld::pung(expected), meld, "{text}");
        assert_eq!(text, meld.to_string(), "{text} 应原样输出");
        assert_eq!(vec![expected; 3], meld.tiles().expect("可展开"));
        assert_eq!(3, meld.tile_count());
        assert!(!meld.is_concealed());
    }
}

/// 明杠：四张同种，文本为重复四次的数字加花色字母。
#[test]
fn kan_text_round_trip() {
    for (suit, rank) in kinds() {
        let text = format!("{rank}{rank}{rank}{rank}{}", suit.to_char());
        let expected = tile(&format!("{rank}{}", suit.to_char()));

        let meld = Meld::parse(&text).expect("可解析");
        assert_eq!(MeldKind::Kong, meld.kind(), "{text}");
        assert_eq!(expected, meld.tile(), "{text}");
        assert_eq!(text, meld.to_string(), "{text} 应原样输出");
        assert_eq!(vec![expected; 4], meld.tiles().expect("可展开"));
        assert_eq!(4, meld.tile_count());
        assert!(!meld.is_concealed());
    }
}

/// 暗杠：文本为 `0` + 数字 + 数字 + `0` + 花色字母。
#[test]
fn ankan_text_round_trip() {
    for (suit, rank) in kinds() {
        let text = format!("0{rank}{rank}0{}", suit.to_char());
        let expected = tile(&format!("{rank}{}", suit.to_char()));

        let meld = Meld::parse(&text).expect("可解析");
        assert_eq!(MeldKind::ConcealedKong, meld.kind(), "{text}");
        assert_eq!(expected, meld.tile(), "{text}");
        assert_eq!(Meld::concealed_kong(expected), meld, "{text}");
        assert_eq!(text, meld.to_string(), "{text} 应原样输出");
        assert_eq!(vec![expected; 4], meld.tiles().expect("可展开"));
        assert_eq!(4, meld.tile_count());
        assert!(meld.is_concealed());
    }
}

/// Kotlin `Furo("nnnnt", true)`：显式暗杠标记把四张同种解释为暗杠。
#[test]
fn ankan_flag_matches_kotlin_fixtures() {
    for (text, expected_text, tile_text) in [
        ("1111m", "0110m", "1m"),
        ("1111s", "0110s", "1s"),
        ("2222m", "0220m", "2m"),
        ("3333p", "0330p", "3p"),
        ("4444s", "0440s", "4s"),
        ("6666s", "0660s", "6s"),
        ("9999p", "0990p", "9p"),
    ] {
        let meld = Meld::parse_with_concealed_kong(text, true).expect("可解析");
        assert_eq!(MeldKind::ConcealedKong, meld.kind(), "{text}");
        assert_eq!(tile(tile_text), meld.tile(), "{text}");
        assert_eq!(Meld::concealed_kong(tile(tile_text)), meld, "{text}");
        assert_eq!(expected_text, meld.to_string(), "{text}");
    }

    // Kotlin `Furo("1111p", false)` 与不传标记等价，都是明杠。
    let plain = Meld::parse("1111p").expect("可解析");
    assert_eq!(MeldKind::Kong, plain.kind());
    assert_eq!(
        plain,
        Meld::parse_with_concealed_kong("1111p", false).expect("可解析")
    );

    // `0dd0t` 形式恒为暗杠，与显式标记无关。
    let ankan = Meld::parse_with_concealed_kong("0990s", false).expect("可解析");
    assert_eq!(MeldKind::ConcealedKong, ankan.kind());
    assert_eq!("0990s", ankan.to_string());
}

/// 赤五的文本形式与 Kotlin `Furo.toString()` 一致。
#[test]
fn red_five_texts_follow_kotlin() {
    // 吃：首位为 `Tile.num`（赤五为 0），后两位为 `realNum + 1` 与 `realNum + 2`。
    let chows = Meld::parse("067m").expect("可解析");
    assert_eq!(MeldKind::Chow, chows.kind());
    assert_eq!(tile("0m"), chows.tile());
    assert_eq!("067m", chows.to_string());
    assert_eq!(
        parse_tiles("0m67m").expect("可解析"),
        chows.tiles().expect("可展开")
    );

    // 碰：三张赤五写作 `000m`。
    let pungs = Meld::parse("000m").expect("可解析");
    assert_eq!(MeldKind::Pung, pungs.kind());
    assert_eq!(tile("0m"), pungs.tile());
    assert_eq!("000m", pungs.to_string());
    assert_eq!(vec![tile("0m"); 3], pungs.tiles().expect("可展开"));

    // 四张赤五：明杠与暗杠文本同为 `0000m`，`0dd0t` 判定优先，与 Kotlin 相同的歧义；
    // 牌集中不可能出现四张赤五，因此无法构成实际牌型。
    assert_eq!("0000m", Meld::kong(tile("0m")).to_string());
    let ankan = Meld::parse("0000m").expect("可解析");
    assert_eq!(MeldKind::ConcealedKong, ankan.kind());
    assert_eq!(tile("0m"), ankan.tile());
    assert_eq!("0000m", ankan.to_string());
}

/// Kotlin 测试实际使用的 `Furo("...")` 语料必须全部可解析并原样输出。
#[test]
fn kotlin_fixture_corpus_round_trips() {
    for text in [
        // 吃
        "123m", "234m", "456m", "789m", "123s", "234s", "345s", "456s", "567s", "789p",
        // 碰
        "111m", "222m", "333m", "444m", "555m", "999p", "333s", "999s", "111z", "222z", "333z",
        "444z", "555z", "666z", "777z", // 暗杠
        "0110m", "0110s", "0110z", "0220s", "0220z", "0330s", "0330z", "0440s", "0440z", "0550m",
        "0880s", "0990m", "0990s", // 明杠
        "1111m", "1111p", "1111s", "2222s", "2222z", "9999m", "9999p",
    ] {
        let meld = Meld::parse(text).unwrap_or_else(|err| panic!("{text} 应可解析：{err}"));
        assert_eq!(text, meld.to_string(), "{text} 应原样输出");
        assert_eq!(
            meld.tile_count(),
            meld.tiles().expect("可展开").len(),
            "{text}"
        );
    }

    // Kotlin `Tile.parseTiles` 接受大写花色字母，`Furo.toString()` 输出小写。
    assert_eq!(
        Meld::parse("123m").expect("可解析"),
        Meld::parse("123M").expect("可解析")
    );
    assert_eq!("123m", Meld::parse("123M").expect("可解析").to_string());
    assert_eq!("0110m", Meld::parse("0110M").expect("可解析").to_string());
}

/// 非法组合：与 Kotlin `Furo.parse` 抛 `IllegalArgumentException` 的输入一一对应。
#[test]
fn illegal_combinations_return_invalid_meld() {
    for text in [
        "123z",   // 顺子不得含字牌
        "135m",   // 数字不连续
        "89m1p",  // 数字连续但跨花色
        "11m",    // 两张
        "1234m",  // 四张不全同
        "1112m",  // 三同一异
        "12345m", // 五张
        "0551m",  // 暗杠记号但中间两位不同
        "1f1f1f", // 花牌不得成面子
        "0110f",  // 花牌暗杠
        "",       // 空文本
    ] {
        assert_invalid_meld(text);
    }
}

/// 牌张文本本身非法：错误来自既有的牌张解析，同样不 panic。
#[test]
fn illegal_texts_return_tile_text_errors() {
    for text in ["0z", "9z", "abc", "123", "12m3", "1m2", "0000", "0555"] {
        assert_invalid_tile_text(text);
    }
}
