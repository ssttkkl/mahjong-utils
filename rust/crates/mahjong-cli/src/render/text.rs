use mahjong_core::{
    hand_efficiency as calc_hand_efficiency, EfficiencyInfo, Hand, HandContext, Improvement, Meld,
    PartialSet, Tile, Variant,
};
use mahjong_variants::{LackSuitChoice, LackSuitSource, WinningHand};

use super::messages::Messages;
use crate::error::CliError;

/// 向听结果的人类可读文本。
pub fn hand_efficiency(
    info: &EfficiencyInfo,
    hand: &Hand,
    variant: &Variant,
    ctx: &HandContext,
    choice: &LackSuitChoice,
    msg: &Messages,
) -> Result<String, CliError> {
    let mut out = String::new();
    out.push_str(&format!("{}: {}\n", msg.variant, variant.name));
    out.push_str(&lack_suit_line(choice, msg));
    out.push_str(&status(info.distance, msg));
    out.push_str("\n\n");

    if let Some(discards) = &info.discard_to_distance {
        out.push_str(&format!("{}:\n", msg.discard_choice));
        for (discard, sub) in discards {
            out.push_str(&format!(
                "  {}{}: {}{}{}{}{}\n",
                msg.discard,
                discard,
                sub.advance.len(),
                msg.types,
                sub.advance_count,
                msg.tiles,
                msg.advance
            ));
            if !sub.advance.is_empty() {
                out.push_str(&format!(
                    "    {}: {}\n",
                    msg.advance_tiles,
                    tiles_text(&sub.advance)
                ));
            }
        }
        return Ok(out);
    }

    out.push_str(&format!(
        "{} ({}{}{}{}):\n",
        msg.advance,
        info.advance.len(),
        msg.types,
        info.advance_count,
        msg.tiles
    ));
    out.push_str(&format!("{}\n", tiles_text(&info.advance)));

    if !info.advance.is_empty() {
        out.push('\n');
        out.push_str(&format!("{}:\n", msg.advance_discard_choice));
        for tile in sorted(&info.advance) {
            let mut tiles = hand.tiles().to_vec();
            tiles.push(tile);
            let next = Hand::new(tiles, hand.melds().to_vec(), Vec::new());
            let next_info = calc_hand_efficiency(&next, variant, ctx)?;
            if let Some((discard, sub)) = next_info
                .discard_to_distance
                .as_ref()
                .and_then(|list| list.iter().max_by_key(|(_, sub)| sub.advance_count))
            {
                out.push_str(&format!(
                    "  {}{}{}{}: {}{}\n",
                    msg.draw, tile, msg.discard, discard, sub.advance_count, msg.tiles
                ));
            }
        }
    }

    if info.distance == 1 {
        if let Some(good) = &info.good_shape_advance {
            if !good.is_empty() {
                out.push('\n');
                out.push_str(&format!(
                    "{} ({}{}{}{}):\n",
                    msg.good_shape_advance,
                    good.len(),
                    msg.types,
                    info.good_shape_advance_count.unwrap_or(0),
                    msg.tiles
                ));
                out.push_str(&format!("{}\n", tiles_text(good)));
            }
        }
    }

    if info.distance == 0 {
        append_improvements(
            &mut out,
            msg.improvement,
            info.improvement.as_deref(),
            info.improvement_count.unwrap_or(0),
            msg,
        );
        append_improvements(
            &mut out,
            msg.good_shape_improvement,
            info.good_shape_improvement.as_deref(),
            info.good_shape_improvement_count.unwrap_or(0),
            msg,
        );
    }

    Ok(out)
}

/// 副露机会结果的人类可读文本。
pub fn meld_efficiency(
    info: &mahjong_core::MeldEfficiency,
    chance: Tile,
    choice: &LackSuitChoice,
    msg: &Messages,
) -> String {
    let mut out = String::new();
    out.push_str(&lack_suit_line(choice, msg));
    out.push_str(&format!("{}: {}\n\n", msg.chance, chance));
    if info.can_discard_win {
        out.push_str(msg.agari);
        out.push('\n');
        return out;
    }

    if let Some(pass) = &info.pass {
        out.push_str(&format!("{}: {}\n", msg.pass, msg.distance(pass.distance)));
        if !pass.advance.is_empty() {
            out.push_str(&format!(
                "    {}: {}\n",
                msg.advance_tiles,
                tiles_text(&pass.advance)
            ));
        }
    }

    if !info.chows.is_empty() {
        out.push('\n');
        out.push_str(&format!("{}:\n", msg.chow));
        for (tatsu, sub) in &info.chows {
            out.push_str(&format!(
                "  {}: {}\n",
                partial_set_text(*tatsu),
                msg.distance(sub.distance)
            ));
            append_discard_table(&mut out, sub, msg, 4);
        }
    }

    if let Some(pon) = &info.pungs {
        out.push('\n');
        out.push_str(&format!("{}: {}\n", msg.pung, msg.distance(pon.distance)));
        append_discard_table(&mut out, pon, msg, 4);
    }

    if let Some(minkan) = &info.open_kongs {
        out.push('\n');
        out.push_str(&format!(
            "{}: {}\n",
            msg.open_kong,
            msg.distance(minkan.distance)
        ));
        if !minkan.advance.is_empty() {
            out.push_str(&format!(
                "    {}: {}\n",
                msg.advance_tiles,
                tiles_text(&minkan.advance)
            ));
        }
    }

    out
}

/// 定缺回显行：显式只写花色，枚举附「枚举三门」。非川麻返回空串。
pub fn lack_suit_line(choice: &LackSuitChoice, msg: &Messages) -> String {
    let Some(suit) = choice.suit else {
        return String::new();
    };
    match choice.source {
        Some(LackSuitSource::Enumerated) => {
            let candidates = if choice.candidates.len() > 1 {
                let list = choice
                    .candidates
                    .iter()
                    .map(|candidate| candidate.to_char().to_string())
                    .collect::<Vec<_>>()
                    .join("/");
                format!("，{} {list}", msg.lack_suit_candidates)
            } else {
                String::new()
            };
            format!(
                "{}: {}（{}{}）\n",
                msg.lack_suit,
                suit.to_char(),
                msg.lack_suit_enumerated,
                candidates
            )
        }
        _ => format!("{}: {}\n", msg.lack_suit, suit.to_char()),
    }
}

/// 和牌结果的人类可读文本。
pub fn winning_hand(
    hand: &WinningHand,
    tiles: &[Tile],
    melds: &[Meld],
    agari: Tile,
    dora: u32,
    msg: &Messages,
) -> String {
    let mut out = String::new();
    out.push_str(&format!("{}: {}\n", msg.variant, hand.engine));
    let choice = LackSuitChoice {
        suit: hand.inputs.lack_suit,
        source: hand.inputs.lack_suit_source,
        candidates: hand.inputs.lack_suit_candidates.clone(),
    };
    out.push_str(&lack_suit_line(&choice, msg));
    out.push_str(&format_hand(tiles, melds));
    out.push_str("\n\n");
    out.push_str(&format!("{}: {}\n", msg.winning_tile, agari));
    out.push_str(if hand.shape.self_draw {
        msg.tsumo
    } else {
        msg.ron
    });
    out.push('\n');
    if dora > 0 {
        out.push_str(&format!("{}: {}\n", msg.bonus_tiles, dora));
    }
    if !hand.flowers.is_empty() {
        out.push_str(&format!("{}: {}\n", msg.flowers, tiles_text(&hand.flowers)));
    }
    out.push('\n');
    out.push_str(&format!("{}:\n", msg.patterns));
    for hit in &hand.patterns {
        if hit.count > 1 {
            out.push_str(&format!("  - {} x{}\n", hit.name, hit.count));
        } else {
            out.push_str(&format!("  - {}\n", hit.name));
        }
    }
    out.push('\n');
    out.push_str(&format!("{}: {}\n", msg.fan, hand.fan));
    if hand.engine == "mcr" {
        out.push_str(&format!("{}: {}\n", msg.counted_fan, hand.counted_fan));
        if let Some(minimum) = hand.minimum_fan {
            let status = if hand.minimum_fan_met {
                msg.minimum_fan_met
            } else {
                msg.minimum_fan_not_met
            };
            out.push_str(&format!("{}: {} ({})\n", msg.minimum_fan, minimum, status));
        }
    }
    if let Some(minipoints) = hand.minipoints {
        out.push_str(&format!("{}: {}\n", msg.minipoints, minipoints));
    }
    out.push('\n');
    if let Some(points) = &hand.points {
        append_points(&mut out, points, hand.shape.self_draw, msg);
    }
    if !hand.limitations.is_empty() {
        if !out.ends_with("\n\n") {
            out.push('\n');
        }
        out.push_str(&limitations(&hand.limitations, hand.engine == "mcr", msg));
    }
    out
}

/// 缺失输入说明；列表为空时返回空串。
///
/// `mcr_rule_note` 只在国标下追加起和翻转的总结，避免日麻输出混入国标口径。
pub fn limitations(
    list: &[mahjong_variants::AnalysisLimitation],
    mcr_rule_note: bool,
    msg: &Messages,
) -> String {
    if list.is_empty() {
        return String::new();
    }
    let mut out = format!("{}:\n", msg.limitations);
    for item in list {
        out.push_str(&format!("  - {}\n", item.effect));
    }
    if mcr_rule_note {
        out.push_str(&format!("  {}\n", msg.limitation_note));
    }
    out
}

/// 番符点数的人类可读文本。
pub fn score(
    han: u16,
    hu: u8,
    points: &mahjong_core::Points,
    tsumo: bool,
    parent_only: bool,
    msg: &Messages,
) -> String {
    let mut out = format!("{}: {}\n{}: {}\n\n", msg.fan, han, msg.minipoints, hu);
    if parent_only {
        if tsumo {
            out.push_str(&format!(
                "{}: {}{}\n",
                msg.parent_tsumo, points.dealer_self_draw_each, msg.points
            ));
        } else {
            out.push_str(&format!(
                "{}: {}{}\n",
                msg.parent_ron, points.dealer_discard_win, msg.points
            ));
        }
        return out;
    }
    append_points(&mut out, points, tsumo, msg);
    out
}

fn append_points(out: &mut String, points: &mahjong_core::Points, tsumo: bool, msg: &Messages) {
    if tsumo {
        out.push_str(&format!(
            "{}: {}{}\n",
            msg.parent_tsumo, points.dealer_self_draw_each, msg.points
        ));
        out.push_str(&format!(
            "{}: {}{}{} {}{}{}\n",
            msg.child_tsumo,
            msg.parent,
            points.child_self_draw_from_dealer,
            msg.points,
            msg.child,
            points.child_self_draw_from_child,
            msg.points
        ));
    } else {
        out.push_str(&format!(
            "{}: {}{}\n",
            msg.parent_ron, points.dealer_discard_win, msg.points
        ));
        out.push_str(&format!(
            "{}: {}{}\n",
            msg.child_ron, points.child_discard_win, msg.points
        ));
    }
}

fn append_improvements(
    out: &mut String,
    label: &str,
    map: Option<&[(Tile, Vec<Improvement>)]>,
    num: u32,
    msg: &Messages,
) {
    let Some(map) = map else {
        return;
    };
    if map.is_empty() {
        return;
    }
    out.push('\n');
    out.push_str(&format!("{} ({} {}):\n", label, num, msg.types));
    for (tile, list) in map {
        let options = list
            .iter()
            .map(|item| format!("{}({})", item.discard, item.advance_count))
            .collect::<Vec<_>>()
            .join(", ");
        out.push_str(&format!("  {} -> {}\n", tile, options));
    }
}

fn append_discard_table(out: &mut String, info: &EfficiencyInfo, msg: &Messages, indent: usize) {
    let Some(list) = &info.discard_to_distance else {
        return;
    };
    if list.is_empty() {
        return;
    }
    let pad = " ".repeat(indent);
    out.push_str(&format!("{pad}{}:\n", msg.discard_choice));
    for (discard, advance) in list {
        out.push_str(&format!(
            "{pad}  {}{}: {}{}{}{}\n",
            msg.discard,
            discard,
            advance.advance.len(),
            msg.types,
            advance.advance_count,
            msg.tiles
        ));
        if !advance.advance.is_empty() {
            out.push_str(&format!(
                "{pad}    {}: {}\n",
                msg.advance_tiles,
                tiles_text(&advance.advance)
            ));
        }
    }
}

fn status(n: i8, msg: &Messages) -> String {
    if n < 0 {
        msg.agari.to_owned()
    } else if n == 0 {
        msg.tenpai.to_owned()
    } else {
        msg.distance(n)
    }
}

fn sorted(tiles: &[Tile]) -> Vec<Tile> {
    let mut sorted = tiles.to_vec();
    sorted.sort();
    sorted
}

fn tiles_text(tiles: &[Tile]) -> String {
    sorted(tiles)
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("")
}

fn format_hand(tiles: &[Tile], melds: &[Meld]) -> String {
    let ordered = if tiles.len() % 3 == 2 {
        if let Some((last, rest)) = tiles.split_last() {
            let mut sorted = rest.to_vec();
            sorted.sort();
            sorted.push(*last);
            sorted
        } else {
            Vec::new()
        }
    } else {
        sorted(tiles)
    };
    let mut out = ordered
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("");
    if !melds.is_empty() {
        out.push(' ');
        out.push_str(
            &melds
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(" "),
        );
    }
    out
}

pub(crate) fn partial_set_text(tatsu: PartialSet) -> String {
    let first = tatsu.first();
    match tatsu.second() {
        Some(second) => format!(
            "{}{}{}",
            first.num(),
            second.num(),
            first.kind().suit().to_char()
        ),
        None => first.to_string(),
    }
}
