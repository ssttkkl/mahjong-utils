//! 迁移自 Kotlin：
//! - `mahjong-utils/src/commonTest/kotlin/mahjongutils/patterns/TestYaku.kt`
//! - `mahjong-utils/src/commonTest/kotlin/mahjongutils/patterns/TestYakuman.kt`
//! - `mahjong-utils/src/commonTest/kotlin/mahjongutils/patterns/Tester.kt`（比较规则）
//!
//! 期望值全部来自 Kotlin 原测试。Kotlin 手牌形 → Rust 形状的构造映射：
//!
//! | Kotlin | Rust |
//! |--------|------|
//! | `Mentsu("111s")`（门内刻子） | `MeldSlot { Pon, 1s, Concealed }` |
//! | `Mentsu("123s")`（门内顺子，牌为最小牌） | `MeldSlot { Chi, 1s, Concealed }` |
//! | `Furo("111z")`（碰） | `MeldSlot { Pon, 1z, Furo }` |
//! | `Furo("789m")`（吃） | `MeldSlot { Chi, 7m, Furo }` |
//! | `Furo("1111m", true)` / `Furo("0990s")`（暗杠） | `MeldSlot { Ankan, 1m, Furo }` |
//! | `Furo("1111p", false)`（明杠） | `MeldSlot { Kan, 1p, Furo }` |
//! | `jyantou` | `Decomposition::Standard { pair }` |
//! | `ChitoiHoraHandPattern(pairs = …)` | `Decomposition::SevenPairs { pairs }` |
//! | `KokushiHoraHandPattern(repeated = …)` | `Decomposition::ThirteenOrphans { pair }` |
//! | `agariTatsu = PartialSet("34s")`（两面） | `Wait::TwoSided` + `winning_meld` |
//! | `agariTatsu = PartialSet("35s")`（嵌张） | `Wait::Inside` + `winning_meld` |
//! | `agariTatsu = PartialSet("89s")`（边张） | `Wait::Edge` + `winning_meld` |
//! | `agariTatsu = PartialSet("22m")`（双碰） | `Wait::DoublePair` + `winning_meld` |
//! | `agariTatsu = null`（单骑） | `Wait::Pair` + `winning_meld = None` |
//! | `selfWind = Wind.East` | `ScoreContext::seat_wind = Some(1z)` |
//! | `roundWind = Wind.East` | `ScoreContext::round_wind = Some(1z)` |
//!
//! 役种 id 与 Kotlin `Yaku.name` 完全一致（含绿一色 `Lyuiso`），可直接比较字符串。
//!
//! 比较规则移植自 `Tester.kt`：取引擎返回的全部 `PatternHit.id` 作为实际集合，
//! 有役满命中时只比较役满子集，否则比较全集。
//!
//! `TestYaku.kt`、`TestYakuman.kt` 的全部 27 条用例都已迁入；原先因引擎缺口挂起的
//! `testSananko_Sandoko`、`testKokushiThirteenWaiting`、`testSuankoTanki_Lyuiso`、
//! `testSuankoTanki_Sukantsu`、`testChurenNineWaiting` 在引擎修复后已补齐。

use std::collections::BTreeSet;

use mahjong_core::{
    parse_tiles, Decomposition, MeldKind, MeldSlot, MeldSource, ScoreContext, ScoringEngine, Tile,
    TileKind, Wait, WinningShape,
};
use mahjong_variants::RiichiEngine;

/// 役满 id 表，对应 Kotlin `Yakus.allYakuman`（`Tenhou` / `Chihou` 恒不命中，不在此列）。
const YAKUMAN_IDS: [&str; 13] = [
    "Kokushi",
    "Suanko",
    "Daisangen",
    "Tsuiso",
    "Shousushi",
    "Lyuiso",
    "Chinroto",
    "Sukantsu",
    "Churen",
    "Daisushi",
    "SuankoTanki",
    "ChurenNineWaiting",
    "KokushiThirteenWaiting",
];

fn tile(text: &str) -> Tile {
    Tile::parse(text).expect("合法牌文本")
}

fn default_ctx() -> ScoreContext {
    ScoreContext::default()
}

/// Kotlin `selfWind = Wind.East` / `roundWind = Wind.East`。
fn east_ctx() -> ScoreContext {
    let east = TileKind::parse("1z").expect("东风");
    ScoreContext {
        bonus_tiles: 0,
        seat_wind: Some(east),
        round_wind: Some(east),
    }
}

/// Kotlin `Mentsu("111s")`：门内刻子。
fn menzen_kotsu(text: &str) -> MeldSlot {
    MeldSlot {
        kind: MeldKind::Pung,
        tile: tile(text),
        source: MeldSource::Concealed,
    }
}

/// Kotlin `Mentsu("123s")`：门内顺子，`text` 为最小牌。
fn menzen_shuntsu(text: &str) -> MeldSlot {
    MeldSlot {
        kind: MeldKind::Chow,
        tile: tile(text),
        source: MeldSource::Concealed,
    }
}

/// Kotlin `Furo("111z")`：碰。
fn furo_kotsu(text: &str) -> MeldSlot {
    MeldSlot {
        kind: MeldKind::Pung,
        tile: tile(text),
        source: MeldSource::Melded,
    }
}

/// Kotlin `Furo("789m")`：吃，`text` 为最小牌。
fn furo_shuntsu(text: &str) -> MeldSlot {
    MeldSlot {
        kind: MeldKind::Chow,
        tile: tile(text),
        source: MeldSource::Melded,
    }
}

/// Kotlin `Furo("1111m", true)` / `Furo("0990s")`：暗杠。
fn ankan(text: &str) -> MeldSlot {
    MeldSlot {
        kind: MeldKind::ConcealedKong,
        tile: tile(text),
        source: MeldSource::Melded,
    }
}

/// Kotlin `Furo("1111p", false)`：明杠。
fn open_kongs(text: &str) -> MeldSlot {
    MeldSlot {
        kind: MeldKind::Kong,
        tile: tile(text),
        source: MeldSource::Melded,
    }
}

/// `RegularHoraHandPattern`：`menzenMentsu` 在前、`melds` 在后的面子顺序保持不变，
/// 以便 `winning_meld` 指到和牌张所在的面子。
fn standard(
    melds: Vec<MeldSlot>,
    pair: &str,
    winning_tile: &str,
    wait: Wait,
    winning_meld: Option<usize>,
    self_draw: bool,
) -> WinningShape {
    WinningShape {
        decomposition: Decomposition::Standard {
            melds,
            pair: tile(pair),
        },
        winning_tile: tile(winning_tile),
        self_draw,
        wait,
        winning_meld,
    }
}

/// `ChitoiHoraHandPattern`：七对没有搭子，和牌张固定在雀头之外。
fn seven_pairs(pairs: &str, winning_tile: &str, self_draw: bool) -> WinningShape {
    WinningShape {
        decomposition: Decomposition::SevenPairs {
            pairs: parse_tiles(pairs).expect("可解析对子"),
        },
        winning_tile: tile(winning_tile),
        self_draw,
        wait: Wait::Pair,
        winning_meld: None,
    }
}

/// `KokushiHoraHandPattern(repeated = …)`。
fn kokushi(repeated: &str, winning_tile: &str, self_draw: bool) -> WinningShape {
    WinningShape {
        decomposition: Decomposition::ThirteenOrphans {
            pair: tile(repeated),
        },
        winning_tile: tile(winning_tile),
        self_draw,
        wait: Wait::Pair,
        winning_meld: None,
    }
}

fn actual_ids(shape: &WinningShape, ctx: &ScoreContext) -> BTreeSet<&'static str> {
    let results = RiichiEngine::default().score(shape, ctx).expect("计分成功");
    results
        .iter()
        .flat_map(|result| result.patterns.iter().map(|hit| hit.id))
        .collect()
}

/// `Tester.kt` 的移植：有役满时只比役满，否则比全集。
fn tester(
    shape: &WinningShape,
    expected: &[&'static str],
    ctx: &ScoreContext,
) -> Result<(), String> {
    let actual = actual_ids(shape, ctx);
    let expected_all: BTreeSet<&'static str> = expected.iter().copied().collect();
    let expected_yakuman: BTreeSet<&'static str> = expected_all
        .iter()
        .copied()
        .filter(|id| YAKUMAN_IDS.contains(id))
        .collect();
    let actual_yakuman: BTreeSet<&'static str> = actual
        .iter()
        .copied()
        .filter(|id| YAKUMAN_IDS.contains(id))
        .collect();

    if expected_yakuman != actual_yakuman {
        return Err(format!(
            "役满不符：期望 {expected_yakuman:?}，实际 {actual_yakuman:?}（全部实际 {actual:?}）"
        ));
    }
    if actual_yakuman.is_empty() && expected_all != actual {
        return Err(format!("役种不符：期望 {expected_all:?}，实际 {actual:?}"));
    }
    Ok(())
}

#[track_caller]
fn assert_yaku(shape: &WinningShape, expected: &[&'static str], ctx: &ScoreContext) {
    if let Err(message) = tester(shape, expected, ctx) {
        panic!("{message}");
    }
}

// ===================== TestYaku.kt =====================

/// `testChitoi_Honroto_Tsumo`。
#[test]
fn test_chitoi_honroto_tsumo() {
    let shape = seven_pairs("19m19s123z", "3z", true);
    assert_yaku(&shape, &["Chitoi", "Honroto", "Tsumo"], &default_ctx());
}

/// `testChitoi_Chinitsu_Tsumo_Tanyao`。
#[test]
fn test_chitoi_chinitsu_tsumo_tanyao() {
    let shape = seven_pairs("2345678s", "2s", true);
    assert_yaku(
        &shape,
        &["Chitoi", "Chinitsu", "Tsumo", "Tanyao"],
        &default_ctx(),
    );
}

/// `testToitoi_Honroto_Honitsu`：雀头 4z，门内 111s/999s，副露 111z/222z，单骑荣和。
#[test]
fn test_toitoi_honroto_honitsu() {
    let shape = standard(
        vec![
            menzen_kotsu("1s"),
            menzen_kotsu("9s"),
            furo_kotsu("1z"),
            furo_kotsu("2z"),
        ],
        "4z",
        "4z",
        Wait::Pair,
        None,
        false,
    );
    assert_yaku(&shape, &["Toitoi", "Honitsu", "Honroto"], &default_ctx());
}

/// `testIttsu_Chinitsu`：雀头 3s，门内 789s/999s，副露 123s/456s。
#[test]
fn test_ittsu_chinitsu() {
    let shape = standard(
        vec![
            menzen_shuntsu("7s"),
            menzen_kotsu("9s"),
            furo_shuntsu("1s"),
            furo_shuntsu("4s"),
        ],
        "3s",
        "3s",
        Wait::Pair,
        None,
        false,
    );
    assert_yaku(&shape, &["Ittsu", "Chinitsu"], &default_ctx());
}

/// `testTanyao_Ryanpe`：和牌张 4s 嵌张。
#[test]
fn test_tanyao_ryanpe() {
    let shape = standard(
        vec![
            menzen_shuntsu("3s"),
            menzen_shuntsu("3s"),
            menzen_shuntsu("3p"),
            menzen_shuntsu("3p"),
        ],
        "2s",
        "4s",
        Wait::Inside,
        Some(0),
        false,
    );
    assert_yaku(&shape, &["Tanyao", "Ryanpe"], &default_ctx());
}

/// `testTanyao_Ipe_Pinhu`：和牌张 5s 两面。
#[test]
fn test_tanyao_ipe_pinhu() {
    let shape = standard(
        vec![
            menzen_shuntsu("3s"),
            menzen_shuntsu("3s"),
            menzen_shuntsu("5p"),
            menzen_shuntsu("6m"),
        ],
        "2s",
        "5s",
        Wait::TwoSided,
        Some(0),
        false,
    );
    assert_yaku(&shape, &["Tanyao", "Ipe", "Pinhu"], &default_ctx());
}

/// `testTanyao_Sanshoku`：副露 345s，和牌张 5m 两面。
#[test]
fn test_tanyao_sanshoku() {
    let shape = standard(
        vec![
            menzen_shuntsu("3m"),
            menzen_shuntsu("3p"),
            menzen_shuntsu("6m"),
            furo_shuntsu("3s"),
        ],
        "2s",
        "5m",
        Wait::TwoSided,
        Some(0),
        false,
    );
    assert_yaku(&shape, &["Tanyao", "Sanshoku"], &default_ctx());
}

/// `testSelfWind_RoundWind_Haku`：自风、场风均为东，副露 111z/555z。
#[test]
fn test_self_wind_round_wind_haku() {
    let shape = standard(
        vec![
            menzen_shuntsu("3p"),
            menzen_shuntsu("6m"),
            furo_kotsu("1z"),
            furo_kotsu("5z"),
        ],
        "2s",
        "5p",
        Wait::TwoSided,
        Some(0),
        false,
    );
    assert_yaku(&shape, &["SelfWind", "RoundWind", "Haku"], &east_ctx());
}

/// `testHatsu_Chun_Shosangen`：雀头 5z，副露 666z/777z。
#[test]
fn test_hatsu_chun_shosangen() {
    let shape = standard(
        vec![
            menzen_shuntsu("3p"),
            menzen_shuntsu("6m"),
            furo_kotsu("6z"),
            furo_kotsu("7z"),
        ],
        "5z",
        "5p",
        Wait::TwoSided,
        Some(0),
        false,
    );
    assert_yaku(&shape, &["Hatsu", "Chun", "Shosangen"], &east_ctx());
}

/// `testToitoi_Sananko`：副露 333s，和牌张 2m 双碰自摸。
#[test]
fn test_toitoi_sananko() {
    let shape = standard(
        vec![
            menzen_kotsu("5s"),
            menzen_kotsu("1m"),
            menzen_kotsu("2m"),
            furo_kotsu("3s"),
        ],
        "2s",
        "2m",
        Wait::DoublePair,
        Some(2),
        true,
    );
    assert_yaku(&shape, &["Toitoi", "Sananko"], &default_ctx());
}

/// `testToitoi_Sananko_2`：四暗刻形双碰荣和，被和的那组刻子按明刻计。
#[test]
fn test_toitoi_sananko_2() {
    let shape = standard(
        vec![
            menzen_kotsu("3s"),
            menzen_kotsu("5s"),
            menzen_kotsu("1m"),
            menzen_kotsu("2m"),
        ],
        "2s",
        "2m",
        Wait::DoublePair,
        Some(3),
        false,
    );
    assert_yaku(&shape, &["Toitoi", "Sananko"], &default_ctx());
}

/// `testChanta`：副露 111z。
#[test]
fn test_chanta() {
    let shape = standard(
        vec![
            menzen_shuntsu("7s"),
            menzen_kotsu("1m"),
            menzen_shuntsu("1m"),
            furo_kotsu("1z"),
        ],
        "9p",
        "1m",
        Wait::TwoSided,
        Some(2),
        false,
    );
    assert_yaku(&shape, &["Chanta"], &default_ctx());
}

/// `testJunchan`：副露 111p。
#[test]
fn test_junchan() {
    let shape = standard(
        vec![
            menzen_shuntsu("7s"),
            menzen_kotsu("1m"),
            menzen_shuntsu("1m"),
            furo_kotsu("1p"),
        ],
        "9p",
        "1m",
        Wait::TwoSided,
        Some(2),
        false,
    );
    assert_yaku(&shape, &["Junchan"], &default_ctx());
}

/// `testSananko_Sandoko`：两组暗杠（1111m、1111s）计入暗刻。
#[test]
fn test_sananko_sandoko() {
    let shape = standard(
        vec![
            menzen_shuntsu("4m"),
            menzen_kotsu("1p"),
            ankan("1m"),
            ankan("1s"),
        ],
        "9p",
        "4m",
        Wait::TwoSided,
        Some(0),
        false,
    );
    assert_yaku(&shape, &["Sananko", "Sandoko"], &default_ctx());
}

/// `testSandoko_Sankantsu`：一组明杠、两组暗杠。
#[test]
fn test_sandoko_sankantsu() {
    let shape = standard(
        vec![
            menzen_shuntsu("4m"),
            open_kongs("1p"),
            ankan("1m"),
            ankan("1s"),
        ],
        "9p",
        "4m",
        Wait::TwoSided,
        Some(0),
        false,
    );
    assert_yaku(&shape, &["Sandoko", "Sankantsu"], &default_ctx());
}

// ===================== TestYakuman.kt =====================

/// `testKokushi`：重复 1z，和牌张 5z（非十三面）。
#[test]
fn test_kokushi() {
    let shape = kokushi("1z", "5z", true);
    assert_yaku(&shape, &["Kokushi"], &default_ctx());
}

/// `testKokushiThirteenWaiting`：重复 1z，和牌张 1z（十三面）。
#[test]
fn test_kokushi_thirteen_waiting() {
    let shape = kokushi("1z", "1z", true);
    assert_yaku(&shape, &["KokushiThirteenWaiting"], &default_ctx());
}

/// `testSuankoTanki_Lyuiso`：绿一色四暗刻单骑，雀头 6z。
#[test]
fn test_suanko_tanki_lyuiso() {
    let shape = standard(
        vec![
            menzen_kotsu("2s"),
            menzen_kotsu("3s"),
            menzen_kotsu("4s"),
            menzen_kotsu("6s"),
        ],
        "6z",
        "6z",
        Wait::Pair,
        None,
        false,
    );
    assert_yaku(&shape, &["SuankoTanki", "Lyuiso"], &default_ctx());
}

/// `testSuanko_Lyuiso`：绿一色四暗刻，和牌张 6s 双碰自摸。
#[test]
fn test_suanko_lyuiso() {
    let shape = standard(
        vec![
            menzen_kotsu("2s"),
            menzen_kotsu("3s"),
            menzen_kotsu("4s"),
            menzen_kotsu("6s"),
        ],
        "8s",
        "6s",
        Wait::DoublePair,
        Some(3),
        true,
    );
    assert_yaku(&shape, &["Suanko", "Lyuiso"], &default_ctx());
}

/// `testSuankoTanki_Sukantsu`：四组暗杠、单骑自摸。
#[test]
fn test_suanko_tanki_sukantsu() {
    let shape = standard(
        vec![ankan("2m"), ankan("3p"), ankan("4s"), ankan("6s")],
        "8s",
        "8s",
        Wait::Pair,
        None,
        true,
    );
    assert_yaku(&shape, &["SuankoTanki", "Sukantsu"], &default_ctx());
}

/// `testChuren`：和牌张 7s（边张 89s）。
#[test]
fn test_churen() {
    let shape = standard(
        vec![
            menzen_shuntsu("1s"),
            menzen_shuntsu("4s"),
            menzen_shuntsu("7s"),
            menzen_kotsu("9s"),
        ],
        "1s",
        "7s",
        Wait::Edge,
        Some(2),
        false,
    );
    assert_yaku(&shape, &["Churen"], &default_ctx());
}

/// `testChurenNineWaiting`：和牌张 9s（双碰 99s → 999s）。
#[test]
fn test_churen_nine_waiting() {
    let shape = standard(
        vec![
            menzen_shuntsu("1s"),
            menzen_shuntsu("4s"),
            menzen_shuntsu("7s"),
            menzen_kotsu("9s"),
        ],
        "1s",
        "9s",
        Wait::DoublePair,
        Some(3),
        false,
    );
    assert_yaku(&shape, &["ChurenNineWaiting"], &default_ctx());
}

/// `testChurenShouldFails`：两手牌都含暗杠 9999s，均不得判九莲宝灯。
/// Kotlin 用 `assertFails { tester(...) }` 表达。
#[test]
fn test_churen_should_fails() {
    let tanki = standard(
        vec![
            menzen_kotsu("1s"),
            menzen_shuntsu("2s"),
            menzen_shuntsu("5s"),
            ankan("9s"),
        ],
        "8s",
        "8s",
        Wait::Pair,
        None,
        false,
    );
    let ryanmen = standard(
        vec![
            menzen_kotsu("1s"),
            menzen_shuntsu("2s"),
            menzen_shuntsu("5s"),
            ankan("9s"),
        ],
        "8s",
        "7s",
        Wait::TwoSided,
        Some(2),
        false,
    );

    for shape in [&tanki, &ryanmen] {
        let ctx = default_ctx();
        let ids = actual_ids(shape, &ctx);
        assert!(!ids.contains("Churen"), "不应判九莲宝灯，实际 {ids:?}");
        assert!(
            !ids.contains("ChurenNineWaiting"),
            "不应判纯正九莲宝灯，实际 {ids:?}"
        );
        // Kotlin 原断言：期望 {Churen} 时必须比较失败。
        assert!(tester(shape, &["Churen"], &ctx).is_err());
        assert!(tester(shape, &["ChurenNineWaiting"], &ctx).is_err());
    }
}

/// `testDaisushi_Tsuiso`：四风刻 + 雀头 5z。
#[test]
fn test_daisushi_tsuiso() {
    let shape = standard(
        vec![
            menzen_kotsu("3z"),
            menzen_kotsu("4z"),
            furo_kotsu("1z"),
            furo_kotsu("2z"),
        ],
        "5z",
        "4z",
        Wait::DoublePair,
        Some(1),
        false,
    );
    assert_yaku(&shape, &["Daisushi", "Tsuiso"], &default_ctx());
}

/// `testDaisangen`：三元牌三刻子，雀头 1s。
#[test]
fn test_daisangen() {
    let shape = standard(
        vec![
            menzen_kotsu("7z"),
            menzen_shuntsu("1s"),
            furo_kotsu("5z"),
            furo_kotsu("6z"),
        ],
        "1s",
        "7z",
        Wait::DoublePair,
        Some(0),
        false,
    );
    assert_yaku(&shape, &["Daisangen"], &default_ctx());
}

/// `testShousushi`：三风刻 + 风雀头 2z。
#[test]
fn test_shousushi() {
    let shape = standard(
        vec![
            menzen_kotsu("4z"),
            menzen_shuntsu("1s"),
            furo_kotsu("1z"),
            furo_kotsu("3z"),
        ],
        "2z",
        "4z",
        Wait::DoublePair,
        Some(0),
        false,
    );
    assert_yaku(&shape, &["Shousushi"], &default_ctx());
}

/// `testChinroto_Sukantsu`：两组明杠、两组暗杠，全为幺九刻。
#[test]
fn test_chinroto_sukantsu() {
    let shape = standard(
        vec![open_kongs("1p"), ankan("9p"), ankan("1m"), open_kongs("9m")],
        "1s",
        "1s",
        Wait::Pair,
        None,
        false,
    );
    assert_yaku(&shape, &["Chinroto", "Sukantsu"], &default_ctx());
}
