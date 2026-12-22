//! 迁移自 `mahjong-utils/src/commonTest/kotlin/mahjongutils/hanhu/TestPointByHanHu.kt`。
//!
//! 期望值全部来自 Kotlin 冻结实现：
//! `hanhu/Models.kt` 的 `ParentPoint` / `ChildPoint` 常量与 `TestPointByHanHu.kt` 的断言；
//! 实现口径见 `hanhu/PointByHanHu.kt`。
//!
//! `Points` 一次给出五个支付档位，比较时只取 Kotlin 侧实际填写的字段：
//! `ParentPoint(ron, self_draw)` → `dealer_discard_win` / `dealer_self_draw_each`；
//! `ChildPoint(ron, tsumoParent, tsumoChild)` → `child_discard_win` /
//! `child_self_draw_from_dealer` / `child_self_draw_from_child`。
//!
//! 两处 Kotlin 断言在 Rust 类型上无法逐字表达，用同分支等价输入覆盖，并在
//! `tests` 的注释里写明映射：
//!
//! - `getParentPointByHanHu(-1, 30)`：番数为 `u16`，负数在类型层面不可表达。
//! - `getParentPointByHanHu(114, 514)`：符数为 `u8`，`514` 越界；改用同样落在
//!   “既不是 20、25，也不是 10 的倍数”分支的 `254`。
//!
//! 文件中的 `PARENT_*` / `CHILD_*` 常量只是 Kotlin `hanhu/Models.kt` 里
//! `ParentPoint.Mangan` 一类期望值的搬运（Kotlin 原测试同样引用这些常量），
//! 不构成独立于实现的点数表。

use mahjong_core::Error;
use mahjong_variants::{points_by_fan_minipoints, points_by_fan_minipoints_with, PointOptions};

/// Kotlin `ParentPoint.Mangan`：`ParentPoint(12000uL, 4000uL)`。
const PARENT_MANGAN: (u64, u64) = (12_000, 4_000);
/// Kotlin `ParentPoint.Haneman`：`ParentPoint(18000uL, 6000uL)`。
const PARENT_HANEMAN: (u64, u64) = (18_000, 6_000);
/// Kotlin `ParentPoint.Baiman`：`ParentPoint(24000uL, 8000uL)`。
const PARENT_BAIMAN: (u64, u64) = (24_000, 8_000);
/// Kotlin `ParentPoint.Sanbaiman`：`ParentPoint(36000uL, 12000uL)`。
const PARENT_SANBAIMAN: (u64, u64) = (36_000, 12_000);
/// Kotlin `ParentPoint.Yakuman`：`ParentPoint(48000uL, 16000uL)`。
const PARENT_YAKUMAN: (u64, u64) = (48_000, 16_000);

/// Kotlin `ChildPoint.Mangan`：`ChildPoint(8000uL, 4000uL, 2000uL)`。
const CHILD_MANGAN: (u64, u64, u64) = (8_000, 4_000, 2_000);
/// Kotlin `ChildPoint.Haneman`：`ChildPoint(12000uL, 6000uL, 3000uL)`。
const CHILD_HANEMAN: (u64, u64, u64) = (12_000, 6_000, 3_000);
/// Kotlin `ChildPoint.Baiman`：`ChildPoint(16000uL, 8000uL, 4000uL)`。
const CHILD_BAIMAN: (u64, u64, u64) = (16_000, 8_000, 4_000);
/// Kotlin `ChildPoint.Sanbaiman`：`ChildPoint(24000uL, 12000uL, 6000uL)`。
const CHILD_SANBAIMAN: (u64, u64, u64) = (24_000, 12_000, 6_000);
/// Kotlin `ChildPoint.Yakuman`：`ChildPoint(32000uL, 16000uL, 8000uL)`。
const CHILD_YAKUMAN: (u64, u64, u64) = (32_000, 16_000, 8_000);

/// 青天井选项，对应 `PointOptions.Default.copy(unlimited_points = true)`。
fn unlimited_points() -> PointOptions {
    PointOptions {
        unlimited_points: true,
        ..PointOptions::default()
    }
}

/// 关闭累计役满，对应 `PointOptions.Default.copy(hasKazoeYakuman = false)`。
fn without_counted_limit() -> PointOptions {
    PointOptions {
        counted_limit: false,
        ..PointOptions::default()
    }
}

/// 启用切上满贯，对应 `PointOptions.Default.copy(hasKiriageMangan = true)`。
fn with_round_up_mangan() -> PointOptions {
    PointOptions {
        round_up_mangan: true,
        ..PointOptions::default()
    }
}

fn assert_parent(han: u16, fu: u8, expected: (u64, u64), options: PointOptions) {
    let points = points_by_fan_minipoints_with(han, fu, options)
        .unwrap_or_else(|error| panic!("{han} 番 {fu} 符应可计值：{error}"));
    assert_eq!(
        (points.dealer_discard_win, points.dealer_self_draw_each),
        expected,
        "{han} 番 {fu} 符庄家点数不符"
    );
}

fn assert_child(han: u16, fu: u8, expected: (u64, u64, u64), options: PointOptions) {
    let points = points_by_fan_minipoints_with(han, fu, options)
        .unwrap_or_else(|error| panic!("{han} 番 {fu} 符应可计值：{error}"));
    assert_eq!(
        (
            points.child_discard_win,
            points.child_self_draw_from_dealer,
            points.child_self_draw_from_child
        ),
        expected,
        "{han} 番 {fu} 符闲家点数不符"
    );
}

/// Kotlin `TestPointByHanHu.testGetParentPointByHanHu`。
#[test]
fn parent_point_by_han_hu() {
    let default = PointOptions::default();

    assert_parent(2, 30, (2_900, 1_000), default);
    assert_parent(3, 70, PARENT_MANGAN, default);
    assert_parent(4, 25, (9_600, 3_200), default);
    assert_parent(4, 40, PARENT_MANGAN, default);
    assert_parent(5, 60, PARENT_MANGAN, default);
    assert_parent(6, 30, PARENT_HANEMAN, default);
    assert_parent(7, 30, PARENT_HANEMAN, default);
    assert_parent(8, 30, PARENT_BAIMAN, default);
    assert_parent(9, 30, PARENT_BAIMAN, default);
    assert_parent(10, 30, PARENT_BAIMAN, default);
    assert_parent(11, 30, PARENT_SANBAIMAN, default);
    assert_parent(12, 30, PARENT_SANBAIMAN, default);
    assert_parent(13, 30, PARENT_YAKUMAN, default);
    assert_parent(16, 25, PARENT_YAKUMAN, default);
    assert_parent(16, 30, PARENT_YAKUMAN, default);
}

/// Kotlin `TestPointByHanHu.testGetChildPointByHanHu`。
#[test]
fn child_point_by_han_hu() {
    let default = PointOptions::default();

    assert_child(2, 30, (2_000, 1_000, 500), default);
    assert_child(3, 70, CHILD_MANGAN, default);
    assert_child(4, 25, (6_400, 3_200, 1_600), default);
    assert_child(4, 40, CHILD_MANGAN, default);
    assert_child(5, 60, CHILD_MANGAN, default);
    assert_child(6, 30, CHILD_HANEMAN, default);
    assert_child(7, 30, CHILD_HANEMAN, default);
    assert_child(8, 30, CHILD_BAIMAN, default);
    assert_child(9, 30, CHILD_BAIMAN, default);
    assert_child(10, 30, CHILD_BAIMAN, default);
    assert_child(11, 30, CHILD_SANBAIMAN, default);
    assert_child(12, 30, CHILD_SANBAIMAN, default);
    assert_child(13, 30, CHILD_YAKUMAN, default);
    assert_child(16, 25, CHILD_YAKUMAN, default);
    assert_child(16, 30, CHILD_YAKUMAN, default);
}

/// Kotlin `TestPointByHanHu.testNotHaveKazoeYakuman`。
#[test]
fn without_counted_limit_caps_at_sanbaiman() {
    assert_child(18, 30, CHILD_SANBAIMAN, without_counted_limit());
    assert_parent(18, 30, PARENT_SANBAIMAN, without_counted_limit());
}

/// Kotlin `TestPointByHanHu.testHasKiriageMangan`。
#[test]
fn round_up_mangan_rounds_up_four_han_thirty_fu() {
    assert_child(4, 30, CHILD_MANGAN, with_round_up_mangan());
    assert_parent(4, 30, PARENT_MANGAN, with_round_up_mangan());
}

/// Kotlin `TestPointByHanHu.testAotenjou`：不封顶，按 `符 × 2^(番 + 2)` 计值。
#[test]
fn unlimited_points_does_not_cap_points() {
    assert_child(5, 30, (15_400, 7_700, 3_900), unlimited_points());
    assert_parent(5, 30, (23_100, 7_700), unlimited_points());
}

/// Kotlin 在 `getParentPointByHanHu(3, 34)` / `getChildPointByHanHu(3, 34)` /
/// `getParentPointByHanHu(6, 34)` / `getChildPointByHanHu(6, 34)` 处期望
/// `IllegalArgumentException`，Rust 对应 [`Error::InvalidFu`]。
#[test]
fn illegal_fu_is_rejected() {
    for (han, fu) in [(3u16, 34u8), (6, 34)] {
        assert_eq!(points_by_fan_minipoints(han, fu), Err(Error::InvalidFu(fu)));
    }
}

/// Kotlin `getParentPointByHanHu(114, 514)` 与 `getChildPointByHanHu(114, 514)`：
/// `514` 超出 `u8` 能表达的范围，改用同分支的 `254`（既不是 20、25，也不是 10 的倍数）。
#[test]
fn illegal_fu_above_byte_range_is_rejected() {
    assert_eq!(
        points_by_fan_minipoints(114, 254),
        Err(Error::InvalidFu(254))
    );
}

/// Kotlin `getParentPointByHanHu(-1, 30)` 期望 `IllegalArgumentException`；
/// 番数为 `u16`，负数不可表达，等价语义是“番数下界由类型保证”。
/// Kotlin 允许 `han = 0`，此时直接按 `符 × 2^2` 计值，不做满贯档位替换。
#[test]
fn zero_han_is_legal_and_uses_raw_base_point() {
    // PointByHanHu.kt：a = 30 × 2^(0 + 2) = 120，庄家荣和 ceil100(6a) = 800、自摸 300。
    assert_parent(0, 30, (800, 300), PointOptions::default());
    // 闲家荣和 ceil100(4a) = 500、自摸庄家 300、自摸闲家 ceil100(a) = 200。
    assert_child(0, 30, (500, 300, 200), PointOptions::default());
}

/// Kotlin `validateHanHu` 的符数下界：`hu < 20` 非法。
#[test]
fn fu_below_twenty_is_rejected() {
    for fu in [0u8, 10, 19] {
        assert_eq!(points_by_fan_minipoints(3, fu), Err(Error::InvalidFu(fu)));
    }
    // 25 是唯一可以不是 10 的倍数的合法档位。
    assert!(points_by_fan_minipoints(3, 25).is_ok());
}

/// Rust 侧边界：青天井按 `符 × 2^(番 + 2)` 计算，番数过大超出 `u64` 时返回
/// [`Error::InvalidHan`]。Kotlin 在同一位置是平台相关的移位回绕，没有可迁移的期望值。
#[test]
fn unlimited_points_han_overflow_is_rejected() {
    assert!(matches!(
        points_by_fan_minipoints_with(62, 30, unlimited_points()),
        Err(Error::InvalidHan(62))
    ));
    // 58 番 30 符是 30 × 2^60 ≈ 3.5e19，已超出 u64 上限。
    assert!(matches!(
        points_by_fan_minipoints_with(58, 30, unlimited_points()),
        Err(Error::InvalidHan(58))
    ));
    // 57 番 30 符是 30 × 2^59 ≈ 1.7e19，仍在 u64 范围内。
    assert!(points_by_fan_minipoints_with(57, 30, unlimited_points()).is_ok());
}

/// 非青天井时高番走固定档位，不受 `u64` 上限影响。
#[test]
fn capped_tiers_accept_extreme_han() {
    assert_parent(u16::MAX, 30, PARENT_YAKUMAN, PointOptions::default());
    assert_child(u16::MAX, 30, CHILD_YAKUMAN, PointOptions::default());
    assert_parent(u16::MAX, 30, PARENT_SANBAIMAN, without_counted_limit());
}
