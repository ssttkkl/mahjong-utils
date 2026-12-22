//! 川麻定缺枚举：显式优先，缺省时把 `m` / `p` / `s` 三种都算一遍。

use std::cmp::Reverse;

use mahjong_core::{
    EfficiencyInfo, Error, Hand, HandContext, MeldEfficiency, MeldEfficiencyOptions, Suit, Tile,
};

use crate::config::{hand_efficiency_with_config, meld_efficiency_with_config, RuleConfig};

/// 定缺来源：调用方显式给出，或分析入口枚举三门后采用。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LackSuitSource {
    /// 调用方显式给出。
    Explicit,
    /// 分析入口枚举 `m` / `p` / `s` 后采用。
    Enumerated,
}

impl LackSuitSource {
    /// 稳定标识，用于 JSON 与文本输出。
    pub fn as_str(self) -> &'static str {
        match self {
            LackSuitSource::Explicit => "explicit",
            LackSuitSource::Enumerated => "enumerated",
        }
    }
}

/// 本次生效的定缺与来源。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct LackSuitChoice {
    /// 生效花色。
    pub suit: Option<Suit>,
    /// 来源；非川麻或未分析时为 `None`。
    pub source: Option<LackSuitSource>,
    /// 满足缺一门的候选花色，按 `m` < `p` < `s`；显式与向听为空。
    pub candidates: Vec<Suit>,
}

impl LackSuitChoice {
    /// 显式来源。
    pub fn explicit(suit: Option<Suit>) -> LackSuitChoice {
        LackSuitChoice {
            suit,
            source: suit.map(|_| LackSuitSource::Explicit),
            candidates: Vec::new(),
        }
    }

    /// 非川麻：不定缺、不枚举。
    pub fn none() -> LackSuitChoice {
        LackSuitChoice {
            suit: None,
            source: None,
            candidates: Vec::new(),
        }
    }

    /// 枚举来源。
    pub fn enumerated(suit: Suit, candidates: Vec<Suit>) -> LackSuitChoice {
        LackSuitChoice {
            suit: Some(suit),
            source: Some(LackSuitSource::Enumerated),
            candidates,
        }
    }
}

/// 和牌候选：手牌（含副露）里张数为 `0` 的花色，按 `m` < `p` < `s`。
///
/// 三门都出现时返回 [`Error::NoLackSuitSolution`]。
pub fn winning_lack_choice(hand: &Hand) -> Result<LackSuitChoice, Error> {
    let counts = hand.suit_counts()?;
    let candidates: Vec<Suit> = Suit::SUITED
        .into_iter()
        .filter(|suit| counts[suit.index() as usize] == 0)
        .collect();
    match candidates.first() {
        Some(suit) => Ok(LackSuitChoice::enumerated(*suit, candidates)),
        None => Err(Error::NoLackSuitSolution { counts }),
    }
}

fn hand_rank(info: &EfficiencyInfo) -> (i8, Reverse<u32>, i8) {
    (
        info.distance,
        Reverse(info.advance_count),
        info.structural_distance,
    )
}

fn meld_rank(info: &MeldEfficiency) -> (i8, Reverse<u32>, i8) {
    (
        info.distance,
        Reverse(
            info.pass
                .as_ref()
                .map(|pass| pass.advance_count)
                .unwrap_or(0),
        ),
        info.structural_distance,
    )
}

/// 手牌效率：显式定缺只算一门；缺省时枚举三门取最优。
///
/// 排序：距离小 → 进张数大 → 结构向听小 → `m` < `p` < `s`。
pub fn hand_efficiency_with_lack_enumeration(
    hand: &Hand,
    config: &RuleConfig,
    lack: Option<Suit>,
) -> Result<(EfficiencyInfo, LackSuitChoice), Error> {
    if let Some(suit) = lack {
        config.variant().validate_lack_suit(Some(suit))?;
        let info = hand_efficiency_with_config(
            hand,
            config,
            &HandContext {
                lack_suit: Some(suit),
            },
        )?;
        return Ok((info, LackSuitChoice::explicit(Some(suit))));
    }
    if !config.variant().supports_lack_suit {
        let info = hand_efficiency_with_config(hand, config, &HandContext::default())?;
        return Ok((info, LackSuitChoice::none()));
    }

    let mut best: Option<(EfficiencyInfo, Suit)> = None;
    for suit in Suit::SUITED {
        let info = hand_efficiency_with_config(
            hand,
            config,
            &HandContext {
                lack_suit: Some(suit),
            },
        )?;
        let better = match best.as_ref() {
            Some((current, _)) => hand_rank(&info) < hand_rank(current),
            None => true,
        };
        if better {
            best = Some((info, suit));
        }
    }
    let (info, suit) = best.expect("Suit::SUITED 恒有三项");
    Ok((info, LackSuitChoice::enumerated(suit, Vec::new())))
}

/// 副露机会：显式定缺只算一门；缺省时枚举三门取最优。
///
/// 排序：距离小 → `pass` 进张数大 → 结构向听小 → `m` < `p` < `s`。
pub fn meld_efficiency_with_lack_enumeration(
    hand: &Hand,
    chance: Tile,
    config: &RuleConfig,
    options: &MeldEfficiencyOptions,
    lack: Option<Suit>,
) -> Result<(MeldEfficiency, LackSuitChoice), Error> {
    if let Some(suit) = lack {
        config.variant().validate_lack_suit(Some(suit))?;
        let info = meld_efficiency_with_config(
            hand,
            chance,
            config,
            &HandContext {
                lack_suit: Some(suit),
            },
            options,
        )?;
        return Ok((info, LackSuitChoice::explicit(Some(suit))));
    }
    if !config.variant().supports_lack_suit {
        let info =
            meld_efficiency_with_config(hand, chance, config, &HandContext::default(), options)?;
        return Ok((info, LackSuitChoice::none()));
    }

    let mut best: Option<(MeldEfficiency, Suit)> = None;
    for suit in Suit::SUITED {
        let info = meld_efficiency_with_config(
            hand,
            chance,
            config,
            &HandContext {
                lack_suit: Some(suit),
            },
            options,
        )?;
        let better = match best.as_ref() {
            Some((current, _)) => meld_rank(&info) < meld_rank(current),
            None => true,
        };
        if better {
            best = Some((info, suit));
        }
    }
    let (info, suit) = best.expect("Suit::SUITED 恒有三项");
    Ok((info, LackSuitChoice::enumerated(suit, Vec::new())))
}
