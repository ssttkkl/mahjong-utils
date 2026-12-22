use mahjong_core::{EfficiencyInfo, Improvement, MeldEfficiency, Points, Tile, Wait};
use mahjong_variants::{AnalysisLimitation, LackSuitChoice, WinningHand, WinningHandInputs};
use serde_json::{json, Value};

use super::text::partial_set_text;

/// 牌张数组 → JSON 字符串数组。
pub fn tiles(tiles: &[Tile]) -> Value {
    Value::Array(
        tiles
            .iter()
            .map(|tile| Value::String(tile.to_string()))
            .collect(),
    )
}

/// 手牌效率结果 → JSON。
pub fn efficiency_info(info: &EfficiencyInfo) -> Value {
    json!({
        "distance": info.distance,
        "structural_distance": info.structural_distance,
        "dead_tiles": info.dead_tiles,
        "advance": tiles(&info.advance),
        "advance_count": info.advance_count,
        "advance_count_scope": "self_view",
        "good_shape_advance": info.good_shape_advance.as_ref().map(|list| tiles(list)),
        "good_shape_advance_count": info.good_shape_advance_count,
        "improvement": info.improvement.as_ref().map(|map| improvements(map)),
        "improvement_count": info.improvement_count,
        "good_shape_improvement": info.good_shape_improvement.as_ref().map(|map| improvements(map)),
        "good_shape_improvement_count": info.good_shape_improvement_count,
        "discard_to_distance": info.discard_to_distance.as_ref().map(|list| discards(list)),
        "concealed_quad_to_advance": info.concealed_quad_to_advance.as_ref().map(|list| discards(list)),
    })
}

/// 副露机会结果 → JSON。
pub fn meld_efficiency(info: &MeldEfficiency) -> Value {
    json!({
        "distance": info.distance,
        "structural_distance": info.structural_distance,
        "advance_count_scope": "self_view",
        "can_discard_win": info.can_discard_win,
        "pass": info.pass.as_ref().map(efficiency_info),
        "chows": info
            .chows
            .iter()
            .map(|(partial_set, sub)| json!({
                "partial_set": partial_set_text(*partial_set),
                "info": efficiency_info(sub),
            }))
            .collect::<Vec<_>>(),
        "pungs": info.pungs.as_ref().map(efficiency_info),
        "open_kongs": info.open_kongs.as_ref().map(efficiency_info),
    })
}

/// 和牌结果 → JSON。
pub fn winning_hand(hand: &WinningHand) -> Value {
    json!({
        "engine": hand.engine,
        "winning_tile": hand.winning_tile().to_string(),
        "self_draw": hand.is_self_draw(),
        "wait": wait_name(hand.shape.wait),
        "patterns": hand
            .patterns
            .iter()
            .map(|hit| json!({
                "id": hit.id,
                "name": hit.name,
                "fan": hit.fan,
                "count": hit.count,
            }))
            .collect::<Vec<_>>(),
        "fan": hand.fan,
        "counted_fan": hand.counted_fan,
        "minimum_fan": hand.minimum_fan,
        "minimum_fan_met": hand.minimum_fan_met,
        "minipoints": hand.minipoints,
        "points": hand.points.as_ref().map(points),
        "flowers": tiles(&hand.flowers),
        "inputs": winning_hand_inputs(&hand.inputs),
        "limitations": limitations(&hand.limitations),
    })
}

/// 和牌输入回显 → JSON。未给出的值保持 `null`。
pub fn winning_hand_inputs(inputs: &WinningHandInputs) -> Value {
    let extra = inputs.extra_patterns;
    let mcr = inputs.mcr_context;
    json!({
        "bonus_tiles": inputs.bonus_tiles,
        "seat_wind": inputs.seat_wind.map(|kind| Tile::new(kind).to_string()),
        "round_wind": inputs.round_wind.map(|kind| Tile::new(kind).to_string()),
        "extra_patterns": {
            "ready": extra.ready,
            "one_shot": extra.one_shot,
            "after_quad": extra.after_quad,
            "robbing_quad": extra.robbing_quad,
            "last_draw": extra.last_draw,
            "last_discard": extra.last_discard,
            "wready": extra.wready,
            "heavenly_hand": extra.heavenly_hand,
            "earthly_hand": extra.earthly_hand,
        },
        "mcr_context": {
            "after_kan": mcr.after_kan,
            "robbing_kan": mcr.robbing_kan,
            "last_tile": mcr.last_tile,
            "last_copy": mcr.last_copy,
        },
        "lack_suit": inputs.lack_suit.map(|suit| suit.to_char().to_string()),
        "lack_suit_source": inputs.lack_suit_source.map(|source| source.as_str()),
        "lack_suit_candidates": inputs
            .lack_suit_candidates
            .iter()
            .map(|suit| suit.to_char().to_string())
            .collect::<Vec<_>>(),
    })
}

/// 向听结果顶层追加定缺与来源。
pub fn with_lack_suit(mut value: Value, choice: &LackSuitChoice) -> Value {
    value["lack_suit"] = json!(choice.suit.map(|suit| suit.to_char().to_string()));
    value["lack_suit_source"] = json!(choice.source.map(|source| source.as_str()));
    value
}

/// 缺失输入与影响 → JSON。
pub fn limitations(list: &[AnalysisLimitation]) -> Value {
    Value::Array(
        list.iter()
            .map(|item| {
                json!({
                    "input": item.input.as_str(),
                    "effect": item.effect,
                })
            })
            .collect(),
    )
}

/// 庄闲支付 → JSON。
pub fn points(points: &Points) -> Value {
    json!({
        "dealer_discard_win": points.dealer_discard_win,
        "dealer_self_draw_each": points.dealer_self_draw_each,
        "child_discard_win": points.child_discard_win,
        "child_self_draw_from_dealer": points.child_self_draw_from_dealer,
        "child_self_draw_from_child": points.child_self_draw_from_child,
    })
}

fn improvements(map: &[(Tile, Vec<Improvement>)]) -> Value {
    Value::Array(
        map.iter()
            .map(|(tile, list)| {
                json!({
                    "tile": tile.to_string(),
                    "options": list
                        .iter()
                        .map(|item| json!({
                            "discard": item.discard.to_string(),
                            "advance": tiles(&item.advance),
                            "advance_count": item.advance_count,
                        }))
                        .collect::<Vec<_>>(),
                })
            })
            .collect(),
    )
}

fn discards(list: &[(Tile, EfficiencyInfo)]) -> Value {
    Value::Array(
        list.iter()
            .map(|(tile, info)| {
                json!({
                    "tile": tile.to_string(),
                    "info": efficiency_info(info),
                })
            })
            .collect(),
    )
}

fn wait_name(wait: Wait) -> &'static str {
    match wait {
        Wait::Pair => "pair",
        Wait::DoublePair => "double_pair",
        Wait::TwoSided => "two_sided",
        Wait::Inside => "inside",
        Wait::Edge => "edge",
        Wait::NoWait => "no_wait",
    }
}
