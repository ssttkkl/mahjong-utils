//! 川麻 11 个番型的默认番值、互斥、根、自摸与封顶。
//!
//! 默认口径固定为成都：平胡 1、对对胡 1、清一色 4、七对 4、龙七对 8、清对 8、
//! 将对 8、幺九 8、带幺九 4、金钩钓 4、十八罗汉 16。
//! 分析侧不再读取 `structural.requires_lack_suit`：缺省时枚举三门，
//! 三门齐全即缺一门无解。因此测试手牌只使用两门花色，让枚举自然有解。

use mahjong_core::{
    winning_shapes, Hand, HandContext, Meld, ScoreContext, ScoringEngine, Tile, Variant,
};
use mahjong_variants::{
    winning_hand_with_config, ConfigValue, RuleConfig, RuleConfigPatch, SichuanEngine, WinningHand,
    WinningHandArgs,
};

/// 分析入口：默认成都配置 + `requires_lack_suit = false`。
///
/// 该开关已不参与分析；定缺枚举三门，手牌需自然缺一门。
fn analyze(text: &str, meld_texts: &[&str], winning: &str, self_draw: bool) -> WinningHand {
    let tiles = mahjong_core::parse_tiles(text).unwrap();
    let melds: Vec<Meld> = meld_texts
        .iter()
        .map(|text| Meld::parse_with_concealed_kong(text, true).unwrap())
        .collect();
    let args = WinningHandArgs::new(
        Box::leak(tiles.into_boxed_slice()),
        Box::leak(melds.into_boxed_slice()),
        Tile::parse(winning).unwrap(),
        self_draw,
    );
    winning_hand_with_config(&args, &no_lack_config()).unwrap()
}

fn no_lack_config() -> RuleConfig {
    let mut config = RuleConfig::by_preset("sichuan-chengdu").unwrap();
    config
        .apply(&RuleConfigPatch::overrides(&[(
            "structural.requires_lack_suit",
            ConfigValue::Bool(false),
        )]))
        .unwrap();
    config
}

fn fan_of(hand: &WinningHand, id: &str) -> u16 {
    hand.patterns
        .iter()
        .find(|hit| hit.id == id)
        .unwrap_or_else(|| panic!("缺少番型 {id}：{:?}", hand.pattern_ids()))
        .fan
}

#[test]
fn eleven_fan_types_have_documented_default_values() {
    // 平胡：无其它番型的兜底。
    let ping_hu = analyze("123m456m789m123p11p", &[], "1p", false);
    assert_eq!(ping_hu.pattern_ids(), vec!["Sichuan.PingHu"]);
    assert_eq!(fan_of(&ping_hu, "Sichuan.PingHu"), 1);

    // 对对胡：全刻子但非清一色。
    let dui_dui = analyze("111m222m333p55m999p", &[], "9p", false);
    assert_eq!(fan_of(&dui_dui, "Sichuan.DuiDuiHu"), 1);
    assert!(!dui_dui.pattern_ids().contains(&"Sichuan.QingDui"));

    // 清一色：单花色但含顺子。
    let qing_yi_se = analyze("234m456m789m111m55m", &[], "5m", false);
    assert_eq!(fan_of(&qing_yi_se, "Sichuan.QingYiSe"), 4);
    assert!(!qing_yi_se.pattern_ids().contains(&"Sichuan.DuiDuiHu"));

    // 七对：七个对子且无四张同牌。
    let qi_dui = analyze("1122m3344p556677p", &[], "7p", false);
    assert_eq!(fan_of(&qi_dui, "Sichuan.QiDui"), 4);
    assert!(!qi_dui.pattern_ids().contains(&"Sichuan.LongQiDui"));

    // 龙七对：七对含四张同牌。
    let long_qi_dui = analyze("1111m2233p4455p66p", &[], "6p", false);
    assert_eq!(fan_of(&long_qi_dui, "Sichuan.LongQiDui"), 8);

    // 清对：清一色 + 对对胡。
    let qing_dui = analyze("111m222m333m55m999m", &[], "9m", false);
    assert_eq!(fan_of(&qing_dui, "Sichuan.QingDui"), 8);
    assert!(!qing_dui.pattern_ids().contains(&"Sichuan.QingYiSe"));
    assert!(!qing_dui.pattern_ids().contains(&"Sichuan.DuiDuiHu"));

    // 将对：对对胡且全部 2/5/8。
    let jiang_dui = analyze("222m555m888p55p222p", &[], "2p", false);
    assert_eq!(fan_of(&jiang_dui, "Sichuan.JiangDui"), 8);

    // 带幺九：每副面子与雀头都含 1/9，但并非全幺九。
    let dai_yao_jiu = analyze("123m789m123p789p11m", &[], "1m", false);
    assert_eq!(fan_of(&dai_yao_jiu, "Sichuan.DaiYaoJiu"), 4);
    assert!(!dai_yao_jiu.pattern_ids().contains(&"Sichuan.YaoJiu"));

    // 金钩钓：四副副露 + 单钓。
    let jin_gou_diao = analyze("11m", &["123m", "456m", "789p", "111p"], "1m", false);
    assert_eq!(fan_of(&jin_gou_diao, "Sichuan.JinGouDiao"), 4);

    // 十八罗汉：四杠。
    let shi_ba_luo_han = analyze("55p", &["1111m", "2222m", "3333p", "9999p"], "5p", false);
    assert_eq!(fan_of(&shi_ba_luo_han, "Sichuan.ShiBaLuoHan"), 16);
}

#[test]
fn qing_dui_excludes_qing_yi_se_and_dui_dui_hu() {
    let hand = analyze("111m222m333m55m999m", &[], "9m", false);
    assert_eq!(hand.pattern_ids(), vec!["Sichuan.QingDui"]);
    assert_eq!(hand.fan, 8);
}

#[test]
fn long_qi_dui_excludes_qi_dui_and_gen() {
    let hand = analyze("1111m2233p4455p66p", &[], "6p", false);
    assert_eq!(hand.pattern_ids(), vec!["Sichuan.LongQiDui"]);
    assert!(!hand.pattern_ids().contains(&"Sichuan.Gen"));
    assert_eq!(hand.fan, 8);
}

/// 幺九要求全部牌张都是 1/9，四副刻子加雀头至少占三门，合法缺一门的手牌不可能成和；
/// 因此这里直接对引擎计分，绕开和牌入口的缺门校验。
fn score_without_lack(text: &str, winning: &str) -> Vec<&'static str> {
    let variant = Variant::sichuan();
    let hand = Hand::parse(text, &variant.catalog).unwrap();
    let winning = Tile::parse(winning).unwrap();
    let shapes = winning_shapes(&hand, winning, true, &variant, &HandContext::default()).unwrap();
    let results = SichuanEngine::default()
        .score(&shapes[0], &ScoreContext::default())
        .unwrap();
    results[0]
        .patterns
        .iter()
        .map(|hit| hit.id)
        .collect::<Vec<_>>()
}

#[test]
fn yao_jiu_excludes_dai_yao_jiu() {
    let ids = score_without_lack("111m999m111p999p11s", "1s");
    assert!(ids.contains(&"Sichuan.YaoJiu"), "{ids:?}");
    assert!(!ids.contains(&"Sichuan.DaiYaoJiu"), "{ids:?}");
}

#[test]
fn gen_adds_one_fan_per_quad_outside_seven_pairs() {
    // 单根：四张 1m 分别用于刻子与顺子。
    let one = analyze("111123m456p789p99p", &[], "9p", false);
    assert_eq!(fan_of(&one, "Sichuan.Gen"), 1);

    // 两个根：两组四张同牌（暗杠）。只构成根时仍按平胡兜底，根为附加项。
    let two = analyze("345m678p99p", &["1111m", "2222m"], "9p", false);
    assert_eq!(fan_of(&two, "Sichuan.Gen"), 2);
    assert_eq!(fan_of(&two, "Sichuan.PingHu"), 1);
    assert_eq!(two.fan, 3);
}

#[test]
fn self_draw_fan_is_configurable_and_zero_disables_the_pattern() {
    let tsumo = analyze("123m456m789m123p11p", &[], "1p", true);
    assert_eq!(fan_of(&tsumo, "Sichuan.SelfDraw"), 1);
    assert_eq!(tsumo.fan, 2);

    let mut config = no_lack_config();
    config
        .apply(&RuleConfigPatch::overrides(&[(
            "sichuan.self_draw_fan",
            ConfigValue::Int(0),
        )]))
        .unwrap();
    let tiles = mahjong_core::parse_tiles("123m456m789m123p11p").unwrap();
    let args = WinningHandArgs::new(
        Box::leak(tiles.into_boxed_slice()),
        Box::leak(Vec::new().into_boxed_slice()),
        Tile::parse("1p").unwrap(),
        true,
    );
    let hand = winning_hand_with_config(&args, &config).unwrap();
    assert!(!hand.pattern_ids().contains(&"Sichuan.SelfDraw"));
    assert_eq!(hand.fan, 1);
}

#[test]
fn cap_limits_total_fan_and_zero_means_no_cap() {
    let mut capped = no_lack_config();
    capped
        .apply(&RuleConfigPatch::overrides(&[(
            "sichuan.cap",
            ConfigValue::Int(4),
        )]))
        .unwrap();
    let tiles = mahjong_core::parse_tiles("111m222m333m55m999m").unwrap();
    let args = WinningHandArgs::new(
        Box::leak(tiles.into_boxed_slice()),
        Box::leak(Vec::new().into_boxed_slice()),
        Tile::parse("9m").unwrap(),
        false,
    );
    let hand = winning_hand_with_config(&args, &capped).unwrap();
    // 清对原始 8 番，封顶 4 番。
    assert_eq!(hand.fan, 4);
    assert_eq!(hand.counted_fan, 4);

    // cap = 0 不封顶。
    let default = analyze("111m222m333m55m999m", &[], "9m", false);
    assert_eq!(default.fan, 8);
}

#[test]
fn zero_fan_values_disable_the_pattern_without_enabling_others() {
    let mut config = no_lack_config();
    config
        .apply(&RuleConfigPatch::overrides(&[
            ("sichuan.gen_fan", ConfigValue::Int(0)),
            ("sichuan.self_draw_fan", ConfigValue::Int(0)),
        ]))
        .unwrap();
    // 两杠手牌：根与自摸配置为 0 时不得输出，也不因关闭而启用别的番型。
    let tiles = mahjong_core::parse_tiles("345m678p99p").unwrap();
    let melds: Vec<Meld> = ["1111m", "2222m"]
        .iter()
        .map(|text| Meld::parse_with_concealed_kong(text, true).unwrap())
        .collect();
    let args = WinningHandArgs::new(
        Box::leak(tiles.into_boxed_slice()),
        Box::leak(melds.into_boxed_slice()),
        Tile::parse("9p").unwrap(),
        true,
    );
    let hand = winning_hand_with_config(&args, &config).unwrap();
    assert!(!hand.pattern_ids().contains(&"Sichuan.Gen"));
    assert!(!hand.pattern_ids().contains(&"Sichuan.SelfDraw"));
    // 结构上仍只有平胡兜底，平胡默认 1 番。
    assert_eq!(hand.pattern_ids(), vec!["Sichuan.PingHu"]);
    assert_eq!(hand.fan, 1);

    // 关闭平胡后该手牌不再有任何番型，总番为 0，且不会自动启用别的番型。
    let mut config = no_lack_config();
    config
        .apply(&RuleConfigPatch::overrides(&[(
            "sichuan.fans.ping_hu",
            ConfigValue::Int(0),
        )]))
        .unwrap();
    let tiles = mahjong_core::parse_tiles("123m456m789m123p11p").unwrap();
    let args = WinningHandArgs::new(
        Box::leak(tiles.into_boxed_slice()),
        Box::leak(Vec::new().into_boxed_slice()),
        Tile::parse("1p").unwrap(),
        false,
    );
    let hand = winning_hand_with_config(&args, &config).unwrap();
    assert!(hand.patterns.is_empty(), "{:?}", hand.pattern_ids());
    assert_eq!(hand.fan, 0);
}
