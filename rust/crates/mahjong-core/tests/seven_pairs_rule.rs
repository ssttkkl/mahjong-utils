use mahjong_core::{
    seven_pairs_distance, winning_shapes, Decomposition, Hand, HandContext, Tile, Variant,
};

fn tile(text: &str) -> Tile {
    Tile::parse(text).unwrap()
}

fn hand(text: &str, variant: &Variant) -> Hand {
    Hand::parse(text, &variant.catalog).unwrap()
}

/// 13 张 `1111m22334455p6m`：日麻严格七对是二向听；川麻/国标允许四张同牌两对，已经听牌。
#[test]
fn four_of_a_kind_seven_pairs_distance_depends_on_variant() {
    let text = "1111m22334455p6m";

    let riichi = Variant::riichi();
    let riichi_info =
        seven_pairs_distance(&hand(text, &riichi), &riichi, &HandContext::default()).unwrap();
    assert_eq!(
        riichi_info.distance, 2,
        "日麻四张同牌只能算一个对子，仍差两张"
    );
    assert!(riichi_info.advance.contains(&tile("6m")));
    assert!(
        !riichi_info.advance.contains(&tile("1m")),
        "日麻已用满四张的 1m 不得作为七对进张：{:?}",
        riichi_info.advance
    );

    for variant in [Variant::sichuan(), Variant::mcr()] {
        let info =
            seven_pairs_distance(&hand(text, &variant), &variant, &HandContext::default()).unwrap();
        assert_eq!(info.distance, 0, "{} 四张同牌应算两个对子", variant.name);
        assert!(
            info.advance.contains(&tile("6m")),
            "{} 应听 6m，实际 {:?}",
            variant.name,
            info.advance
        );
        assert!(
            !info.advance.contains(&tile("1m")),
            "{} 已用满四张的 1m 不得作为进张，实际 {:?}",
            variant.name,
            info.advance
        );
    }
}

/// 14 张 `1111m22334455p66m`：日麻不能和七对；川麻/国标可以。
#[test]
fn four_of_a_kind_seven_pairs_shape_depends_on_variant() {
    let text = "1111m22334455p66m";

    let riichi = Variant::riichi();
    let shapes = winning_shapes(
        &hand(text, &riichi),
        tile("6m"),
        false,
        &riichi,
        &HandContext::default(),
    )
    .unwrap();
    assert!(
        shapes.iter().all(|shape| !shape.is_seven_pairs()),
        "日麻四张同牌不得判为七对"
    );

    for variant in [Variant::sichuan(), Variant::mcr()] {
        let shapes = winning_shapes(
            &hand(text, &variant),
            tile("6m"),
            false,
            &variant,
            &HandContext::default(),
        )
        .unwrap();
        let seven = shapes
            .iter()
            .find(|shape| shape.is_seven_pairs())
            .unwrap_or_else(|| panic!("{} 应产出七对", variant.name));
        let Decomposition::SevenPairs { pairs } = &seven.decomposition else {
            unreachable!("is_seven_pairs 与分解类型必须一致");
        };
        assert_eq!(
            pairs.iter().filter(|pair| **pair == tile("1m")).count(),
            2,
            "{} 四张 1m 必须计为两个对子",
            variant.name
        );
    }
}

/// 三张同种牌是奇数张，仍会贡献一个对子，因此可以进张成两个对子；四张用满时不再进张。
#[test]
fn quad_shanten_advance_excludes_used_kinds() {
    let variant = Variant::sichuan();
    let info = seven_pairs_distance(
        &hand("111m22334455p67m", &variant),
        &variant,
        &HandContext::default(),
    )
    .unwrap();
    assert_eq!(info.distance, 1);
    assert!(info.advance.contains(&tile("1m")), "{:?}", info.advance);
    assert!(info.advance.contains(&tile("6m")), "{:?}", info.advance);
    assert!(info.advance.contains(&tile("7m")), "{:?}", info.advance);

    let info = seven_pairs_distance(
        &hand("1111m22334455p66m", &variant),
        &variant,
        &HandContext::default(),
    )
    .unwrap();
    assert_eq!(info.distance, -1);
}
