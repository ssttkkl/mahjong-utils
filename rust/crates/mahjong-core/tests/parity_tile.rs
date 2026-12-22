//! 迁移自 Kotlin `mahjong-utils/src/commonTest/kotlin/mahjongutils/models/TestTile.kt`。
//!
//! 期望值全部来自 Kotlin 原测试；Rust 侧的编码映射：
//!
//! - `Tile.get(TileType.M, num)`：`num == 0` 在 Kotlin 表示赤五（书写为 `0m`），对应
//!   `Tile::red(TileKind::from_parts(Suit::Characters, 5))`；`num` 为 1..=9 时对应
//!   `Tile::new(TileKind::from_parts(suit, num))`。见 [`tile_of`]。
//! - Kotlin 的 `num` 取值 0..=9，Rust 的 `TileKind::rank` 取值 1..=9，赤宝标记独立为
//!   `Tile::is_red`，"真正数字" 由 `Tile::real_rank` 给出，书写数字由 `Tile::num` 给出。
//! - `testGetByCode` 的 `Tile[code]` 对应 `Tile::from_code`，编号口径与 Kotlin `Tile.code` 相同
//!   （花色序号乘 10 加数字，万 0..=9、筒 10..=19、索 20..=29、字 31..=37，`30` 为空档）；
//!   该编号与 Rust 既有的稠密索引 `TileKind::index()` 是两套互不影响的编码。

use mahjong_core::{parse_tiles, Suit, Tile, TileKind};

/// Kotlin `Tile.get(type, num)` 的对应：`num == 0` 为赤五。
fn tile_of(suit: Suit, num: u8) -> Tile {
    if num == 0 {
        Tile::red(TileKind::from_parts(suit, 5).expect("赤五")).expect("赤五")
    } else {
        Tile::new(TileKind::from_parts(suit, num).expect("合法数字"))
    }
}

/// Kotlin `Tile.allExcludeAkaDora` 的对应：34 个牌种。
fn all_kinds() -> Vec<TileKind> {
    let mut kinds = Vec::new();
    for suit in Suit::SUITED {
        for rank in 1..=9 {
            kinds.push(TileKind::from_parts(suit, rank).expect("数牌"));
        }
    }
    for rank in 1..=7 {
        kinds.push(TileKind::from_parts(Suit::Honor, rank).expect("字牌"));
    }
    kinds
}

/// Kotlin `testParseTiles`。
#[test]
fn test_parse_tiles() {
    let tiles = parse_tiles("0123456789m0123456789p0123456789s1234567z").expect("可解析");

    let mut expected = Vec::new();
    for suit in Suit::SUITED {
        for num in 0..=9 {
            expected.push(tile_of(suit, num));
        }
    }
    for num in 1..=7 {
        expected.push(tile_of(Suit::Honor, num));
    }
    assert_eq!(expected, tiles);

    assert!(
        parse_tiles("1234mpsinvalid1234").is_err(),
        "花色前无数字应失败"
    );
    assert!(parse_tiles("1234m1234").is_err(), "结尾缺花色应失败");
    assert!(parse_tiles("1234m1234n").is_err(), "非法花色字母应失败");
}

/// Kotlin `testGetByStr`。
#[test]
fn test_get_by_str() {
    for num in 0..=9 {
        for suit in Suit::SUITED {
            let text = format!("{num}{}", suit.to_char());
            assert_eq!(
                tile_of(suit, num),
                Tile::parse(&text).expect("可解析"),
                "{text}"
            );
        }
    }
    for num in 1..=7 {
        let text = format!("{num}z");
        assert_eq!(
            tile_of(Suit::Honor, num),
            Tile::parse(&text).expect("可解析"),
            "{text}"
        );
    }

    assert!(Tile::parse("1n").is_err(), "非法花色字母应失败");
    assert!(Tile::parse("nm").is_err(), "非数字牌号应失败");
    assert!(Tile::parse("invalid").is_err(), "长度不为 2 应失败");
}

/// Kotlin `testGetByCode`。
#[test]
fn test_get_by_code() {
    for num in 0..=9u8 {
        let expected = tile_of(Suit::Characters, num);
        assert_eq!(
            expected,
            Tile::from_code(i32::from(num)).expect("可解析"),
            "{num}m"
        );
        assert_eq!(i32::from(num), expected.code(), "{num}m 的编号");
    }
    for num in 0..=9u8 {
        let expected = tile_of(Suit::Dots, num);
        assert_eq!(
            expected,
            Tile::from_code(i32::from(num) + 10).expect("可解析"),
            "{num}p"
        );
        assert_eq!(i32::from(num) + 10, expected.code(), "{num}p 的编号");
    }
    for num in 0..=9u8 {
        let expected = tile_of(Suit::Bamboo, num);
        assert_eq!(
            expected,
            Tile::from_code(i32::from(num) + 20).expect("可解析"),
            "{num}s"
        );
        assert_eq!(i32::from(num) + 20, expected.code(), "{num}s 的编号");
    }
    for num in 1..=7u8 {
        let expected = tile_of(Suit::Honor, num);
        assert_eq!(
            expected,
            Tile::from_code(i32::from(num) + 30).expect("可解析"),
            "{num}z"
        );
        assert_eq!(i32::from(num) + 30, expected.code(), "{num}z 的编号");
    }

    // Kotlin 断言 `Tile[-1]`、`Tile[30]`（`0z`）、`Tile[50]` 抛异常；
    // Rust 侧用 `None` 表达同一语义，并补上 Kotlin 空档与越界编号。
    assert!(Tile::from_code(-1).is_none(), "负编号应非法");
    assert!(Tile::from_code(30).is_none(), "0z 应非法");
    assert!(Tile::from_code(50).is_none(), "超出字牌区间应非法");
    assert!(Tile::from_code(38).is_none(), "8z 应非法");
    assert!(Tile::from_code(39).is_none(), "9z 应非法");

    // 编号与 `from_code` 在 Kotlin 合法编号区间上互逆。
    for code in (0..=29).chain(31..=37) {
        let tile = Tile::from_code(code).expect("可解析");
        assert_eq!(code, tile.code(), "编号 {code} 往返");
    }

    // 编号与稠密索引是两套编码：`TileKind::index()` 语义不变，赤五不单独占位。
    let plain_five = Tile::new(TileKind::from_parts(Suit::Characters, 5).expect("数牌"));
    let red_five = tile_of(Suit::Characters, 0);
    assert_eq!(4, plain_five.kind().index());
    assert_eq!(4, red_five.kind().index());
    assert_eq!(5, plain_five.code());
    assert_eq!(0, red_five.code());
}

/// Kotlin `testCompareTo`。
#[test]
fn test_compare_to() {
    let m4 = Tile::parse("4m").expect("可解析");
    let m5 = Tile::parse("5m").expect("可解析");
    let m7 = Tile::parse("7m").expect("可解析");
    let p5 = Tile::parse("5p").expect("可解析");
    let m0 = Tile::parse("0m").expect("可解析");

    assert!(m4 < p5);
    assert!(p5 > m4);
    assert!(m4 < m5);
    assert!(m5 > m4);
    assert!(m5 < m0);
    assert!(m0 > m5);
    assert!(m0 < m7);
    assert!(m7 > m0);
    assert_eq!(Tile::parse("5m").expect("可解析"), m5);

    // Kotlin 断言「打乱后排序回到原顺序」；Rust 侧用固定种子置换代替 `shuffled()`。
    let tiles = parse_tiles("1234506789m1234506789p1234506789s1234567z").expect("可解析");
    assert_eq!(37, tiles.len());
    let mut shuffled = tiles.clone();
    shuffle(&mut shuffled);
    shuffled.sort();
    assert_eq!(tiles, shuffled);
}

/// 固定种子的 Fisher–Yates 置换，替代 Kotlin 的 `shuffled()`（不引入随机数依赖）。
fn shuffle(tiles: &mut [Tile]) {
    let mut state: u64 = 0x2545_f491_4f6c_dd1d;
    for i in (1..tiles.len()).rev() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let j = (state % (i as u64 + 1)) as usize;
        tiles.swap(i, j);
    }
}

/// Kotlin `testRealNum`。
#[test]
fn test_real_num() {
    assert_eq!(4, tile_of(Suit::Characters, 4).real_rank());
    assert_eq!(5, tile_of(Suit::Characters, 5).real_rank());
    assert_eq!(1, tile_of(Suit::Honor, 1).real_rank());
    assert_eq!(5, tile_of(Suit::Characters, 0).real_rank());

    // Kotlin：`Tile.all` 中 `num == 0` 的牌 `num != realNum`，其余 `num == realNum`。
    // Rust 侧对应「普通牌 rank == real_rank」与「赤五书写为 0 但 real_rank 为 5」。
    for kind in all_kinds() {
        let plain = Tile::new(kind);
        assert_eq!(
            kind.rank(),
            plain.real_rank(),
            "{plain} 的 real_rank 应等于 rank"
        );
        assert!(!plain.is_red());
        assert_eq!(
            format!("{}{}", kind.rank(), kind.suit().to_char()),
            plain.to_string()
        );
    }

    for suit in Suit::SUITED {
        let red = tile_of(suit, 0);
        assert!(red.is_red(), "{red} 应为赤宝牌");
        assert_eq!(5, red.real_rank(), "赤五 real_rank 为 5");
        // 书写数字为 0，与 real_rank 5 不同，对应 Kotlin 的 `num != realNum`。
        assert_eq!(format!("0{}", suit.to_char()), red.to_string());
    }
}
