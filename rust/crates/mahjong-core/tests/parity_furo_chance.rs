//! 副露机会向听对拍测试：期望值全部取自 Kotlin `TestFuroChanceShanten.kt`（冻结实现）。
//!
//! 迁移口径：
//! - `ShantenWithFuroChance.shantenNum` / `structuralShantenNum` → `distance` / `structural_distance`
//! - `canRon` → `can_discard_win`
//! - `pass` / `pungs` / `open_kongs` / `chows` → 同名字段
//! - `ShantenWithoutGot.advance` / `advanceNum` → `advance` / `advance_count`
//! - `discardToAdvance` → `discard_to_distance`，按牌张文本匹配键

use mahjong_core::{
    meld_efficiency, parse_tiles, EfficiencyInfo, Hand, HandContext, MeldEfficiency,
    MeldEfficiencyOptions, PartialSet, Tile, Variant,
};

fn tile(text: &str) -> Tile {
    Tile::parse(text).unwrap_or_else(|error| panic!("牌张 {text} 应可解析：{error}"))
}

fn analyze(text: &str, chance: &str) -> MeldEfficiency {
    let variant = Variant::riichi();
    let hand = Hand::parse(text, &variant.catalog)
        .unwrap_or_else(|error| panic!("手牌 {text} 应可解析：{error}"));
    meld_efficiency(
        &hand,
        tile(chance),
        &variant,
        &HandContext::default(),
        &MeldEfficiencyOptions::default(),
    )
    .unwrap_or_else(|error| panic!("手牌 {text} 应可分析：{error}"))
}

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

/// 未摸牌结果的期望。
#[derive(Clone, Default)]
struct Spec {
    distance: i8,
    /// `None` 表示沿用 `distance`（Kotlin `structuralShantenNum` 的默认值）。
    structural_distance: Option<i8>,
    advance: &'static str,
    advance_count: u32,
    good_shape_advance: Option<&'static str>,
    good_shape_advance_count: Option<u32>,
    discard_to_distance: Option<Vec<(&'static str, Spec)>>,
    concealed_quad_to_advance: Option<Vec<(&'static str, Spec)>>,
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
        .map(|(text, _)| tile(text).to_string())
        .collect();
    expected_keys.sort();
    assert_eq!(actual_keys, expected_keys, "{label} 的键集合");

    for (text, spec) in expected {
        let key = tile(text).to_string();
        let (_, info) = actual
            .iter()
            .find(|(tile, _)| tile.to_string() == key)
            .unwrap_or_else(|| panic!("{label} 缺少弃牌 {key}"));
        check(info, spec, &format!("{label}[{key}]"));
    }
}

fn check(actual: &EfficiencyInfo, expected: &Spec, label: &str) {
    assert_eq!(actual.distance, expected.distance, "{label} 的 shantenNum");
    assert_eq!(
        actual.structural_distance,
        expected.structural_distance.unwrap_or(expected.distance),
        "{label} 的 structuralShantenNum"
    );
    assert_eq!(
        sorted_text(&actual.advance),
        expected_text(expected.advance),
        "{label} 的 advance"
    );
    assert_eq!(
        actual.advance_count, expected.advance_count,
        "{label} 的 advanceNum"
    );

    // Kotlin 数据类的默认值：一向听默认空的好型进张，其余为 null。
    let default_good_shape = if expected.distance == 1 {
        Some("")
    } else {
        None
    };
    let default_good_shape_num = if expected.distance == 1 {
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

    // 改良张只在门清 3n+1 的听牌结果上计算；已摸牌（3n+2）的顶层结果恒为 null。
    let expect_improvement = expected.distance == 0 && expected.discard_to_distance.is_none();
    assert_eq!(
        actual.improvement.is_some(),
        expect_improvement,
        "{label} 的 improvement 是否为 null"
    );
    assert_eq!(
        actual.improvement_count.is_some(),
        expect_improvement,
        "{label} 的 improvementNum 是否为 null"
    );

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

// ---------------------------------------------------------------------------
// Kotlin `TestFuroChanceShanten.test1`
// ---------------------------------------------------------------------------

#[test]
fn test_furo_chance_8999m() {
    let result = analyze("8999m", "9m");
    assert_eq!(result.distance, 0, "shantenNum");
    assert!(!result.can_discard_win, "进张里没有 9m，不能荣和");

    let pass = result.pass.as_ref().expect("pass 不应为 null");
    check(
        pass,
        &Spec {
            distance: 0,
            advance: "78m",
            advance_count: 7,
            ..Spec::default()
        },
        "pass",
    );

    // 碰 9m 后：打 8m 变成结构听牌但 9m 已用满 4 张，向听数上抬到 1。
    let pungs = result.pungs.as_ref().expect("可以碰 9m");
    check(
        pungs,
        &Spec {
            distance: 0,
            discard_to_distance: Some(vec![
                (
                    "8m",
                    Spec {
                        distance: 1,
                        structural_distance: Some(0),
                        ..Spec::default()
                    },
                ),
                (
                    "9m",
                    Spec {
                        distance: 0,
                        advance: "8m",
                        advance_count: 3,
                        ..Spec::default()
                    },
                ),
            ]),
            ..Spec::default()
        },
        "pungs",
    );

    let open_kongs = result.open_kongs.as_ref().expect("可以明杠 9m");
    check(
        open_kongs,
        &Spec {
            distance: 0,
            advance: "8m",
            advance_count: 3,
            ..Spec::default()
        },
        "open_kongs",
    );

    assert!(result.chows.is_empty(), "9m 没有可行的吃法");
}

// ---------------------------------------------------------------------------
// Kotlin `TestFuroChanceShanten.test2`
// ---------------------------------------------------------------------------

#[test]
fn test_furo_chance_rejects_fifth_copy() {
    let variant = Variant::riichi();
    let hand = Hand::parse("9999m", &variant.catalog).expect("可解析手牌");
    let error = meld_efficiency(
        &hand,
        tile("9m"),
        &variant,
        &HandContext::default(),
        &MeldEfficiencyOptions::default(),
    )
    .expect_err("四张 9m 再加机会牌 9m 应被拒绝");
    assert_eq!(
        error,
        mahjong_core::Error::TooManyCopies {
            tile: tile("9m"),
            copies: 4,
        },
        "应与 Kotlin MeldEfficiencyArgsErrorInfo.anyTileMoreThan4 对应"
    );
}

// ---------------------------------------------------------------------------
// Kotlin `TestFuroChanceShanten.test3`
// ---------------------------------------------------------------------------

#[test]
fn test_furo_chance_3456778m123457p() {
    let result = analyze("3456778m123457p", "7m");
    assert_eq!(result.distance, 0);
}

// ---------------------------------------------------------------------------
// Kotlin `TestFuroChanceShanten.test4`
// ---------------------------------------------------------------------------

#[test]
fn test_furo_chance_3467m119p() {
    let result = analyze("3467m119p", "5m");
    let chows = result
        .chow_of(PartialSet::parse(tile("6m"), tile("7m")).expect("67m 是两面搭子"))
        .expect("应存在吃 67m 的结果");
    let discard = chows
        .discard_to_distance
        .as_ref()
        .expect("吃后应给出弃牌结果")
        .iter()
        .find(|(discard, _)| *discard == tile("9p"))
        .expect("应存在打 9p 的结果");
    assert_eq!(discard.1.advance_count, 7);
}

// ---------------------------------------------------------------------------
// Kotlin `TestFuroChanceShanten.test5`
// ---------------------------------------------------------------------------

#[test]
fn test_furo_chance_can_ron() {
    let result = analyze("1112345678999m", "9m");
    assert!(result.can_discard_win, "机会牌 9m 在进张里，可以荣和");
    assert_eq!(result.distance, -1);
}

// ---------------------------------------------------------------------------
// 定缺约束继续生效
// ---------------------------------------------------------------------------

#[test]
fn test_furo_chance_respects_lack_suit() {
    let variant = Variant::sichuan();
    let hand = Hand::parse("123m456m789m1p", &variant.catalog).expect("可解析手牌");
    let ctx = HandContext {
        lack_suit: Some(mahjong_core::Suit::Bamboo),
    };
    let result = meld_efficiency(
        &hand,
        tile("1p"),
        &variant,
        &ctx,
        &MeldEfficiencyOptions::default(),
    )
    .expect("可分析手牌");

    // 108 张牌集不可吃；手里只有一张 1p，碰与明杠都不成立，但可以荣和。
    assert!(result.chows.is_empty(), "川麻不允许吃");
    assert!(result.pungs.is_none(), "只有一张 1p，不能碰");
    assert!(result.open_kongs.is_none(), "只有一张 1p，不能明杠");
    assert!(result.can_discard_win, "1p 是进张，可以荣和");
    // 顶层把机会牌算进手牌：和牌张到手，向听为 -1；不副露的 10 张仍是听牌。
    assert_eq!(result.distance, -1);

    let pass = result.pass.as_ref().expect("pass 不应为 null");
    assert_eq!(pass.distance, 0);
    assert!(
        pass.advance
            .iter()
            .all(|tile| tile.kind().suit() != mahjong_core::Suit::Bamboo),
        "缺门不应出现在进张中"
    );
    assert!(
        pass.advance.contains(&tile("1p")),
        "荣和的前提是 1p 在进张里"
    );
}
