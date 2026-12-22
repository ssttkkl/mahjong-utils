//! 迁移自 `冻结基线测试/hora/TestHora.kt`
//! 与同目录的 `TestArgsValidation.kt`（`tiles` 分支）。
//!
//! 所有期望值都来自冻结基线测试，不按 Rust 当前输出反推。口径与冻结基线 `winning_hand()` 一致：
//! 门清牌 + 副露 + 和牌张 → 全部和牌形 → 按 (番, 符) 取单一最优解
//! （冻结基线 `possibleWinningHand.maxBy { it.fan * 1000 + it.hu }`）。
//!
//! 点数只比较 冻结基线 实际填写的档位：`ParentPoint(ron, self_draw)` 在荣和用例只填 `ron`、
//! 自摸用例只填 `self_draw`（未发生的一档为 0）；`ChildPoint(ron, tsumoParent, tsumoChild)`
//! 同理。Rust `Points` 一次给出五个档位，因此荣和用例比较 `dealer_discard_win` / `child_discard_win`，
//! 自摸用例比较 `dealer_self_draw_each` / `child_self_draw_from_dealer` / `child_self_draw_from_child`。
//!
//! 副露记法与冻结基线 `Furo(text)` 一致：`789m` 为吃、`111z` 为碰、`1111s` 为明杠、
//! `0110s` 为暗杠，全部由 `Meld::parse` 解析。

use mahjong_core::{
    parse_tiles, winning_shapes, Error, Hand, HandContext, Meld, ScoreContext, Tile, TileKind,
    Variant, Wait,
};
use mahjong_variants::{
    winning_hand, ExtraPatterns, RiichiEngine, WinningHand, WinningHandArgs, WinningHandOptions,
};

fn tile(text: &str) -> Tile {
    Tile::parse(text).expect("牌张文本应可解析")
}

fn parse(text: &str) -> Vec<Tile> {
    parse_tiles(text).expect("牌张文本应可解析")
}

fn wind(text: &str) -> Option<TileKind> {
    Some(TileKind::parse(text).expect("风牌文本应可解析"))
}

/// 冻结基线 `Wind.East`。
fn east() -> Option<TileKind> {
    wind("1z")
}

/// 冻结基线 `Wind.South`。
fn south() -> Option<TileKind> {
    wind("2z")
}

/// 冻结基线 `Wind.West`。
fn west() -> Option<TileKind> {
    wind("3z")
}

/// 冻结基线 `Furo(text)`：吃 `789m`、碰 `111z`、明杠 `1111s`、暗杠 `0110s`。
fn melds(text: &str) -> Meld {
    Meld::parse(text).expect("副露文本应可解析")
}

/// 冻结基线 `setOf(Yakus.X, …)`：排序后比较，避开役种顺序差异。
fn yaku_set(ids: &[&'static str]) -> Vec<&'static str> {
    let mut ids = ids.to_vec();
    ids.sort_unstable();
    ids
}

fn run(args: &WinningHandArgs) -> WinningHand {
    winning_hand(args).expect("应与冻结基线 一样得到和牌结果")
}

// ==========================================================================
// TestWinningHand：test1 ~ test14
// ==========================================================================

/// 冻结基线 `TestWinningHand.test1`：立直 + 一气通贯 + 清一色 + 一杯口 + 自摸 + 平和，宝牌 4。
///
/// 番数 16 已跨过累计役满，`ParentPoint(0, 16000)` / `ChildPoint(0, 16000, 8000)`。
#[test]
fn test1_ready_chinitsu_ittsu_ipe_pinhu_tsumo() {
    let tiles = parse("11123456778899p");
    let args = WinningHandArgs::new(&tiles, &[], tile("4p"), true)
        .with_bonus_tiles(4)
        .with_extra_patterns(ExtraPatterns {
            ready: true,
            ..ExtraPatterns::default()
        });
    let winning_hand = run(&args);

    assert_eq!(
        winning_hand.pattern_ids(),
        yaku_set(&["Richi", "Ittsu", "Chinitsu", "Ipe", "Tsumo", "Pinhu"])
    );
    assert_eq!(winning_hand.fan, 16);
    assert_eq!(winning_hand.minipoints, Some(20));
    assert_eq!(winning_hand.points.unwrap().dealer_self_draw_each, 16_000);
    assert_eq!(
        winning_hand.points.unwrap().child_self_draw_from_dealer,
        16_000
    );
    assert_eq!(
        winning_hand.points.unwrap().child_self_draw_from_child,
        8_000
    );
}

/// 冻结基线 `TestWinningHand.test2`：九莲宝灯。役满成立时不并入普通役种，也不计宝牌。
#[test]
fn test2_churen_is_yakuman() {
    let tiles = parse("11123456789999p");
    let args = WinningHandArgs::new(&tiles, &[], tile("4p"), true)
        .with_bonus_tiles(4)
        .with_extra_patterns(ExtraPatterns {
            ready: true,
            ..ExtraPatterns::default()
        });
    let winning_hand = run(&args);

    assert_eq!(winning_hand.pattern_ids(), yaku_set(&["Churen"]));
    assert_eq!(winning_hand.fan, 13);
    assert_eq!(winning_hand.points.unwrap().dealer_self_draw_each, 16_000);
    assert_eq!(
        winning_hand.points.unwrap().child_self_draw_from_dealer,
        16_000
    );
    assert_eq!(
        winning_hand.points.unwrap().child_self_draw_from_child,
        8_000
    );
}

/// 冻结基线 `TestWinningHand.test3`：副露一气通贯 + 混一色，自摸 3 番 40 符。
#[test]
fn test3_ittsu_honitsu_with_chi() {
    let tiles = parse("1345556m111z2m");
    let melds = [melds("789m")];
    let args = WinningHandArgs::new(&tiles, &melds, tile("2m"), true);
    let winning_hand = run(&args);

    assert_eq!(winning_hand.pattern_ids(), yaku_set(&["Ittsu", "Honitsu"]));
    assert_eq!(winning_hand.fan, 3);
    assert_eq!(winning_hand.minipoints, Some(40));
    assert_eq!(winning_hand.points.unwrap().dealer_self_draw_each, 2_600);
    assert_eq!(
        winning_hand.points.unwrap().child_self_draw_from_dealer,
        2_600
    );
    assert_eq!(
        winning_hand.points.unwrap().child_self_draw_from_child,
        1_300
    );
}

/// 冻结基线 `TestWinningHand.test4`：无役。番数与点数都为 0，符数照常计算（30）。
#[test]
fn test4_yakunashi_scores_zero() {
    let tiles = parse("12323467m11z5m");
    let melds = [melds("789p")];
    let args =
        WinningHandArgs::new(&tiles, &melds, tile("5m"), true).with_options(WinningHandOptions {
            allow_no_yaku: true,
            ..WinningHandOptions::default()
        });
    let winning_hand = run(&args);

    assert_eq!(winning_hand.pattern_ids(), yaku_set(&[]));
    assert_eq!(winning_hand.fan, 0);
    assert_eq!(winning_hand.minipoints, Some(30));
    assert_eq!(winning_hand.points.unwrap().dealer_self_draw_each, 0);
    assert_eq!(winning_hand.points.unwrap().child_self_draw_from_dealer, 0);
    assert_eq!(winning_hand.points.unwrap().child_self_draw_from_child, 0);
}

/// 标准日麻默认拒绝无役和牌；低层引擎仍保留 0 番分析结果。
#[test]
fn yaku_nashi_is_rejected_by_default() {
    let tiles = parse("12323467m11z5m");
    let melds = [melds("789p")];
    // 手牌是东雀头；给出南风后仍无役，缺风说明不参与这条断言。
    let args = WinningHandArgs::new(&tiles, &melds, tile("5m"), true).with_winds(south(), south());

    assert_eq!(winning_hand(&args).unwrap_err(), Error::NoYaku);

    let variant = Variant::riichi();
    let hand = Hand::parse("12323467m11z5m", &variant.catalog)
        .unwrap()
        .with_melds(melds.to_vec());
    let shapes =
        winning_shapes(&hand, tile("5m"), true, &variant, &HandContext::default()).unwrap();
    let mut analyses =
        mahjong_core::analyze(shapes, &RiichiEngine::default(), &ScoreContext::default()).unwrap();
    let result = analyses.remove(0).results.remove(0);
    assert_eq!(result.fan, 0);
}

/// 宝牌和青天井可以增加总番，但不会把无役手牌变成可和牌。
#[test]
fn yaku_nashi_with_dora_is_rejected_by_default() {
    let tiles = parse("12323467m11z5m");
    let melds = [melds("789p")];
    let args = WinningHandArgs::new(&tiles, &melds, tile("5m"), true)
        .with_bonus_tiles(3)
        .with_winds(south(), south());
    assert_eq!(winning_hand(&args).unwrap_err(), Error::NoYaku);

    let unlimited = WinningHandOptions {
        unlimited_points: true,
        ..WinningHandOptions::default()
    };
    let args = WinningHandArgs::new(&tiles, &melds, tile("5m"), true)
        .with_bonus_tiles(3)
        .with_winds(south(), south())
        .with_options(unlimited);
    assert_eq!(winning_hand(&args).unwrap_err(), Error::NoYaku);
}

/// 冻结基线 `TestWinningHand.test5`：字一色 + 大四喜 + 四暗刻单骑 + 天和，6 倍役满。
#[test]
fn test5_extra_heavenly_hand_compounds() {
    let tiles = parse("11122233344455z");
    let args =
        WinningHandArgs::new(&tiles, &[], tile("5z"), true).with_extra_patterns(ExtraPatterns {
            heavenly_hand: true,
            ..ExtraPatterns::default()
        });
    let winning_hand = run(&args);

    assert_eq!(
        winning_hand.pattern_ids(),
        yaku_set(&["Tsuiso", "Daisushi", "SuankoTanki", "Tenhou"])
    );
    assert_eq!(winning_hand.fan, 13 * 6);
    assert_eq!(
        winning_hand.points.unwrap().dealer_self_draw_each,
        16_000 * 6
    );
    assert_eq!(
        winning_hand.points.unwrap().child_self_draw_from_dealer,
        16_000 * 6
    );
    assert_eq!(
        winning_hand.points.unwrap().child_self_draw_from_child,
        8_000 * 6
    );
}

/// 冻结基线 `TestWinningHand.test6`：四暗杠 + 单骑，四暗刻单骑、四杠子、大四喜、字一色复合。
#[test]
fn test6_four_ankans_sukantsu() {
    let tiles = parse("55z");
    let melds = [
        melds("0110z"),
        melds("0220z"),
        melds("0330z"),
        melds("0440z"),
    ];
    let args = WinningHandArgs::new(&tiles, &melds, tile("5z"), true);
    let winning_hand = run(&args);

    assert_eq!(
        winning_hand.pattern_ids(),
        yaku_set(&["SuankoTanki", "Sukantsu", "Daisushi", "Tsuiso"])
    );
    assert_eq!(winning_hand.fan, 13 * 6);
    assert_eq!(
        winning_hand.points.unwrap().dealer_self_draw_each,
        16_000 * 6
    );
    assert_eq!(
        winning_hand.points.unwrap().child_self_draw_from_dealer,
        16_000 * 6
    );
    assert_eq!(
        winning_hand.points.unwrap().child_self_draw_from_child,
        8_000 * 6
    );
}

/// 冻结基线 `TestWinningHand.test7`：四暗杠 + 单骑绿一色，役种 id 与冻结基线 `Yakus.Lyuiso` 同名。
#[test]
fn test7_lyuiso_with_four_ankans() {
    let tiles = parse("6z");
    let melds = [
        melds("0330s"),
        melds("0220s"),
        melds("0440s"),
        melds("0880s"),
    ];
    let args = WinningHandArgs::new(&tiles, &melds, tile("6z"), true);
    let winning_hand = run(&args);

    assert_eq!(
        winning_hand.pattern_ids(),
        yaku_set(&["Lyuiso", "Sukantsu", "SuankoTanki"])
    );
    assert_eq!(winning_hand.fan, 13 * 4);
    assert_eq!(
        winning_hand.points.unwrap().dealer_self_draw_each,
        16_000 * 4
    );
    assert_eq!(
        winning_hand.points.unwrap().child_self_draw_from_dealer,
        16_000 * 4
    );
    assert_eq!(
        winning_hand.points.unwrap().child_self_draw_from_child,
        8_000 * 4
    );
}

/// 冻结基线 `TestWinningHand.test8`：立直 + 一发 + 三暗刻 + 对对和 + 自风 + 场风 + 白，宝牌 4，
/// 荣和 13 番 60 符，按累计役满计庄 48000 / 闲 32000。
#[test]
fn test8_extra_ready_one_shot_counted_limit() {
    let tiles = parse("111333555z222s44p");
    let args = WinningHandArgs::new(&tiles, &[], tile("2s"), false)
        .with_bonus_tiles(4)
        .with_winds(west(), east())
        .with_extra_patterns(ExtraPatterns {
            ready: true,
            one_shot: true,
            ..ExtraPatterns::default()
        });
    let winning_hand = run(&args);

    assert_eq!(
        winning_hand.pattern_ids(),
        yaku_set(&[
            "Sananko",
            "Toitoi",
            "Richi",
            "Ippatsu",
            "SelfWind",
            "RoundWind",
            "Haku",
        ])
    );
    assert_eq!(winning_hand.fan, 13);
    assert_eq!(winning_hand.minipoints, Some(60));
    assert_eq!(winning_hand.points.unwrap().dealer_discard_win, 48_000);
    assert_eq!(winning_hand.points.unwrap().child_discard_win, 32_000);
}

/// 标准日麻口径：四张同顺子计二杯口，并与纯全带幺九复合。
#[test]
fn test9_four_identical_shuntsu_are_ryanpeikou() {
    let tiles = parse("111122223333m99s");
    let args = WinningHandArgs::new(&tiles, &[], tile("9s"), false);
    let winning_hand = run(&args);

    assert_eq!(winning_hand.fan, 6);
    assert_eq!(winning_hand.minipoints, Some(40));
    assert_eq!(winning_hand.points.unwrap().dealer_discard_win, 18_000);
    assert_eq!(winning_hand.points.unwrap().child_discard_win, 12_000);
}

/// 冻结基线 `TestWinningHand.test10`：三暗杠 + 双东雀头，三暗刻 + 三杠子，荣和 4 番 140 符。
#[test]
fn test10_three_ankans_scores_four_han() {
    let tiles = parse("234p11z");
    let melds = [melds("0110s"), melds("0110m"), melds("0990m")];
    let args = WinningHandArgs::new(&tiles, &melds, tile("1z"), false).with_winds(east(), east());
    let winning_hand = run(&args);

    assert_eq!(winning_hand.fan, 4);
    assert_eq!(winning_hand.minipoints, Some(140));
    assert_eq!(winning_hand.points.unwrap().dealer_discard_win, 12_000);
    assert_eq!(winning_hand.points.unwrap().child_discard_win, 8_000);
}

/// 冻结基线 `TestWinningHand.test11`：六次 `assertFailsWith<WinningHandArgsValidationException>`。
///
/// 原测试的第 3 ~ 6 次断言走 `shantenResult` 入口，Rust 侧 `winning_hand()` 只有 `tiles` 形态，
/// 因此用等价的 `tiles` + `melds` 复现同一个手牌：
///
/// | 冻结基线 入口 | 手牌 | 期望 |
/// |------------|------|------|
/// | `tiles = 234p11z`, 2 副露 | 11 张 | `tilesNumIllegal` |
/// | `hand_efficiency(234p11z, 2 副露)` | 11 张 | `tilesNumIllegal` |
/// | `hand_efficiency(234p11z, 3 副露)` + 和 `1p` | 14 张 | `agariNotInTiles` |
/// | `hand_efficiency(235p11z, 3 副露)` + 和 `1p` | 14 张 | `tilesNumIllegal` |
/// | `hand_efficiency(235p1z, 3 副露)` + 和 `1p` | 13 张未和牌 | `shantenNotWinningHand` |
#[test]
fn test11_rejects_illegal_arguments() {
    // 前两次：234p11z + 2 副露 = 11 张。
    let tiles = parse("234p11z");
    let two_furo = [melds("0110s"), melds("0990m")];
    for winning_tile in ["1z", "2z"] {
        assert_eq!(
            winning_hand(&WinningHandArgs::new(
                &tiles,
                &two_furo,
                tile(winning_tile),
                false
            ))
            .err(),
            Some(Error::InvalidTileCount(11)),
            "{winning_tile} 的和牌张不改变 11 张的非法张数"
        );
    }

    // 第三次：shantenResult 入口，手牌与第一次相同。
    assert_eq!(
        winning_hand(&WinningHandArgs::new(&tiles, &two_furo, tile("1z"), false)).err(),
        Some(Error::InvalidTileCount(11))
    );

    let three_furo = [melds("0110s"), melds("0110m"), melds("0990m")];

    // 第四次：234p11z + 3 副露 = 14 张，和牌张 1p 不在门清牌中。
    assert_eq!(
        winning_hand(&WinningHandArgs::new(
            &tiles,
            &three_furo,
            tile("1p"),
            false
        ))
        .err(),
        Some(Error::WinningTileNotInHand(tile("1p")))
    );

    // 第五次：235p11z + 3 副露 = 14 张，和牌张 1p 不在门清牌中。
    let five = parse("235p11z");
    assert_eq!(
        winning_hand(&WinningHandArgs::new(&five, &three_furo, tile("1p"), false)).err(),
        Some(Error::WinningTileNotInHand(tile("1p")))
    );

    // 第六次：235p1z + 3 副露 = 13 张，补上和牌张后仍不是和牌形。
    let four = parse("235p1z");
    assert!(
        matches!(
            winning_hand(&WinningHandArgs::new(&four, &three_furo, tile("1p"), false)).err(),
            Some(Error::Unsupported(_))
        ),
        "13 张未和牌的手牌应被拒绝"
    );
}

/// 冻结基线 `TestWinningHand.test12`：七对 + 混一色，门清荣和 5 番 25 符满贯。
#[test]
fn test12_chitoi_honitsu_is_mangan() {
    let tiles = parse("1133557799m1122z");
    let args = WinningHandArgs::new(&tiles, &[], tile("1z"), false).with_winds(east(), east());
    let winning_hand = run(&args);

    assert_eq!(winning_hand.pattern_ids(), yaku_set(&["Chitoi", "Honitsu"]));
    assert_eq!(winning_hand.fan, 5);
    assert_eq!(winning_hand.minipoints, Some(25));
    assert_eq!(winning_hand.points.unwrap().dealer_discard_win, 12_000);
    assert_eq!(winning_hand.points.unwrap().child_discard_win, 8_000);
}

/// 冻结基线 `TestWinningHand.test13`：国士无双荣和，13 番 30 符。
#[test]
fn test13_kokushi_is_yakuman() {
    let tiles = parse("19m19s19p12345677z");
    let args = WinningHandArgs::new(&tiles, &[], tile("1z"), false).with_winds(east(), east());
    let winning_hand = run(&args);

    assert_eq!(winning_hand.pattern_ids(), yaku_set(&["Kokushi"]));
    assert_eq!(winning_hand.fan, 13);
    assert_eq!(winning_hand.minipoints, Some(30));
    assert_eq!(winning_hand.points.unwrap().dealer_discard_win, 48_000);
    assert_eq!(winning_hand.points.unwrap().child_discard_win, 32_000);
}

/// 冻结基线 `TestWinningHand.test14`：平和自摸断幺，原测试只断言役种集合。
#[test]
fn test14_pinhu_tsumo_tanyao() {
    let tiles = parse("567m567p4455677s");
    let args = WinningHandArgs::new(&tiles, &[], tile("3s"), true);
    let winning_hand = run(&args);

    assert_eq!(
        winning_hand.pattern_ids(),
        yaku_set(&["Tsumo", "Pinhu", "Tanyao"])
    );
}

// ==========================================================================
// TestHoraWithCustomOptions
// ==========================================================================

/// 冻结基线 `TestHoraWithCustomOptions.testNotHaveComplexYakuman`。
///
/// `compound_limits = false` 时总番取单一时值最高的役满：字一色 13 与大四喜 26、
/// 四暗刻单骑 26 取最大，期望 13 × 2。
#[test]
fn option_without_compound_limits_takes_highest_single() {
    let tiles = parse("11122233344455z");
    let options = WinningHandOptions {
        compound_limits: false,
        ..WinningHandOptions::default()
    };
    let winning_hand =
        run(&WinningHandArgs::new(&tiles, &[], tile("5z"), true).with_options(options));

    assert_eq!(winning_hand.fan, 13 * 2);
}

/// 冻结基线 `TestHoraWithCustomOptions.testNotHaveMultipleYakuman`。
///
/// `multiple_limits = false` 时大四喜、四暗刻单骑只记单倍役满，但复合仍然成立：
/// 字一色 + 大四喜 + 四暗刻单骑 = 13 × 3。
#[test]
fn option_without_multiple_limits_still_compounds() {
    let tiles = parse("11122233344455z");
    let options = WinningHandOptions {
        multiple_limits: false,
        ..WinningHandOptions::default()
    };
    let winning_hand =
        run(&WinningHandArgs::new(&tiles, &[], tile("5z"), true).with_options(options));

    assert_eq!(winning_hand.fan, 13 * 3);
}

/// 冻结基线 `TestHoraWithCustomOptions.testNotHaveRenpuuJyantouHu`：连风雀头只记 2 符。
#[test]
fn option_without_renpuu_jyantou_hu_scores_40_fu() {
    let tiles = parse("111456p123456s11z");
    let options = WinningHandOptions {
        double_wind_pair_four_fu: false,
        allow_no_yaku: true,
        ..WinningHandOptions::default()
    };
    let winning_hand = run(&WinningHandArgs::new(&tiles, &[], tile("1s"), false)
        .with_winds(east(), east())
        .with_options(options));

    assert_eq!(winning_hand.minipoints, Some(40));
}

/// 冻结基线 `TestHoraWithCustomOptions.testNotAllowKuitan`：副露断幺不成立，番数为 0。
#[test]
fn option_without_kuitan_has_zero_han() {
    let tiles = parse("2233p");
    let melds = [melds("234s"), melds("456s"), melds("567s")];
    let options = WinningHandOptions {
        allow_open_all_simples: false,
        allow_no_yaku: true,
        ..WinningHandOptions::default()
    };
    let winning_hand =
        run(&WinningHandArgs::new(&tiles, &melds, tile("3p"), true).with_options(options));

    assert_eq!(winning_hand.fan, 0);
}

/// 冻结基线 `TestHoraWithCustomOptions.testNotHaveKazoeYakuman`：宝牌极多只到三倍满。
///
/// 冻结基线的 114514 张超过本仓库的 `MAX_BONUS_TILES = 64` 输入上限；
/// 取上限值后仍远高于累计役满所需番数，断言的点数不变。
#[test]
fn option_without_counted_limit_caps_at_sanbaiman() {
    let tiles = parse("111456p123456s11z");
    let options = WinningHandOptions {
        counted_limit: false,
        ..WinningHandOptions::default()
    };
    let winning_hand = run(&WinningHandArgs::new(&tiles, &[], tile("1s"), true)
        .with_bonus_tiles(mahjong_variants::MAX_BONUS_TILES)
        .with_winds(east(), east())
        .with_options(options));

    // 冻结基线 `ParentPoint.Sanbaiman.self_draw`。
    assert_eq!(winning_hand.points.unwrap().dealer_self_draw_each, 12_000);
}

/// 冻结基线 `TestHoraWithCustomOptions.testHaveKiriageMangan`：4 番 30 符切上满贯。
#[test]
fn option_with_round_up_mangan_is_12000() {
    let tiles = parse("123456789p234m44s");
    let options = WinningHandOptions {
        round_up_mangan: true,
        ..WinningHandOptions::default()
    };
    let winning_hand = run(&WinningHandArgs::new(&tiles, &[], tile("9p"), false)
        .with_bonus_tiles(1)
        .with_winds(east(), east())
        .with_options(options));

    // 冻结基线 `ParentPoint.Mangan.ron`。
    assert_eq!(winning_hand.points.unwrap().dealer_discard_win, 12_000);
}

// ==========================================================================
// TestHoraWithCustomOptions.testAotenjou：10 组断言
// ==========================================================================

fn unlimited_points() -> WinningHandOptions {
    WinningHandOptions {
        unlimited_points: true,
        ..WinningHandOptions::default()
    }
}

/// `testAotenjou` 第 1 组：庄家自摸，宝牌 7，`ParentPoint(0, 82000)`。
///
/// 役种只有自摸 1 番，符数为 20 + 幺九暗刻 8 + 连风雀头 4 + 自摸 2 = 增到 40，
/// 青天井下按 `40 × 2^10` 计值。
#[test]
fn unlimited_points_1_dealer_tsumo() {
    let tiles = parse("111456p123456s11z");
    let winning_hand = run(&WinningHandArgs::new(&tiles, &[], tile("1s"), true)
        .with_bonus_tiles(7)
        .with_winds(east(), east())
        .with_options(unlimited_points()));

    assert_eq!(winning_hand.points.unwrap().dealer_self_draw_each, 82_000);
}

/// `testAotenjou` 第 2 组：同一手牌南家自摸，`ChildPoint(0, 82000, 41000)`。
#[test]
fn unlimited_points_2_child_tsumo() {
    let tiles = parse("111456p123456s11z");
    let winning_hand = run(&WinningHandArgs::new(&tiles, &[], tile("1s"), true)
        .with_bonus_tiles(7)
        .with_winds(south(), east())
        .with_options(unlimited_points()));

    assert_eq!(
        winning_hand.points.unwrap().child_self_draw_from_dealer,
        82_000
    );
    assert_eq!(
        winning_hand.points.unwrap().child_self_draw_from_child,
        41_000
    );
}

/// `testAotenjou` 第 3 组：国士无双自摸，青天井并入自摸，`ParentPoint(0, 3932200)`。
#[test]
fn unlimited_points_3_kokushi_with_tsumo() {
    let tiles = parse("19m19p19s12345677z");
    let winning_hand = run(&WinningHandArgs::new(&tiles, &[], tile("6z"), true)
        .with_winds(east(), east())
        .with_options(unlimited_points()));

    assert_eq!(winning_hand.pattern_ids(), yaku_set(&["Kokushi", "Tsumo"]));
    assert_eq!(
        winning_hand.points.unwrap().dealer_self_draw_each,
        3_932_200
    );
}

/// `testAotenjou` 第 4 组：国士无双荣和，宝牌 2 计入，`ChildPoint(15728700, 0, 0)`。
#[test]
fn unlimited_points_4_kokushi_ron_with_bonus_tiles() {
    let tiles = parse("19m19p19s12345677z");
    let winning_hand = run(&WinningHandArgs::new(&tiles, &[], tile("6z"), false)
        .with_bonus_tiles(2)
        .with_winds(south(), east())
        .with_options(unlimited_points()));

    assert_eq!(winning_hand.pattern_ids(), yaku_set(&["Kokushi"]));
    assert_eq!(winning_hand.points.unwrap().child_discard_win, 15_728_700);
}

/// `testAotenjou` 第 5 组：四暗刻不复合三暗刻与对对和。
#[test]
fn unlimited_points_5_suanko_excludes_sananko_and_toitoi() {
    let tiles = parse("333444z333444m55s");
    let winning_hand = run(&WinningHandArgs::new(&tiles, &[], tile("4z"), true)
        .with_winds(south(), east())
        .with_options(unlimited_points()));

    assert_eq!(winning_hand.pattern_ids(), yaku_set(&["Suanko", "Tsumo"]));
}

/// `testAotenjou` 第 6 组：四暗刻单骑不复合对对和。
#[test]
fn unlimited_points_6_suanko_tanki_excludes_toitoi() {
    let tiles = parse("333444z333444m55s");
    let winning_hand = run(&WinningHandArgs::new(&tiles, &[], tile("5s"), false)
        .with_winds(south(), east())
        .with_options(unlimited_points()));

    assert_eq!(winning_hand.pattern_ids(), yaku_set(&["SuankoTanki"]));
}

/// `testAotenjou` 第 7 组：四杠子不复合三杠子与对对和。
#[test]
fn unlimited_points_7_sukantsu_excludes_sankantsu_and_toitoi() {
    let tiles = parse("55s");
    let melds = [
        melds("1111s"),
        melds("2222s"),
        melds("1111p"),
        melds("2222z"),
    ];
    let winning_hand = run(&WinningHandArgs::new(&tiles, &melds, tile("5s"), true)
        .with_winds(south(), east())
        .with_options(unlimited_points()));

    assert_eq!(
        winning_hand.pattern_ids(),
        yaku_set(&["Sukantsu", "SelfWind"])
    );
}

/// `testAotenjou` 第 8 组：字一色不复合混老头与混全带幺九。
#[test]
fn unlimited_points_8_tsuiso_excludes_honroto_and_chanta() {
    let tiles = parse("11444555z");
    let melds = [melds("222z"), melds("333z")];
    let winning_hand =
        run(&WinningHandArgs::new(&tiles, &melds, tile("5z"), true)
            .with_options(unlimited_points()));

    assert_eq!(
        winning_hand.pattern_ids(),
        yaku_set(&["Tsuiso", "Shousushi", "Haku", "Toitoi"])
    );
}

/// `testAotenjou` 第 9 组：清老头不复合混老头与混全带幺九。
#[test]
fn unlimited_points_9_chinroto_excludes_honroto_and_chanta() {
    let tiles = parse("111s111p99m");
    let melds = [melds("999p"), melds("999s")];
    let winning_hand =
        run(&WinningHandArgs::new(&tiles, &melds, tile("1s"), true)
            .with_options(unlimited_points()));

    assert_eq!(
        winning_hand.pattern_ids(),
        yaku_set(&["Chinroto", "Toitoi"])
    );
}

/// `testAotenjou` 第 10 组：大四喜不复合对对和。
#[test]
fn unlimited_points_10_daisushi_excludes_toitoi() {
    let tiles = parse("111222333z77p");
    let melds = [melds("444z")];
    let winning_hand =
        run(&WinningHandArgs::new(&tiles, &melds, tile("1z"), true)
            .with_options(unlimited_points()));

    assert_eq!(
        winning_hand.pattern_ids(),
        yaku_set(&["Daisushi", "Sananko", "Honitsu"])
    );
}

// ==========================================================================
// TestArgsValidation：tiles 分支
// ==========================================================================

/// 冻结基线 `TestArgsValidation.testWithTiles` 的前两条：13 张与 14 张都应通过校验。
#[test]
fn args_validation_accepts_13_and_14_tiles() {
    let thirteen = parse("1112345678999m");
    let args = WinningHandArgs::new(&thirteen, &[], tile("3m"), false);
    assert_eq!(args.validate(), Ok(()));
    assert!(winning_hand(&args).is_ok());

    let fourteen = parse("11123345678999m");
    let args = WinningHandArgs::new(&fourteen, &[], tile("3m"), false);
    assert_eq!(args.validate(), Ok(()));
}

/// 冻结基线 `WinningHandArgsErrorInfo.tilesIsEmpty`：空手牌不合法。
#[test]
fn args_validation_rejects_empty_tiles() {
    let args = WinningHandArgs::new(&[], &[], tile("3m"), false);
    assert_eq!(args.validate(), Err(Error::InvalidTileCount(0)));
}

/// 冻结基线 `WinningHandArgsErrorInfo.tooManyFuro`：副露超过 4 组。
#[test]
fn args_validation_rejects_too_many_furo() {
    let tiles = parse("11m");
    let melds = [
        melds("123m"),
        melds("123m"),
        melds("456m"),
        melds("456m"),
        melds("789m"),
    ];
    let args = WinningHandArgs::new(&tiles, &melds, tile("1m"), false);
    assert_eq!(
        args.validate(),
        Err(Error::TooManyMelds { count: 5, max: 4 })
    );
}

/// 冻结基线 `WinningHandArgsErrorInfo.tilesNumIllegal`：规范化张数不是 13 或 14。
#[test]
fn args_validation_rejects_illegal_tile_count() {
    // 冻结基线 只断言错误类型 `tilesNumIllegal`，这里按 6 + 9 = 15 张给出具体值。
    let six = parse("114567m");
    let three_furo = [melds("123m"), melds("123m"), melds("456m")];
    assert_eq!(
        WinningHandArgs::new(&six, &three_furo, tile("1m"), false).validate(),
        Err(Error::InvalidTileCount(15))
    );

    let two = parse("11m");
    assert_eq!(
        WinningHandArgs::new(&two, &three_furo, tile("1m"), false).validate(),
        Err(Error::InvalidTileCount(11))
    );
}

/// 冻结基线 `WinningHandArgsErrorInfo.agariNotInTiles` 与其否定用例。
#[test]
fn args_validation_checks_agari_membership() {
    let two = parse("11m");
    let four_furo = [melds("123m"), melds("123m"), melds("456m"), melds("456m")];
    assert_eq!(
        WinningHandArgs::new(&two, &four_furo, tile("3m"), false).validate(),
        Err(Error::WinningTileNotInHand(tile("3m")))
    );

    let four = parse("1123m");
    let three_furo = [melds("123m"), melds("456m"), melds("456m")];
    assert_eq!(
        WinningHandArgs::new(&four, &three_furo, tile("4m"), false).validate(),
        Ok(())
    );
}

/// 冻结基线 `WinningHandArgsErrorInfo.anyTileMoreThan4`：门清牌与副露合起来超过 4 张。
#[test]
fn args_validation_rejects_fifth_copy() {
    let four = parse("1123m");
    let three_furo = [melds("123m"), melds("123m"), melds("123m")];
    assert_eq!(
        WinningHandArgs::new(&four, &three_furo, tile("4m"), false).validate(),
        Err(Error::TooManyCopies {
            tile: tile("1m"),
            copies: 4
        })
    );
}

/// 14 张规范化手牌必须包含和牌张。
#[test]
fn args_validation_requires_agari_in_14_tiles() {
    let two = parse("12m");
    let four_furo = [melds("123m"), melds("456m"), melds("789p"), melds("123s")];
    let args = WinningHandArgs::new(&two, &four_furo, tile("3m"), false);
    assert_eq!(
        args.validate(),
        Err(Error::WinningTileNotInHand(tile("3m")))
    );
}

/// 回归：副露面子已经固定，不能作为和牌张完成的那个面子。
///
/// 手牌 `34m999s99p` + 吃 `123m` + 碰 `111z`，荣和 `2m`：只有 `34m` 的
/// 两面听一种解释。曾把 `123m` 也算成嵌张，凭空多出一个和牌形。
#[test]
fn furo_chi_never_forms_winning_meld() {
    let variant = Variant::riichi();
    let hand = Hand::parse("34m999s99p", &variant.catalog)
        .expect("手牌应可解析")
        .with_melds(vec![melds("123m"), melds("111z")]);
    let winning_tile = tile("2m");

    let shapes = winning_shapes(
        &hand,
        winning_tile,
        false,
        &variant,
        &HandContext::default(),
    )
    .expect("应得到和牌形");
    assert_eq!(shapes.len(), 1, "只有门清两面一种解释");
    assert_eq!(shapes[0].wait, Wait::TwoSided);
    assert_eq!(shapes[0].winning_meld, Some(0));

    let args = WinningHandArgs::new(hand.tiles(), hand.melds(), winning_tile, false)
        .with_winds(east(), east());
    let winning_hand = run(&args);
    assert_eq!(
        winning_hand.pattern_ids(),
        yaku_set(&["RoundWind", "SelfWind"])
    );
    assert_eq!(winning_hand.fan, 2);
    // 20 底 + 役牌明刻 4 + 幺九暗刻 8 = 32 → 40 符；两面听不加符。
    assert_eq!(winning_hand.minipoints, Some(40));
    assert_eq!(winning_hand.points.unwrap().dealer_discard_win, 3_900);
}
