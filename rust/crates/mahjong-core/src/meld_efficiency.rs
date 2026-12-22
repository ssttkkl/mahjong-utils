//! 副露机会向听分析。
//!
//! 移植自既有日麻实现 `MeldEfficiency.kt`：在 3n+1 张门清手牌上给出
//! 荣和、吃、碰、明杠四种选择各自的向听信息。每种吃法按搭子区分，
//! 默认排除食替。

use crate::efficiency::{
    apply_dead, dense_of, fill_num, regular_info, shift, shift_dense, CalcOptions, EfficiencyInfo,
    HandContext, PartialSet, PartialSetKind, Position,
};
use crate::error::Error;
use crate::hand::Hand;
use crate::tile::Tile;
use crate::variant::Variant;

/// 副露机会向听分析选项。对齐 Kotlin `MeldEfficiencyArgs`。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MeldEfficiencyOptions {
    /// 是否允许吃。规则本身不允许吃时仍然不会产生吃的结果。
    pub allow_chow: bool,
    /// 仅保留最优向听的打法，不计算退向打法。
    pub best_only: bool,
    /// 是否允许食替。
    pub allow_swap_calling: bool,
}

impl Default for MeldEfficiencyOptions {
    fn default() -> Self {
        MeldEfficiencyOptions {
            allow_chow: true,
            best_only: false,
            allow_swap_calling: false,
        }
    }
}

/// 副露机会向听分析结果。对齐 Kotlin `ShantenWithFuroChance`。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeldEfficiency {
    /// 有效向听数。
    pub distance: i8,
    /// 结构向听数。
    pub structural_distance: i8,
    /// 是否能荣和机会牌。
    pub can_discard_win: bool,
    /// 不副露时的向听信息。
    pub pass: Option<EfficiencyInfo>,
    /// 每种吃法后的向听信息。
    pub chows: Vec<(PartialSet, EfficiencyInfo)>,
    /// 碰后的向听信息；无法碰时为 `None`。
    pub pungs: Option<EfficiencyInfo>,
    /// 明杠后的向听信息；无法明杠时为 `None`。
    pub open_kongs: Option<EfficiencyInfo>,
}

impl MeldEfficiency {
    /// 按搭子查找吃的结果。
    pub fn chow_of(&self, partial_set: PartialSet) -> Option<&EfficiencyInfo> {
        self.chows
            .iter()
            .find(|(key, _)| *key == partial_set)
            .map(|(_, info)| info)
    }
}

/// 副露机会向听分析。
///
/// `chance_tile` 是别人打出、自己可以吃碰杠的牌。门清张数必须是 `3n + 1`。
pub fn meld_efficiency(
    hand: &Hand,
    chance_tile: Tile,
    variant: &Variant,
    ctx: &HandContext,
    options: &MeldEfficiencyOptions,
) -> Result<MeldEfficiency, Error> {
    if !hand.melds().is_empty() {
        return Err(Error::Unsupported("副露机会分析不支持已有副露".to_owned()));
    }
    variant.validate(hand)?;
    variant.validate_lack_suit(ctx.lack_suit)?;

    let catalog = &variant.catalog;
    let pos = Position::from_hand(hand, catalog, ctx.lack_suit)?;
    if pos.concealed_len % 3 != 1 {
        return Err(Error::InvalidTileCount(pos.concealed_len));
    }
    let chance = dense_of(catalog, chance_tile).ok_or(Error::TileNotInPlay(chance_tile))?;
    let used = pos.used();
    if used[chance] >= u16::from(catalog.copies(chance)) {
        return Err(Error::TooManyCopies {
            tile: chance_tile,
            copies: catalog.copies(chance),
        });
    }

    let follow = CalcOptions {
        calc_good_shape_advance: true,
        calc_improvement: true,
        best_only: options.best_only,
        allow_ankan: false,
    };

    // 不副露
    let pass = apply_dead(
        fill_num(
            regular_info(&pos, catalog, CalcOptions::default()),
            &used,
            catalog,
        ),
        pos.dead,
    );
    // 机会牌属于定缺花色时必须打出，不能吃碰杠，也不能荣和。
    if ctx.lack_suit == Some(catalog.suit_of(chance)) {
        return Ok(MeldEfficiency {
            distance: pass.distance,
            structural_distance: pass.structural_distance,
            can_discard_win: false,
            pass: Some(pass),
            chows: Vec::new(),
            pungs: None,
            open_kongs: None,
        });
    }

    let can_discard_win = pass.distance == 0 && pass.advance.contains(&chance_tile);

    // 碰
    let pungs = if pos.concealed[chance] >= 2 {
        let mut sub = pos.clone();
        for _ in 0..2 {
            if let Some(next) = sub.without_tile(chance) {
                sub = next;
            }
        }
        sub.add_meld(chance, 3);
        sub.add_meld_group();
        Some(apply_dead(
            fill_num(regular_info(&sub, catalog, follow), &sub.used(), catalog),
            sub.dead,
        ))
    } else {
        None
    };

    // 吃
    let mut chows: Vec<(PartialSet, EfficiencyInfo)> = Vec::new();
    if options.allow_chow && variant.allows_chi && catalog.suit_of(chance).is_suited() {
        for material in chi_materials(&pos, catalog, chance) {
            let first = material.first();
            let Some(second) = material.second() else {
                continue;
            };
            let Some(meld) = material.with_waiting(chance_tile) else {
                continue;
            };
            let (Some(first_dense), Some(second_dense)) =
                (dense_of(catalog, first), dense_of(catalog, second))
            else {
                continue;
            };
            let mut sub = pos.clone();
            let Some(next) = sub.without_tile(first_dense) else {
                continue;
            };
            sub = next;
            let Some(next) = sub.without_tile(second_dense) else {
                continue;
            };
            sub = next;
            for tile in meld.tiles()? {
                let Some(dense) = dense_of(catalog, tile) else {
                    continue;
                };
                sub.add_meld(dense, 1);
            }
            sub.add_meld_group();

            let mut info = apply_dead(
                fill_num(regular_info(&sub, catalog, follow), &sub.used(), catalog),
                sub.dead,
            );

            if !options.allow_swap_calling {
                let chance_second = second;
                let before_first = shift(material.first(), -1);
                let after_second = shift(chance_second, 1);
                let kept: Vec<(Tile, EfficiencyInfo)> = info
                    .discard_to_distance
                    .take()
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|(discard, _)| {
                        if *discard == chance_tile {
                            return false;
                        }
                        if material.kind() != PartialSetKind::TwoSided {
                            return true;
                        }
                        if chance_tile > chance_second && Some(*discard) == before_first {
                            return false;
                        }
                        if chance_tile < chance_second && Some(*discard) == after_second {
                            return false;
                        }
                        true
                    })
                    .collect();
                // 没有可选弃牌时用极大值占位，随后会被丢弃。
                info.distance = kept
                    .iter()
                    .map(|(_, sub)| sub.distance)
                    .min()
                    .unwrap_or(i8::MAX);
                info.discard_to_distance = Some(kept);
            }

            if info
                .discard_to_distance
                .as_ref()
                .map(|list| !list.is_empty())
                .unwrap_or(false)
            {
                chows.push((material, info));
            }
        }
        chows.sort_by_key(|entry| entry.0);
    }

    // 明杠
    let open_kongs = if pos.concealed[chance] >= 3 {
        let mut sub = pos.clone();
        for _ in 0..3 {
            if let Some(next) = sub.without_tile(chance) {
                sub = next;
            }
        }
        sub.add_meld(chance, 4);
        sub.add_meld_group();
        Some(apply_dead(
            fill_num(regular_info(&sub, catalog, follow), &sub.used(), catalog),
            sub.dead,
        ))
    } else {
        None
    };

    let (distance, structural_distance) = if can_discard_win {
        (-1, -1)
    } else {
        let mut distance = pass.distance;
        let mut structural_distance = pass.structural_distance;
        for (_, info) in &chows {
            distance = distance.min(info.distance);
            structural_distance = structural_distance.min(info.structural_distance);
        }
        if let Some(info) = &pungs {
            distance = distance.min(info.distance);
            structural_distance = structural_distance.min(info.structural_distance);
        }
        if let Some(info) = &open_kongs {
            distance = distance.min(info.distance);
            structural_distance = structural_distance.min(info.structural_distance);
        }
        (distance, structural_distance)
    };

    if options.best_only {
        let pass = if pass.distance == distance {
            Some(pass)
        } else {
            None
        };
        chows.retain(|(_, info)| info.distance == distance);
        let pungs = pungs.filter(|info| info.distance == distance);
        let open_kongs = open_kongs.filter(|info| info.distance == distance);
        return Ok(MeldEfficiency {
            distance,
            structural_distance,
            can_discard_win,
            pass,
            chows,
            pungs,
            open_kongs,
        });
    }

    Ok(MeldEfficiency {
        distance,
        structural_distance,
        can_discard_win,
        pass: Some(pass),
        chows,
        pungs,
        open_kongs,
    })
}

/// 机会牌所有可行的吃法。对齐 Kotlin `furoChanceShanten` 的搭子枚举。
fn chi_materials(
    pos: &Position,
    catalog: &crate::catalog::Catalog,
    chance: usize,
) -> Vec<PartialSet> {
    let mut materials: Vec<PartialSet> = Vec::new();
    let kind = catalog.kind(chance);
    if !kind.suit().is_suited() {
        return materials;
    }
    let rank = kind.rank();
    let has = |dense: Option<usize>| {
        dense
            .map(|dense| pos.concealed.get(dense).copied().unwrap_or(0) >= 1)
            .unwrap_or(false)
    };
    let before_one = shift_dense(catalog, chance, -1);
    let before_two = shift_dense(catalog, chance, -2);
    let after_one = shift_dense(catalog, chance, 1);
    let after_two = shift_dense(catalog, chance, 2);

    // 边张
    if rank == 3 && has(before_one) && has(before_two) {
        if let Some(first) = before_two {
            materials.push(PartialSet::edge(Tile::new(catalog.kind(first))));
        }
    }
    if rank == 7 && has(after_one) && has(after_two) {
        if let Some(first) = after_one {
            materials.push(PartialSet::edge(Tile::new(catalog.kind(first))));
        }
    }

    // 两面
    if (4..=9).contains(&rank) && has(before_one) && has(before_two) {
        if let Some(first) = before_two {
            materials.push(PartialSet::two_sided(Tile::new(catalog.kind(first))));
        }
    }
    if (1..=6).contains(&rank) && has(after_one) && has(after_two) {
        if let Some(first) = after_one {
            materials.push(PartialSet::two_sided(Tile::new(catalog.kind(first))));
        }
    }

    // 坎张
    if (2..=8).contains(&rank) && has(before_one) && has(after_one) {
        if let Some(first) = before_one {
            materials.push(PartialSet::inside(Tile::new(catalog.kind(first))));
        }
    }

    materials.sort();
    materials.dedup();
    materials
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::parse_tiles;

    #[test]
    fn chi_materials_follow_kotlin_rules() {
        let variant = Variant::riichi();
        let catalog = &variant.catalog;
        // 3467m119p 手牌、机会牌 5m：可得 34m 两面、67m 两面、46m 坎张。
        let hand = Hand::parse("3467m119p", catalog).expect("可解析手牌");
        let pos = Position::from_hand(&hand, catalog, None).expect("可构造位置");
        let chance = dense_of(catalog, Tile::parse("5m").unwrap()).unwrap();
        let materials = chi_materials(&pos, catalog, chance);
        let expected = vec![
            PartialSet::two_sided(Tile::parse("3m").unwrap()),
            PartialSet::two_sided(Tile::parse("6m").unwrap()),
            PartialSet::inside(Tile::parse("4m").unwrap()),
        ];
        for partial_set in expected {
            assert!(materials.contains(&partial_set), "缺少吃法 {partial_set:?}");
        }
        assert_eq!(parse_tiles("3467m119p").unwrap().len(), 7);
    }
}
