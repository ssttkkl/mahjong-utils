//! 向听分析对拍测试：期望值全部取自 Kotlin `TestShanten.kt`（冻结实现）。
//!
//! 迁移口径：
//! - `ShantenWithoutGot.shantenNum` → [`mahjong_core::EfficiencyInfo::distance`]
//! - `ShantenWithoutGot.structuralShantenNum` → [`mahjong_core::EfficiencyInfo::structural_distance`]。
//!   Kotlin 数据类的默认值就是 `shantenNum`，而测试用
//!   `assertEquals(expected, result.shantenInfo)` 比较整个数据类，因此未显式写出的
//!   `structuralShantenNum` 同样是被断言的期望值。
//! - `advance` / `goodShapeAdvance` → 同名字段，按牌张文本排序后比较。
//! - `advanceNum` / `goodShapeAdvanceNum` → `advance_count` / `good_shape_advance_count`。
//! - `improvement` / `goodShapeImprovement` → `improvement` / `good_shape_improvement`，
//!   每一项对应 Kotlin `Improvement(discard, advance, advanceNum)`。
//! - `discardToAdvance` / `ankanToAdvance` → `discard_to_distance` / `concealed_quad_to_advance`。
//! - `regularShanten` / `chitoiShanten` / `kokushiShanten` → 同名分项入口。
//!
//! 定缺相关的期望不在本文件：Kotlin 冻结实现没有定缺，相关用例见 `baseline.rs`。

use std::collections::BTreeMap;

use mahjong_core::{
    hand_efficiency, hand_efficiency_with_options, parse_tiles, regular_distance,
    regular_distance_with_options, seven_pairs_distance, seven_pairs_distance_with_options,
    thirteen_orphans_distance, thirteen_orphans_distance_with_options, EfficiencyInfo,
    EfficiencyOptions, Hand, HandContext, Improvement, Meld, Tile, Variant,
};

/// 全部幺九牌：`Tile.allYaochu`。
const ALL_YAOCHU: &str = "19m19p19s1234567z";
/// 除赤宝牌以外的全部牌种：`Tile.allExcludeAkaDora`。
const ALL_EXCLUDE_AKA: &str = "123456789m123456789p123456789s1234567z";

fn tile(text: &str) -> Tile {
    Tile::parse(text).unwrap_or_else(|error| panic!("牌张 {text} 应可解析：{error}"))
}

fn hand(text: &str) -> Hand {
    let variant = Variant::riichi();
    Hand::parse(text, &variant.catalog)
        .unwrap_or_else(|error| panic!("手牌 {text} 应可解析：{error}"))
}

fn with_options(best_only: bool) -> EfficiencyOptions {
    EfficiencyOptions { best_only }
}

fn analyze_union(text: &str, best_only: bool) -> EfficiencyInfo {
    let variant = Variant::riichi();
    hand_efficiency_with_options(
        &hand(text),
        &variant,
        &HandContext::default(),
        with_options(best_only),
    )
    .unwrap_or_else(|error| panic!("手牌 {text} 应可分析：{error}"))
}

fn analyze_regular(text: &str, best_only: bool) -> EfficiencyInfo {
    let variant = Variant::riichi();
    regular_distance_with_options(
        &hand(text),
        &variant,
        &HandContext::default(),
        with_options(best_only),
    )
    .unwrap_or_else(|error| panic!("手牌 {text} 应可分析：{error}"))
}

fn analyze_chitoi(text: &str, best_only: bool) -> EfficiencyInfo {
    let variant = Variant::riichi();
    seven_pairs_distance_with_options(
        &hand(text),
        &variant,
        &HandContext::default(),
        with_options(best_only),
    )
    .unwrap_or_else(|error| panic!("手牌 {text} 应可分析：{error}"))
}

fn analyze_kokushi(text: &str, best_only: bool) -> EfficiencyInfo {
    let variant = Variant::riichi();
    thirteen_orphans_distance_with_options(
        &hand(text),
        &variant,
        &HandContext::default(),
        with_options(best_only),
    )
    .unwrap_or_else(|error| panic!("手牌 {text} 应可分析：{error}"))
}

/// 一组改良期望。
type Improvements = Vec<(&'static str, Vec<ImprovementSpec>)>;

/// 便于与期望逐项比较的改良视图：牌张文本 → 打法列表。
type RenderedImprovements = Vec<(String, Vec<(String, Vec<String>, u32)>)>;

/// Kotlin `Improvement(discard, advance, advanceNum)` 的期望。
#[derive(Clone, Debug)]
struct ImprovementSpec {
    discard: &'static str,
    advance: &'static str,
    advance_count: u32,
}

fn imp(discard: &'static str, advance: &'static str, advance_count: u32) -> ImprovementSpec {
    ImprovementSpec {
        discard,
        advance,
        advance_count,
    }
}

/// 一条向听期望。未写出的字段按 Kotlin 数据类默认值处理。
#[derive(Clone, Default)]
struct Spec {
    distance: i8,
    /// `None` 表示沿用 `distance`（Kotlin `structuralShantenNum` 的默认值）。
    structural_distance: Option<i8>,
    advance: &'static str,
    advance_count: u32,
    /// `None` 表示 Kotlin 的 `null`；`Some("")` 表示空集。
    good_shape_advance: Option<&'static str>,
    good_shape_advance_count: Option<u32>,
    improvement: Option<Improvements>,
    improvement_count: Option<u32>,
    good_shape_improvement: Option<Improvements>,
    good_shape_improvement_count: Option<u32>,
    discard_to_distance: Option<Vec<(&'static str, Spec)>>,
    concealed_quad_to_advance: Option<Vec<(&'static str, Spec)>>,
}

/// 一组牌张文本的排序结果，便于与 Kotlin 的 `Set<Tile>` 比较。
fn sorted_text(tiles: &[Tile]) -> Vec<String> {
    let mut text: Vec<String> = tiles.iter().map(|tile| tile.to_string()).collect();
    text.sort();
    text
}

fn expected_text(text: &str) -> Vec<String> {
    let mut tiles: Vec<String> = parse_tiles(text)
        .unwrap_or_else(|error| panic!("期望牌张 {text} 应可解析：{error}"))
        .into_iter()
        .map(|tile| tile.to_string())
        .collect();
    tiles.sort();
    tiles
}

fn improvement_actual(list: &[(Tile, Vec<Improvement>)]) -> RenderedImprovements {
    list.iter()
        .map(|(tile, items)| {
            let items = items
                .iter()
                .map(|item| {
                    (
                        item.discard.to_string(),
                        sorted_text(&item.advance),
                        item.advance_count,
                    )
                })
                .collect();
            (tile.to_string(), items)
        })
        .collect()
}

fn improvement_expected(list: &Improvements) -> RenderedImprovements {
    list.iter()
        .map(|(tile, items)| {
            let items = items
                .iter()
                .map(|item| {
                    (
                        item.discard.to_owned(),
                        expected_text(item.advance),
                        item.advance_count,
                    )
                })
                .collect();
            (tile.to_string(), items)
        })
        .collect()
}

/// 逐字段比较一条向听期望。
fn check(actual: &EfficiencyInfo, expected: &Spec, label: &str) {
    assert_eq!(actual.distance, expected.distance, "{label} 的 shantenNum");
    assert_eq!(
        actual.structural_distance,
        expected.structural_distance.unwrap_or(expected.distance),
        "{label} 的 structuralShantenNum"
    );
    assert_eq!(actual.dead_tiles, 0, "{label} 没有定缺死牌");
    assert_eq!(
        sorted_text(&actual.advance),
        expected_text(expected.advance),
        "{label} 的 advance"
    );
    assert_eq!(
        actual.advance_count, expected.advance_count,
        "{label} 的 advanceNum"
    );

    // Kotlin 数据类的默认值由 shantenNum 决定：好型进张只看一向听，改良只看听牌。
    // 期望里没有写出的字段按这些默认值比较，写出的字段以写出的为准。
    // 已摸牌结果（Kotlin `ShantenWithGot`）没有这些字段，只看未摸牌结果。
    let without_got = expected.discard_to_distance.is_none();
    let default_good_shape = if expected.distance == 1 && without_got {
        Some("")
    } else {
        None
    };
    let default_good_shape_num = if expected.distance == 1 && without_got {
        Some(0)
    } else {
        None
    };
    let default_improvement = if expected.distance == 0 && without_got {
        Some(Vec::new())
    } else {
        None
    };
    let default_improvement_num = if expected.distance == 0 && without_got {
        Some(0)
    } else {
        None
    };

    match expected.good_shape_advance.or(default_good_shape) {
        None => assert_eq!(
            actual.good_shape_advance, None,
            "{label} 的 goodShapeAdvance 应为 null"
        ),
        Some(text) => assert_eq!(
            actual
                .good_shape_advance
                .as_ref()
                .map(|list| sorted_text(list))
                .unwrap_or_default(),
            expected_text(text),
            "{label} 的 goodShapeAdvance"
        ),
    }
    assert_eq!(
        actual.good_shape_advance_count,
        expected.good_shape_advance_count.or(default_good_shape_num),
        "{label} 的 goodShapeAdvanceNum"
    );

    match expected.improvement.clone().or(default_improvement.clone()) {
        None => assert_eq!(actual.improvement, None, "{label} 的 improvement 应为 null"),
        Some(spec) => assert_eq!(
            improvement_actual(actual.improvement.as_deref().unwrap_or(&[])),
            improvement_expected(&spec),
            "{label} 的 improvement"
        ),
    }
    assert_eq!(
        actual.improvement_count,
        expected.improvement_count.or(default_improvement_num),
        "{label} 的 improvementNum"
    );

    match expected
        .good_shape_improvement
        .clone()
        .or(default_improvement)
    {
        None => assert_eq!(
            actual.good_shape_improvement, None,
            "{label} 的 goodShapeImprovement 应为 null"
        ),
        Some(spec) => assert_eq!(
            improvement_actual(actual.good_shape_improvement.as_deref().unwrap_or(&[])),
            improvement_expected(&spec),
            "{label} 的 goodShapeImprovement"
        ),
    }
    assert_eq!(
        actual.good_shape_improvement_count,
        expected
            .good_shape_improvement_count
            .or(default_improvement_num),
        "{label} 的 goodShapeImprovementNum"
    );

    // Kotlin 用不同的数据类型区分两种结果：写了 discardToAdvance 就是已摸牌期望，
    // 此时 ankanToAdvance 的默认值是空映射；未摸牌期望没有这两个字段。
    let with_got = expected.discard_to_distance.is_some();
    check_map(
        actual.discard_to_distance.as_deref(),
        expected.discard_to_distance.as_deref(),
        &format!("{label} 的 discardToAdvance"),
    );
    let ankan = if with_got {
        Some(
            expected
                .concealed_quad_to_advance
                .clone()
                .unwrap_or_default(),
        )
    } else {
        None
    };
    check_map(
        actual.concealed_quad_to_advance.as_deref(),
        ankan.as_deref(),
        &format!("{label} 的 ankanToAdvance"),
    );
}

fn check_map(
    actual: Option<&[(Tile, EfficiencyInfo)]>,
    expected: Option<&[(&str, Spec)]>,
    label: &str,
) {
    let Some(expected) = expected else {
        assert!(actual.is_none(), "{label} 应为 null");
        return;
    };
    let actual = actual.unwrap_or_else(|| panic!("{label} 不应为 null"));
    let mut actual_keys: Vec<String> = actual.iter().map(|(tile, _)| tile.to_string()).collect();
    actual_keys.sort();
    let mut expected_keys: Vec<String> = expected
        .iter()
        .map(|(text, _)| {
            let mut tiles = parse_tiles(text)
                .unwrap_or_else(|error| panic!("期望牌张 {text} 应可解析：{error}"));
            assert_eq!(tiles.len(), 1, "{label} 的键 {text} 应是单张牌");
            tiles.remove(0).to_string()
        })
        .collect();
    expected_keys.sort();
    assert_eq!(actual_keys, expected_keys, "{label} 的键集合");

    let by_tile: BTreeMap<String, &EfficiencyInfo> = actual
        .iter()
        .map(|(tile, info)| (tile.to_string(), info))
        .collect();
    for (text, spec) in expected {
        let key = tile(text).to_string();
        let sub = by_tile
            .get(&key)
            .unwrap_or_else(|| panic!("{label} 缺少弃牌 {key}"));
        check(sub, spec, &format!("{label}[{key}]"));
    }
}

fn check_union(text: &str, expected: &Spec, label: &str) {
    check(&analyze_union(text, false), expected, label);
}

// ---------------------------------------------------------------------------
// Kotlin `TestShanten.testRegularWithoutGot`
// ---------------------------------------------------------------------------

#[test]
fn test_regular_without_got() {
    check(
        &analyze_regular("34568m235p68s", false),
        &Spec {
            distance: 2,
            advance: "3678m12345p678s",
            advance_count: 40,
            ..Spec::default()
        },
        "34568m235p68s",
    );
    check(
        &analyze_regular("112233p44556s12z", false),
        &Spec {
            distance: 1,
            advance: "36s12z",
            advance_count: 13,
            good_shape_advance: Some("12z"),
            good_shape_advance_count: Some(6),
            ..Spec::default()
        },
        "112233p44556s12z",
    );
    check(
        &analyze_regular("114514p1919810s", false),
        &Spec {
            distance: 2,
            advance: "234567p3456789s",
            advance_count: 45,
            ..Spec::default()
        },
        "114514p1919810s",
    );
}

// ---------------------------------------------------------------------------
// Kotlin `TestShanten.testWithoutGot`
// ---------------------------------------------------------------------------

#[test]
fn test_without_got_two_shanten() {
    check_union(
        "34568m235p68s",
        &Spec {
            distance: 2,
            advance: "3678m12345p678s",
            advance_count: 40,
            ..Spec::default()
        },
        "34568m235p68s",
    );
    check_union(
        "114514p1919810s",
        &Spec {
            distance: 2,
            advance: "234567p3456789s",
            advance_count: 45,
            ..Spec::default()
        },
        "114514p1919810s",
    );
    check_union(
        "119m19p19266s135z",
        &Spec {
            distance: 3,
            advance: "2467z",
            advance_count: 16,
            ..Spec::default()
        },
        "119m19p19266s135z",
    );
    check_union(
        "19m19p19266s1235z",
        &Spec {
            distance: 3,
            advance: ALL_YAOCHU,
            advance_count: 42,
            ..Spec::default()
        },
        "19m19p19266s1235z",
    );
    check_union(
        "1119m19p19s12355z",
        &Spec {
            distance: 2,
            advance: "467z",
            advance_count: 12,
            ..Spec::default()
        },
        "1119m19p19s12355z",
    );
}

#[test]
fn test_without_got_one_shanten() {
    check_union(
        "3344z6699p11345s",
        &Spec {
            distance: 1,
            advance: "345s",
            advance_count: 9,
            good_shape_advance: Some(""),
            good_shape_advance_count: Some(0),
            ..Spec::default()
        },
        "3344z6699p11345s",
    );
    check_union(
        "112233p44556s12z",
        &Spec {
            distance: 1,
            advance: "36s12z",
            advance_count: 13,
            good_shape_advance: Some("12z"),
            good_shape_advance_count: Some(6),
            ..Spec::default()
        },
        "112233p44556s12z",
    );
}

#[test]
fn test_without_got_tenpai_with_improvement() {
    let improvement = vec![
        ("1p", vec![imp("6p", "47p", 7)]),
        ("3p", vec![imp("5p", "14p", 7)]),
        ("4p", vec![imp("6p", "147p", 10)]),
        ("6p", vec![imp("5p", "147p", 11)]),
        ("7p", vec![imp("6p", "147p", 10)]),
        ("3s", vec![imp("2s", "14s", 8)]),
    ];
    check_union(
        "22s23455666p345m",
        &Spec {
            distance: 0,
            advance: "5p2s",
            advance_count: 4,
            improvement: Some(improvement.clone()),
            improvement_count: Some(19),
            good_shape_improvement: Some(improvement),
            good_shape_improvement_count: Some(19),
            ..Spec::default()
        },
        "22s23455666p345m",
    );
    check_union(
        "1112345678999p",
        &Spec {
            distance: 0,
            advance: "123456789p",
            advance_count: 23,
            improvement: Some(Vec::new()),
            improvement_count: Some(0),
            good_shape_improvement: Some(Vec::new()),
            good_shape_improvement_count: Some(0),
            ..Spec::default()
        },
        "1112345678999p",
    );
}

#[test]
fn test_without_got_kokushi_and_chitoi() {
    check(
        &analyze_kokushi("119m19p19s123456z", false),
        &Spec {
            distance: 0,
            advance: "7z",
            advance_count: 4,
            improvement: Some(Vec::new()),
            improvement_count: Some(0),
            good_shape_improvement: Some(Vec::new()),
            good_shape_improvement_count: Some(0),
            ..Spec::default()
        },
        "119m19p19s123456z",
    );

    // Kotlin: (Tile.all.filter { it.num != 0 } - Tile.parseTiles("12345z").toSet()).toSet()
    let advance = parse_tiles(ALL_EXCLUDE_AKA)
        .unwrap()
        .into_iter()
        .filter(|tile| !matches!(tile.to_string().as_str(), "1z" | "2z" | "3z" | "4z" | "5z"))
        .collect::<Vec<Tile>>();
    let mut expected = Spec {
        distance: 2,
        advance_count: 115,
        ..Spec::default()
    };
    let info = analyze_chitoi("1111223344556z", false);
    assert_eq!(
        info.distance, expected.distance,
        "1111223344556z 的 shantenNum"
    );
    assert_eq!(
        info.structural_distance, expected.distance,
        "1111223344556z 的 structuralShantenNum"
    );
    assert_eq!(info.dead_tiles, 0);
    assert_eq!(
        sorted_text(&info.advance),
        sorted_text(&advance),
        "1111223344556z 的 advance"
    );
    assert_eq!(info.advance_count, expected.advance_count);
    assert_eq!(info.good_shape_advance, None, "两向听不算好型进张");
    assert_eq!(info.improvement, None, "两向听不算改良");
    expected.advance = "";
}

// ---------------------------------------------------------------------------
// Kotlin `TestShanten.testWaitOnFifthCopyIsNotTenpai`
// ---------------------------------------------------------------------------

#[test]
fn test_wait_on_fifth_copy_is_not_tenpai() {
    let info = analyze_union("111z222z333z4444z", false);
    assert_eq!(info.distance, 1, "等待的第五张牌不存在");
    assert_eq!(info.structural_distance, 0, "结构上已听牌");
    assert!(info.advance.is_empty(), "进张应为空");
    assert_eq!(info.advance_count, 0);
}

#[test]
fn test_wait_on_fifth_copy_with_furo() {
    let variant = Variant::riichi();
    let hand = Hand::parse("111z222z333z4z", &variant.catalog)
        .expect("可解析手牌")
        .with_melds(vec![Meld::pung(tile("4z"))]);
    let info = hand_efficiency(&hand, &variant, &HandContext::default()).expect("可分析手牌");
    assert_eq!(info.distance, 1);
    assert_eq!(info.structural_distance, 0);
    assert!(info.advance.is_empty());
}

#[test]
fn test_wait_on_fifth_copy_fourteen_tiles() {
    let info = analyze_union("111z222z3333z4444z", false);
    assert_eq!(info.distance, 1);
    assert_eq!(info.structural_distance, 0);
    let discards = info
        .discard_to_distance
        .as_ref()
        .expect("已摸牌手牌应给出弃牌结果");
    assert!(!discards.is_empty());
    assert!(
        discards.iter().any(|(_, sub)| sub.structural_distance == 0),
        "存在结构听牌的打法"
    );
    assert!(
        discards.iter().all(|(_, sub)| sub.distance > 0),
        "所有打法的有效向听都不为 0"
    );
}

/// Kotlin `testStructuralShantenIsSerializedEvenWhenDifferentFromShanten`
/// 断言 `structuralShantenNum` 与 `shantenNum` 不同时仍然保留。
/// Rust 侧没有 serde 依赖，改为直接断言字段，序列化契约由绑定层负责。
#[test]
fn test_structural_shanten_kept_when_different_from_shanten() {
    let info = analyze_union("111z222z333z4444z", false);
    assert_eq!(info.distance, 1);
    assert_eq!(info.structural_distance, 0);
}

// ---------------------------------------------------------------------------
// Kotlin `TestShanten.testWithGot`
// ---------------------------------------------------------------------------

#[test]
fn test_with_got_12233344445556s() {
    let improvement_2s = vec![
        ("2s", vec![imp("3s", "1567s", 11)]),
        ("6s", vec![imp("3s", "12567s", 12)]),
    ];
    let improvement_5s = vec![
        ("2s", vec![imp("1s", "23567s", 10)]),
        ("3s", vec![imp("1s", "267s", 9), imp("5s", "127s", 9)]),
        ("5s", vec![imp("3s", "1567s", 10)]),
        ("6s", vec![imp("3s", "1567s", 10)]),
    ];
    let improvement_6s = vec![("6s", vec![imp("3s", "1567s", 10)])];
    let improvement_1s = vec![
        ("1s", vec![imp("3s", "1567s", 10)]),
        ("3s", vec![imp("2s", "1567s", 11)]),
        ("4s", vec![imp("3s", "12567s", 13), imp("5s", "12367s", 13)]),
        ("6s", vec![imp("5s", "2367s", 9)]),
        ("7s", vec![imp("2s", "13578s", 12), imp("5s", "12367s", 12)]),
        ("8s", vec![imp("2s", "78s", 7)]),
    ];
    let improvement_4s = vec![
        ("1s", vec![imp("3s", "124567s", 12)]),
        ("3s", vec![imp("2s", "4567s", 8)]),
        ("4s", vec![imp("3s", "1567s", 11)]),
        ("6s", vec![imp("3s", "12456s", 8)]),
        ("7s", vec![imp("2s", "134578s", 12)]),
        ("8s", vec![imp("2s", "78s", 7)]),
    ];

    check_union(
        "12233344445556s",
        &Spec {
            distance: 0,
            discard_to_distance: Some(vec![
                (
                    "3s",
                    Spec {
                        distance: 0,
                        advance: "1567s",
                        advance_count: 11,
                        ..Spec::default()
                    },
                ),
                (
                    "2s",
                    Spec {
                        distance: 0,
                        advance: "1357s",
                        advance_count: 9,
                        improvement: Some(improvement_2s.clone()),
                        improvement_count: Some(5),
                        good_shape_improvement: Some(improvement_2s),
                        good_shape_improvement_count: Some(5),
                        ..Spec::default()
                    },
                ),
                (
                    "5s",
                    Spec {
                        distance: 0,
                        advance: "17s",
                        advance_count: 7,
                        improvement: Some(improvement_5s.clone()),
                        improvement_count: Some(7),
                        good_shape_improvement: Some(improvement_5s),
                        good_shape_improvement_count: Some(7),
                        ..Spec::default()
                    },
                ),
                (
                    "6s",
                    Spec {
                        distance: 0,
                        advance: "1235s",
                        advance_count: 7,
                        improvement: Some(improvement_6s.clone()),
                        improvement_count: Some(3),
                        good_shape_improvement: Some(improvement_6s),
                        good_shape_improvement_count: Some(3),
                        ..Spec::default()
                    },
                ),
                (
                    "1s",
                    Spec {
                        distance: 0,
                        advance: "25s",
                        advance_count: 3,
                        improvement: Some(improvement_1s.clone()),
                        improvement_count: Some(15),
                        good_shape_improvement: Some(improvement_1s),
                        good_shape_improvement_count: Some(15),
                        ..Spec::default()
                    },
                ),
                (
                    "4s",
                    Spec {
                        distance: 0,
                        advance: "25s",
                        advance_count: 3,
                        improvement: Some(improvement_4s.clone()),
                        improvement_count: Some(15),
                        good_shape_improvement: Some(improvement_4s),
                        good_shape_improvement_count: Some(15),
                        ..Spec::default()
                    },
                ),
            ]),
            concealed_quad_to_advance: Some(vec![(
                "4s",
                Spec {
                    distance: 1,
                    advance: "1235678s",
                    advance_count: 18,
                    good_shape_advance: Some("1237s"),
                    good_shape_advance_count: Some(10),
                    ..Spec::default()
                },
            )]),
            ..Spec::default()
        },
        "12233344445556s",
    );
}

#[test]
fn test_with_got_34568m235p368s() {
    let discard = |distance: i8, advance: &'static str, advance_count: u32| Spec {
        distance,
        advance,
        advance_count,
        ..Spec::default()
    };
    check_union(
        "34568m235p368s",
        &Spec {
            distance: 2,
            discard_to_distance: Some(vec![
                ("5p", discard(2, "3678m1234p3678s", 40)),
                ("3s", discard(2, "3678m12345p678s", 40)),
                ("2p", discard(2, "3678m345p3678s", 36)),
                ("8m", discard(2, "36m1245p37s", 27)),
                ("3m", discard(2, "8m1245p37s", 24)),
                ("6m", discard(2, "8m1245p37s", 24)),
                ("6s", discard(2, "7m1245p38s", 24)),
                ("8s", discard(2, "7m1245p36s", 24)),
                ("3p", discard(2, "7m25p37s", 17)),
                ("4m", discard(3, "345678m12345p3678s", 49)),
                ("5m", discard(3, "2345678m12345p3678s", 53)),
            ]),
            ..Spec::default()
        },
        "34568m235p368s",
    );
}

#[test]
fn test_with_got_3344z6699p11345s8m() {
    let one_shanten = |advance: &'static str| Spec {
        distance: 1,
        advance,
        advance_count: 9,
        good_shape_advance: Some(""),
        good_shape_advance_count: Some(0),
        ..Spec::default()
    };
    let two_shanten = Spec {
        distance: 2,
        advance: "8m69p1345s34z",
        advance_count: 22,
        ..Spec::default()
    };
    check_union(
        "3344z6699p11345s8m",
        &Spec {
            distance: 1,
            discard_to_distance: Some(vec![
                ("8m", one_shanten("345s")),
                ("3s", one_shanten("8m45s")),
                ("4s", one_shanten("8m35s")),
                ("5s", one_shanten("8m34s")),
                ("3z", two_shanten.clone()),
                ("4z", two_shanten.clone()),
                ("6p", two_shanten.clone()),
                ("9p", two_shanten.clone()),
                ("1s", two_shanten),
            ]),
            ..Spec::default()
        },
        "3344z6699p11345s8m",
    );
}

#[test]
fn test_with_got_complete_hands_with_best_only() {
    check(
        &analyze_union("11123456789999p", true),
        &Spec {
            distance: -1,
            discard_to_distance: Some(Vec::new()),
            ..Spec::default()
        },
        "11123456789999p",
    );
    check(
        &analyze_union("11223344556677z", true),
        &Spec {
            distance: -1,
            discard_to_distance: Some(Vec::new()),
            ..Spec::default()
        },
        "11223344556677z",
    );
}

#[test]
fn test_with_got_112233p44556s127z() {
    let one_shanten = |advance: &'static str, good: &'static str, good_num: u32| Spec {
        distance: 1,
        advance,
        advance_count: 13,
        good_shape_advance: Some(good),
        good_shape_advance_count: Some(good_num),
        ..Spec::default()
    };
    let two_shanten = |advance: &'static str, advance_count: u32| Spec {
        distance: 2,
        advance,
        advance_count,
        ..Spec::default()
    };
    check_union(
        "112233p44556s127z",
        &Spec {
            distance: 1,
            discard_to_distance: Some(vec![
                ("1z", one_shanten("36s27z", "27z", 6)),
                ("2z", one_shanten("36s17z", "17z", 6)),
                ("7z", one_shanten("36s12z", "12z", 6)),
                (
                    "6s",
                    Spec {
                        distance: 1,
                        advance: "127z",
                        advance_count: 9,
                        good_shape_advance: Some(""),
                        good_shape_advance_count: Some(0),
                        ..Spec::default()
                    },
                ),
                ("1p", two_shanten("14p36s127z", 22)),
                ("2p", two_shanten("2p36s127z", 18)),
                ("3p", two_shanten("3p36s127z", 18)),
                ("4s", two_shanten("34567s127z", 24)),
                ("5s", two_shanten("234567s127z", 28)),
            ]),
            ..Spec::default()
        },
        "112233p44556s127z",
    );
}

#[test]
fn test_with_got_114514p1919810s8p() {
    let two_shanten = |advance: &'static str, advance_count: u32| Spec {
        distance: 2,
        advance,
        advance_count,
        ..Spec::default()
    };
    check_union(
        "114514p1919810s8p",
        &Spec {
            distance: 2,
            discard_to_distance: Some(vec![
                ("8s", two_shanten("2p3p4p5p6p7p8p9p3s4s5s6s7s9s", 49)),
                ("8p", two_shanten("2p3p4p5p6p7p3s4s5s6s7s8s9s", 45)),
                ("4p", two_shanten("3p6p7p8p9p3s4s5s6s7s8s9s", 43)),
                ("9s", two_shanten("3p4p5p6p7p8p9p3s4s5s6s7s", 43)),
                ("5p", two_shanten("4p6p7p8p9p3s4s5s6s7s8s9s", 41)),
                ("5s", two_shanten("2p3p4p5p6p7p8p9p6s7s8s9s", 41)),
                ("1p", two_shanten("5p8p5s8s", 12)),
                ("1s", two_shanten("5p8p5s8s", 12)),
            ]),
            ..Spec::default()
        },
        "114514p1919810s8p",
    );
}

#[test]
fn test_with_got_4456m3334556p345s() {
    let improvement_5p = vec![
        ("3m", vec![imp("3p", "25m", 7), imp("6p", "25m", 7)]),
        ("5m", vec![imp("3p", "36m", 7), imp("6p", "36m", 7)]),
        ("1p", vec![imp("4m", "12p", 7)]),
        ("2p", vec![imp("4m", "1247p", 14)]),
        ("4p", vec![imp("4m", "2457p", 12)]),
        ("5p", vec![imp("4m", "457p", 8)]),
        ("7p", vec![imp("4m", "24578p", 16)]),
        ("8p", vec![imp("4m", "78p", 7)]),
    ];
    let improvement_4m = vec![("2p", vec![imp("5p", "1247p", 14)])];
    check(
        &analyze_union("4456m3334556p345s", true),
        &Spec {
            distance: 0,
            discard_to_distance: Some(vec![
                (
                    "4m",
                    Spec {
                        distance: 0,
                        advance: "457p",
                        advance_count: 9,
                        improvement: Some(improvement_4m.clone()),
                        improvement_count: Some(4),
                        good_shape_improvement: Some(improvement_4m),
                        good_shape_improvement_count: Some(4),
                        ..Spec::default()
                    },
                ),
                (
                    "5p",
                    Spec {
                        distance: 0,
                        advance: "47m",
                        advance_count: 6,
                        improvement: Some(improvement_5p.clone()),
                        improvement_count: Some(28),
                        good_shape_improvement: Some(improvement_5p),
                        good_shape_improvement_count: Some(28),
                        ..Spec::default()
                    },
                ),
            ]),
            ..Spec::default()
        },
        "4456m3334556p345s",
    );
}

#[test]
fn test_with_got_35m11223399p7799s() {
    let tenpai = |advance: &'static str, advance_count: u32| Spec {
        distance: 0,
        advance,
        advance_count,
        ..Spec::default()
    };
    let one_shanten = |advance: &'static str, advance_count: u32| Spec {
        distance: 1,
        advance,
        advance_count,
        good_shape_advance: Some(""),
        good_shape_advance_count: Some(0),
        ..Spec::default()
    };
    check_union(
        "35m11223399p7799s",
        &Spec {
            distance: 0,
            discard_to_distance: Some(vec![
                ("3m", tenpai("5m", 3)),
                ("5m", tenpai("3m", 3)),
                ("7s", one_shanten("3m4m5m9p7s8s9s", 20)),
                ("9s", one_shanten("3m4m5m9p7s8s9s", 20)),
                ("9p", one_shanten("3m4m5m9p7s9s", 16)),
                ("1p", one_shanten("3m5m1p", 8)),
                ("2p", one_shanten("3m5m2p", 8)),
                ("3p", one_shanten("3m5m3p", 8)),
            ]),
            ..Spec::default()
        },
        "35m11223399p7799s",
    );
}

// ---------------------------------------------------------------------------
// Kotlin `TestShanten.testKokushiWithGot`
// ---------------------------------------------------------------------------

#[test]
fn test_kokushi_with_got_119m19p19266s135z3s() {
    let three_shanten = |advance: &'static str, advance_count: u32| Spec {
        distance: 3,
        advance,
        advance_count,
        ..Spec::default()
    };
    let four_shanten = |advance: &'static str, advance_count: u32| Spec {
        distance: 4,
        advance,
        advance_count,
        ..Spec::default()
    };
    check(
        &analyze_kokushi("119m19p19266s135z3s", false),
        &Spec {
            distance: 3,
            discard_to_distance: Some(vec![
                ("2s", three_shanten("2467z", 16)),
                ("6s", three_shanten("2467z", 16)),
                ("3s", three_shanten("2467z", 16)),
                ("1m", four_shanten(ALL_YAOCHU, 42)),
                ("9m", four_shanten("2467z9m", 19)),
                ("1p", four_shanten("2467z1p", 19)),
                ("9p", four_shanten("2467z9p", 19)),
                ("1s", four_shanten("2467z1s", 19)),
                ("9s", four_shanten("2467z9s", 19)),
                ("1z", four_shanten("2467z1z", 19)),
                ("3z", four_shanten("2467z3z", 19)),
                ("5z", four_shanten("2467z5z", 19)),
            ]),
            ..Spec::default()
        },
        "119m19p19266s135z3s",
    );
}

#[test]
fn test_kokushi_with_got_best_only() {
    let three_shanten = |advance: &'static str, advance_count: u32| Spec {
        distance: 3,
        advance,
        advance_count,
        ..Spec::default()
    };
    check(
        &analyze_kokushi("19m19p19266s1235z3s", true),
        &Spec {
            distance: 3,
            discard_to_distance: Some(vec![
                ("2s", three_shanten(ALL_YAOCHU, 42)),
                ("6s", three_shanten(ALL_YAOCHU, 42)),
                ("3s", three_shanten(ALL_YAOCHU, 42)),
            ]),
            ..Spec::default()
        },
        "19m19p19266s1235z3s",
    );

    let two_shanten = |advance: &'static str, advance_count: u32| Spec {
        distance: 2,
        advance,
        advance_count,
        ..Spec::default()
    };
    check(
        &analyze_kokushi("1119m19p19s12355z3s", true),
        &Spec {
            distance: 2,
            discard_to_distance: Some(vec![
                ("1m", two_shanten("467z", 12)),
                ("5z", two_shanten("467z", 12)),
                ("3s", two_shanten("467z", 12)),
            ]),
            ..Spec::default()
        },
        "1119m19p19s12355z3s",
    );

    let tenpai = |advance: &'static str, advance_count: u32| Spec {
        distance: 0,
        advance,
        advance_count,
        ..Spec::default()
    };
    check(
        &analyze_kokushi("19m19p19s12345566z", true),
        &Spec {
            distance: 0,
            discard_to_distance: Some(vec![("5z", tenpai("7z", 4)), ("6z", tenpai("7z", 4))]),
            ..Spec::default()
        },
        "19m19p19s12345566z",
    );

    check(
        &analyze_kokushi("19m19p19s12345667z", true),
        &Spec {
            distance: -1,
            discard_to_distance: Some(Vec::new()),
            ..Spec::default()
        },
        "19m19p19s12345667z",
    );
}

// ---------------------------------------------------------------------------
// 分项入口与并集一致性
// ---------------------------------------------------------------------------

#[test]
fn entry_points_agree_with_union() {
    let variant = Variant::riichi();
    for text in [
        "34568m235p68s",
        "3344z6699p11345s",
        "112233p44556s12z",
        "22s23455666p345m",
        "1112345678999p",
        "119m19p19s123456z",
        "114514p1919810s8p",
        "35m11223399p7799s",
    ] {
        let hand = Hand::parse(text, &variant.catalog).expect("可解析手牌");
        let ctx = HandContext::default();
        let union = hand_efficiency(&hand, &variant, &ctx).expect("可分析手牌");
        let regular = regular_distance(&hand, &variant, &ctx).expect("可分析标准形");
        let chitoi = seven_pairs_distance(&hand, &variant, &ctx).expect("可分析七对");
        let kokushi = thirteen_orphans_distance(&hand, &variant, &ctx).expect("可分析国士");
        assert_eq!(
            union.distance,
            regular.distance.min(chitoi.distance).min(kokushi.distance),
            "{text} 的并集向听应取三种和牌形的最小值"
        );
        assert_eq!(
            union.structural_distance,
            regular
                .structural_distance
                .min(chitoi.structural_distance)
                .min(kokushi.structural_distance),
            "{text} 的并集结构向听应取三种和牌形的最小值"
        );
    }
}

/// 相同输入必须产生完全相同的输出（含进张、改良与弃牌映射的稳定顺序）。
#[test]
fn results_are_deterministic() {
    let variant = Variant::riichi();
    for text in [
        "34568m235p68s",
        "22s23455666p345m",
        "12233344445556s",
        "19m19p19266s135z3s",
    ] {
        let hand = Hand::parse(text, &variant.catalog).expect("可解析手牌");
        let ctx = HandContext::default();
        let first = hand_efficiency(&hand, &variant, &ctx).expect("可分析手牌");
        let second = hand_efficiency(&hand, &variant, &ctx).expect("可分析手牌");
        assert_eq!(first, second, "{text} 两次分析的结果必须完全相同");
    }
}

/// 手牌不足以构成 4 组面子时只返回标准形结果。
#[test]
fn few_groups_only_returns_regular() {
    let variant = Variant::riichi();
    let hand = Hand::parse("1123456789m", &variant.catalog)
        .expect("可解析手牌")
        .with_melds(vec![Meld::chow(tile("1m"))]);
    let ctx = HandContext::default();
    let union = hand_efficiency(&hand, &variant, &ctx).expect("可分析手牌");
    let regular = regular_distance(&hand, &variant, &ctx).expect("可分析标准形");
    assert_eq!(union.distance, regular.distance);
    assert_eq!(union.structural_distance, regular.structural_distance);
    assert_eq!(advance_text(&union), advance_text(&regular));
}

/// 进张的排序牌张文本，便于与 Kotlin 的 `Set<Tile>` 逐项比较。
fn advance_text(info: &EfficiencyInfo) -> Vec<String> {
    sorted_text(&info.advance)
}
