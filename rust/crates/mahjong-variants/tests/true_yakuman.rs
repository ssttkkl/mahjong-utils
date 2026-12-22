//! 真实役满点数查询：`points_by_fan_minipoints_with_limit`。
//!
//! `has_limit = true` 时按真实役满计值（忽略 `counted_limit`，不被降档为三倍满），
//! 且 `fan < 13` 必须返回 `InvalidHan`；旧入口等价于 `has_limit = false`。

use mahjong_core::Error;
use mahjong_variants::{
    points_by_fan_minipoints, points_by_fan_minipoints_with, points_by_fan_minipoints_with_limit,
    PointOptions,
};

#[test]
fn true_yakuman_is_not_downgraded_by_counted_limit() {
    let options = PointOptions {
        counted_limit: false,
        ..PointOptions::default()
    };
    // 旧入口：13 番 + counted_limit=false 仍按三倍满 36000（庄家荣和）。
    let counted = points_by_fan_minipoints_with(13, 30, options).unwrap();
    assert_eq!(counted.dealer_discard_win, 36_000);
    // 真实役满声明：同一查询按真实役满 48000，不受累计役满开关降档。
    let true_yakuman = points_by_fan_minipoints_with_limit(13, 30, options, true).unwrap();
    assert_eq!(true_yakuman.dealer_discard_win, 48_000);
    assert_eq!(true_yakuman.child_discard_win, 32_000);
    assert_eq!(true_yakuman.dealer_self_draw_each, 16_000);
}

#[test]
fn true_yakuman_rejects_fan_below_13() {
    let error =
        points_by_fan_minipoints_with_limit(8, 30, PointOptions::default(), true).unwrap_err();
    assert_eq!(error, Error::InvalidHan(8));
    // 旧入口不受影响：8 番 30 符合法。
    assert!(points_by_fan_minipoints(8, 30).is_ok());
    assert!(points_by_fan_minipoints_with(8, 30, PointOptions::default()).is_ok());
}

#[test]
fn has_limit_false_matches_old_entry() {
    let options = PointOptions {
        round_up_mangan: true,
        ..PointOptions::default()
    };
    for fan in [1u16, 2, 3, 4, 5, 8, 13, 26] {
        for fu in [20u8, 25, 30, 40, 50, 60, 70, 110] {
            let old = points_by_fan_minipoints_with(fan, fu, options).unwrap();
            let delegated = points_by_fan_minipoints_with_limit(fan, fu, options, false).unwrap();
            assert_eq!(old, delegated, "fan={fan} fu={fu}");
        }
    }
}

#[test]
fn multiple_true_yakuman_scales_by_fan_over_13() {
    let double =
        points_by_fan_minipoints_with_limit(26, 30, PointOptions::default(), true).unwrap();
    assert_eq!(double.dealer_discard_win, 96_000);
    // 青天井仍走连续公式：26 番不封顶。
    let unlimited = PointOptions {
        unlimited_points: true,
        ..PointOptions::default()
    };
    let sky = points_by_fan_minipoints_with_limit(26, 30, unlimited, true).unwrap();
    // 30 << 28 的 6 倍向上取整到 100。
    assert_eq!(sky.dealer_discard_win, 48_318_382_100);
}

#[test]
fn invalid_fu_is_reported_before_fan_in_true_yakuman_query() {
    // 与旧入口一致：任意番数配 34 符都返回符数非法错误。
    let error =
        points_by_fan_minipoints_with_limit(8, 34, PointOptions::default(), true).unwrap_err();
    assert_eq!(error, Error::InvalidFu(34));
    let error =
        points_by_fan_minipoints_with_limit(13, 34, PointOptions::default(), true).unwrap_err();
    assert_eq!(error, Error::InvalidFu(34));
}
