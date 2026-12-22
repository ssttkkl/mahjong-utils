//! 手牌分析边界：缺参按「忽略」处理，但结果与错误必须说明局限。
//!
//! 口径见 `docs/README.md`「分析边界 / 缺参处理」与
//! `openspec/specs/{hora-scoring,mcr-scoring,sichuan-scoring}`：
//! 缺风仍按「不匹配」计算，`NoYaku` / `BelowMinimumFan` 保留，
//! 同时用 `limitations` 列出缺失项与影响；无风手牌不产生局限项。

use mahjong_core::{parse_tiles, Error, Meld, Suit, Tile, TileKind, Variant};
use mahjong_variants::{
    analyze_winning_hand_with_variant, winning_hand, winning_hand_with_variant, UnresolvedInput,
    WinningHandArgs, WinningHandOptions,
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

/// 分析接口只关掉起和门禁；无役门禁仍需显式允许，才能读到 0 番明细。
fn allow_no_yaku() -> WinningHandOptions {
    WinningHandOptions {
        allow_no_yaku: true,
        ..WinningHandOptions::default()
    }
}

fn inputs(args: &WinningHandArgs) -> Vec<UnresolvedInput> {
    args.limitations()
        .into_iter()
        .map(|limitation| limitation.input)
        .collect()
}

/// 日麻：缺风仍返回 `NoYaku`，但缺失项必须可读。
#[test]
fn riichi_missing_winds_keeps_no_yaku_and_states_limits() {
    let tiles = parse("111z234m567p789s22m");
    let args = WinningHandArgs::new(&tiles, &[], tile("2m"), false);

    assert_eq!(winning_hand(&args).unwrap_err(), Error::NoYaku);
    assert_eq!(
        inputs(&args),
        vec![UnresolvedInput::SeatWind, UnresolvedInput::RoundWind]
    );
    let limitations = args.limitations();
    assert!(limitations[0].effect.contains("自风"));
    assert!(limitations[0].effect.contains("不匹配"));
    assert!(limitations[0].effect.contains("翻转"));
    assert!(limitations[1].effect.contains("场风"));
    assert!(limitations[1].effect.contains("翻转"));
}

/// 日麻：缺风时数值不变——`111z` 刻子在没有风时不计自风/场风。
#[test]
fn riichi_missing_winds_do_not_change_values() {
    let tiles = parse("111z234m567p789s22m");
    let missing =
        WinningHandArgs::new(&tiles, &[], tile("2m"), false).with_options(allow_no_yaku());
    let result = analyze_winning_hand_with_variant(&Variant::riichi(), &missing).unwrap();
    assert_eq!(result.fan, 0);
    assert_eq!(
        result
            .limitations
            .iter()
            .map(|limitation| limitation.input)
            .collect::<Vec<_>>(),
        vec![UnresolvedInput::SeatWind, UnresolvedInput::RoundWind]
    );

    // 风齐全时旧口径：自风 + 场风，局限消失。
    let with_winds = WinningHandArgs::new(&tiles, &[], tile("2m"), false)
        .with_winds(wind("1z"), wind("1z"))
        .with_options(allow_no_yaku());
    let result = analyze_winning_hand_with_variant(&Variant::riichi(), &with_winds).unwrap();
    assert_eq!(result.fan, 2);
    assert!(result.limitations.is_empty());
    assert!(!result.inputs.seat_wind.is_none());
}

/// 日麻：风齐全后同一手牌仍是 0 番，保持旧 `NoYaku`。
#[test]
fn riichi_complete_winds_keep_no_yaku_gate() {
    let tiles = parse("111z234m567p789s22m");
    // 自风/场风都是南，`111z`（东）不属于任何风，仍然无役。
    let args =
        WinningHandArgs::new(&tiles, &[], tile("2m"), false).with_winds(wind("2z"), wind("2z"));

    assert_eq!(winning_hand(&args).unwrap_err(), Error::NoYaku);
    assert!(args.limitations().is_empty());
}

/// 日麻：无风手牌不产生局限项。
#[test]
fn riichi_wind_free_hand_has_no_limitations() {
    let tiles = parse("123m456m789p11s234s");
    let args = WinningHandArgs::new(&tiles, &[], tile("1s"), false).with_options(allow_no_yaku());

    let result = analyze_winning_hand_with_variant(&Variant::riichi(), &args).unwrap();
    assert!(result.limitations.is_empty());
    assert!(args.limitations().is_empty());
}

/// 日麻：输入回显 `bonus_tiles` 与自风/场风。
#[test]
fn riichi_inputs_echo_bonus_and_winds() {
    let tiles = parse("123m456m789p11s234s");
    let args = WinningHandArgs::new(&tiles, &[], tile("1s"), false)
        .with_bonus_tiles(2)
        .with_winds(wind("1z"), wind("2z"))
        .with_options(allow_no_yaku());

    let result = analyze_winning_hand_with_variant(&Variant::riichi(), &args).unwrap();
    assert_eq!(result.inputs.bonus_tiles, 2);
    assert_eq!(result.inputs.seat_wind, wind("1z"));
    assert_eq!(result.inputs.round_wind, wind("2z"));
    assert_eq!(result.inputs.lack_suit, None);
}

/// 国标：缺风保留 7 番与未达起和，便捷入口仍返回 `BelowMinimumFan`。
#[test]
fn mcr_missing_winds_keeps_below_minimum_and_states_limits() {
    let tiles = parse("111z222z345m678p99s");
    let args = WinningHandArgs::new(&tiles, &[], tile("9s"), false);

    assert_eq!(
        winning_hand_with_variant(&Variant::mcr(), &args).unwrap_err(),
        Error::BelowMinimumFan {
            counted_fan: 7,
            minimum: 8,
        }
    );

    let result = analyze_winning_hand_with_variant(&Variant::mcr(), &args).unwrap();
    assert_eq!(result.counted_fan, 7);
    assert!(!result.minimum_fan_met);
    assert_eq!(
        result
            .limitations
            .iter()
            .map(|limitation| limitation.input)
            .collect::<Vec<_>>(),
        vec![UnresolvedInput::SeatWind, UnresolvedInput::RoundWind]
    );
}

/// 国标：风齐全时按 9 番起和，且不产生局限项。
#[test]
fn mcr_complete_winds_reach_minimum() {
    let tiles = parse("111z222z345m678p99s");
    let args =
        WinningHandArgs::new(&tiles, &[], tile("9s"), false).with_winds(wind("1z"), wind("2z"));

    let result = winning_hand_with_variant(&Variant::mcr(), &args).unwrap();
    assert_eq!(result.counted_fan, 9);
    assert!(result.minimum_fan_met);
    assert!(result.limitations.is_empty());
}

/// 国标：无风手牌不产生局限项。
#[test]
fn mcr_wind_free_hand_has_no_limitations() {
    let tiles = parse("123m456m789p11s234s");
    let args = WinningHandArgs::new(&tiles, &[], tile("1s"), false);

    let result = analyze_winning_hand_with_variant(&Variant::mcr(), &args).unwrap();
    assert!(result.limitations.is_empty());
}

/// 川麻：牌集无风牌，缺风不产生局限；缺定缺时枚举三门。
#[test]
fn sichuan_has_no_wind_limitations_and_enumerates_lack_suit() {
    let tiles = parse("123m456m789m11p234p");
    let args =
        WinningHandArgs::new(&tiles, &[], tile("4p"), false).with_lack_suit(Some(Suit::Bamboo));

    let result = winning_hand_with_variant(&Variant::sichuan(), &args).unwrap();
    assert!(result.limitations.is_empty());
    assert_eq!(result.inputs.lack_suit, Some(Suit::Bamboo));

    let missing = WinningHandArgs::new(&tiles, &[], tile("4p"), false);
    let result = winning_hand_with_variant(&Variant::sichuan(), &missing).unwrap();
    assert_eq!(result.inputs.lack_suit, Some(Suit::Bamboo));
}

/// 副露里的风牌同样列入局限。
#[test]
fn melded_wind_is_scanned() {
    let tiles = parse("234m567m22p99s");
    let melds = [Meld::parse("111z").expect("副露文本应可解析")];
    let args =
        WinningHandArgs::new(&tiles, &melds, tile("9s"), false).with_options(allow_no_yaku());

    let result = analyze_winning_hand_with_variant(&Variant::riichi(), &args).unwrap();
    assert_eq!(
        result
            .limitations
            .iter()
            .map(|limitation| limitation.input)
            .collect::<Vec<_>>(),
        vec![UnresolvedInput::SeatWind, UnresolvedInput::RoundWind]
    );
    assert_eq!(result.inputs.seat_wind, None);
}

/// 只缺一侧风时只列该侧。
#[test]
fn only_missing_side_is_listed() {
    let tiles = parse("111z234m567p789s22m");
    let args = WinningHandArgs::new(&tiles, &[], tile("2m"), false)
        .with_winds(wind("1z"), None)
        .with_options(allow_no_yaku());

    let result = analyze_winning_hand_with_variant(&Variant::riichi(), &args).unwrap();
    assert_eq!(
        result
            .limitations
            .iter()
            .map(|limitation| limitation.input)
            .collect::<Vec<_>>(),
        vec![UnresolvedInput::RoundWind]
    );
}

/// `UnresolvedInput` 的稳定标识与 JSON 字段名一致。
#[test]
fn unresolved_input_has_stable_names() {
    assert_eq!(UnresolvedInput::SeatWind.as_str(), "seat_wind");
    assert_eq!(UnresolvedInput::RoundWind.as_str(), "round_wind");
}

// ===== 宝牌数上限 =====

/// `MAX_BONUS_TILES = 64`：0 与 64 通过，65 拒绝。
#[test]
fn bonus_tiles_upper_bound() {
    use mahjong_variants::MAX_BONUS_TILES;

    assert_eq!(MAX_BONUS_TILES, 64);
    let tiles = parse("123m456m789p11s234s");
    for count in [0, MAX_BONUS_TILES] {
        let args = WinningHandArgs::new(&tiles, &[], tile("1s"), false).with_bonus_tiles(count);
        assert_eq!(args.validate_with(&Variant::riichi()), Ok(()), "{count}");
    }

    let args =
        WinningHandArgs::new(&tiles, &[], tile("1s"), false).with_bonus_tiles(MAX_BONUS_TILES + 1);
    assert_eq!(
        args.validate_with(&Variant::riichi()),
        Err(Error::TooManyBonusTiles { count: 65, max: 64 })
    );
}

/// 上限校验在高层入口同样生效；非日麻变种先报上限，再报「不使用宝牌」。
#[test]
fn bonus_tiles_upper_bound_rejects_winning_hand() {
    let tiles = parse("123m456m789p11s234s");
    let args = WinningHandArgs::new(&tiles, &[], tile("1s"), false).with_bonus_tiles(65);
    assert_eq!(
        winning_hand(&args).unwrap_err(),
        Error::TooManyBonusTiles { count: 65, max: 64 }
    );
}
