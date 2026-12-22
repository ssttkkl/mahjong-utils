//! 川麻（血战到底）计分：番型、根、翻倍与单局支付。
//!
//! 地区口径差异集中在 [`SichuanRules`]，默认值取成都血战的常见配置。
//! 桌面级流程（查花猪、查大叫、多家和牌结算）需要牌局状态，不在本模块范围。

use mahjong_core::decompose::WinningShape;
use mahjong_core::tile::Suit;
use mahjong_core::{Error, PatternHit, ScoreContext, ScoreResult, ScoringEngine};

/// 各番型的番数。地区差异通过这里调整。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SichuanFans {
    pub ping_hu: u8,
    pub dui_dui_hu: u8,
    pub qing_yi_se: u8,
    pub qi_dui: u8,
    pub long_qi_dui: u8,
    pub qing_dui: u8,
    pub jiang_dui: u8,
    pub yao_jiu: u8,
    pub dai_yao_jiu: u8,
    pub jin_gou_diao: u8,
    pub shi_ba_luo_han: u8,
}

impl Default for SichuanFans {
    fn default() -> Self {
        SichuanFans {
            ping_hu: 1,
            dui_dui_hu: 1,
            qing_yi_se: 4,
            qi_dui: 4,
            long_qi_dui: 8,
            qing_dui: 8,
            jiang_dui: 8,
            yao_jiu: 8,
            dai_yao_jiu: 4,
            jin_gou_diao: 4,
            shi_ba_luo_han: 16,
        }
    }
}

/// 杠分规则：直杠 / 补杠 / 暗杠的倍率与总开关。
///
/// 默认取常见成都口径：直杠 3 倍、补杠与暗杠各 2 倍（每家）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SichuanKongRules {
    /// 直杠（明杠）倍率，由放杠者支付。
    pub direct: u32,
    /// 补杠（弯杠）每家倍率。
    pub added: u32,
    /// 暗杠每家倍率。
    pub concealed: u32,
    /// 是否计杠分；`false` 时所有杠分支付为 0。
    pub enabled: bool,
}

impl Default for SichuanKongRules {
    fn default() -> Self {
        SichuanKongRules {
            direct: 3,
            added: 2,
            concealed: 2,
            enabled: true,
        }
    }
}

/// 川麻规则配置。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SichuanRules {
    pub fans: SichuanFans,
    /// 底分。
    pub base: u32,
    /// 封顶番数；0 表示不封顶。
    pub cap: u8,
    /// 自摸加番。
    pub self_draw_fan: u8,
    /// 每根加番。
    pub gen_fan: u8,
    /// 杠分规则。
    pub kong: SichuanKongRules,
}

impl Default for SichuanRules {
    fn default() -> Self {
        SichuanRules {
            fans: SichuanFans::default(),
            base: 1,
            cap: 0,
            self_draw_fan: 1,
            gen_fan: 1,
            kong: SichuanKongRules::default(),
        }
    }
}

/// 川麻规则配置：`sichuan.*` 配置键的实体，承载 [`SichuanRules`] 的全部字段。
///
/// 默认值与 [`SichuanRules::default`] 逐字段相等；`to_rules` / `from_rules` 为双向映射。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SichuanConfig {
    /// 底分。
    pub base: u32,
    /// 封顶番数；0 表示不封顶。
    pub cap: u8,
    /// 自摸加番。
    pub self_draw_fan: u8,
    /// 每根加番。
    pub gen_fan: u8,
    /// 各番型番值。
    pub fans: SichuanFans,
    /// 杠分规则。
    pub kong: SichuanKongRules,
}

impl SichuanConfig {
    /// 由现有规则构造配置。
    pub fn from_rules(rules: &SichuanRules) -> SichuanConfig {
        SichuanConfig {
            base: rules.base,
            cap: rules.cap,
            self_draw_fan: rules.self_draw_fan,
            gen_fan: rules.gen_fan,
            fans: rules.fans,
            kong: rules.kong,
        }
    }

    /// 转换回现有规则。
    pub fn to_rules(self) -> SichuanRules {
        SichuanRules {
            fans: self.fans,
            base: self.base,
            cap: self.cap,
            self_draw_fan: self.self_draw_fan,
            gen_fan: self.gen_fan,
            kong: self.kong,
        }
    }
}

impl Default for SichuanConfig {
    fn default() -> SichuanConfig {
        SichuanConfig::from_rules(&SichuanRules::default())
    }
}

/// 川麻计分引擎。
#[derive(Clone, Copy, Debug, Default)]
pub struct SichuanEngine {
    pub rules: SichuanRules,
}

impl SichuanEngine {
    /// 由规则配置构造引擎：同一份 [`SichuanConfig`] 驱动番型、总番、封顶与支付。
    pub fn from_config(config: &SichuanConfig) -> SichuanEngine {
        SichuanEngine {
            rules: config.to_rules(),
        }
    }
}

impl ScoringEngine for SichuanEngine {
    fn id(&self) -> &'static str {
        "sichuan"
    }

    fn score(&self, shape: &WinningShape, ctx: &ScoreContext) -> Result<Vec<ScoreResult>, Error> {
        if ctx.flower_count > 0 {
            return Err(Error::FlowersNotAllowed);
        }
        // 不适用 ≠ 缺失：宝牌与风都不是川麻输入，必须拒绝而不是静默忽略。
        if ctx.bonus_tiles > 0 {
            return Err(Error::Unsupported("川麻计分不接受宝牌".to_owned()));
        }
        if ctx.seat_wind.is_some() || ctx.round_wind.is_some() {
            return Err(Error::Unsupported("川麻计分不接受风".to_owned()));
        }
        let hits = collect(shape, &self.rules);
        let total: u8 = hits.iter().map(|hit| hit.fan as u8).sum();
        let total = if self.rules.cap > 0 {
            total.min(self.rules.cap)
        } else {
            total
        };

        Ok(vec![ScoreResult {
            engine: "sichuan",
            patterns: hits,
            fan: u16::from(total),
            counted_fan: u16::from(total),
            minimum_fan: None,
            minimum_fan_met: true,
            minipoints: None,
            points: None,
        }])
    }
}

fn hit(id: &'static str, name: &'static str, value: u8) -> PatternHit {
    PatternHit::new(id, name, u16::from(value))
}

fn collect(shape: &WinningShape, rules: &SichuanRules) -> Vec<PatternHit> {
    let fans = rules.fans;
    let mut hits = Vec::new();
    let tiles = shape.all_tiles();
    let counts = shape.kind_counts();
    let suits = shape.suits_used();
    let suit_count = suits.iter().filter(|used| **used).count();

    let is_qi_dui = shape.is_seven_pairs();
    let has_quad = counts.contains(&4);
    let is_dui_dui = !is_qi_dui && shape.decomposition.is_standard() && shape.is_all_pungs();
    let is_qing = suit_count == 1;
    let all_terminal = tiles.iter().all(|tile| match tile.kind().suit() {
        Suit::Characters | Suit::Dots | Suit::Bamboo => matches!(tile.kind().rank(), 1 | 9),
        _ => false,
    });
    let dai_yao_jiu = shape.decomposition.is_standard()
        && shape.melds().iter().all(|meld| {
            meld.tiles()
                .iter()
                .any(|tile| matches!(tile.kind().rank(), 1 | 9))
        })
        && shape
            .pair_kind()
            .is_some_and(|pair| matches!(pair.rank(), 1 | 9));
    let jiang_dui = is_dui_dui
        && tiles
            .iter()
            .all(|tile| tile.kind().suit().is_suited() && matches!(tile.kind().rank(), 2 | 5 | 8));
    let jin_gou_diao = shape.decomposition.is_standard()
        && shape
            .melds()
            .iter()
            .all(|meld| meld.source == mahjong_core::MeldSource::Melded)
        && shape.wait == mahjong_core::Wait::Pair
        && !shape.melds().is_empty();
    let shi_ba_luo_han = shape.kan_count() == 4;

    if shi_ba_luo_han {
        hits.push(hit("Sichuan.ShiBaLuoHan", "十八罗汉", fans.shi_ba_luo_han));
    }
    if is_qing && is_dui_dui {
        hits.push(hit("Sichuan.QingDui", "清对", fans.qing_dui));
    } else {
        if is_qing {
            hits.push(hit("Sichuan.QingYiSe", "清一色", fans.qing_yi_se));
        }
        if is_dui_dui {
            hits.push(hit("Sichuan.DuiDuiHu", "对对胡", fans.dui_dui_hu));
        }
    }
    if is_qi_dui {
        if has_quad {
            hits.push(hit("Sichuan.LongQiDui", "龙七对", fans.long_qi_dui));
        } else {
            hits.push(hit("Sichuan.QiDui", "七对", fans.qi_dui));
        }
    }
    if jiang_dui {
        hits.push(hit("Sichuan.JiangDui", "将对", fans.jiang_dui));
    }
    if all_terminal {
        hits.push(hit("Sichuan.YaoJiu", "幺九", fans.yao_jiu));
    } else if dai_yao_jiu && !is_qi_dui {
        hits.push(hit("Sichuan.DaiYaoJiu", "带幺九", fans.dai_yao_jiu));
    }
    if jin_gou_diao {
        hits.push(hit("Sichuan.JinGouDiao", "金钩钓", fans.jin_gou_diao));
    }
    if hits.is_empty() {
        hits.push(hit("Sichuan.PingHu", "平胡", fans.ping_hu));
    }

    // 根：四张相同的牌。七对中的四张已由龙七对体现，不重复计算。
    if !is_qi_dui {
        let gens = counts.iter().filter(|count| **count == 4).count() as u8;
        if gens > 0 {
            hits.push(hit("Sichuan.Gen", "根", gens.saturating_mul(rules.gen_fan)));
        }
    }

    if shape.self_draw && rules.self_draw_fan > 0 {
        hits.push(hit("Sichuan.SelfDraw", "自摸", rules.self_draw_fan));
    }

    // 番值为 0 表示关闭该番型：不输出命中项，也不因此启用其它番型。
    hits.retain(|hit| hit.fan > 0);
    hits
}

/// 单局支付。番数按 `2^fan` 翻倍。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WinPayment {
    /// 荣和全额；自摸时是每家应付。
    pub total: u64,
    /// 付款人数：荣和 1，自摸 3。
    pub payer_count: u8,
    /// 实际总收款：荣和等于 `total`，自摸等于 `total × payer_count`。
    pub total_received: u64,
    /// 点炮时由放炮者支付。
    pub from_discarder: u64,
    /// 自摸时每家的支付。
    pub from_each: u64,
}

/// 计算单局支付。地区规则若不同，调整 [`SichuanRules`] 后复用。
pub fn payment(fan: u8, rules: &SichuanRules, self_draw: bool) -> WinPayment {
    let fan = if rules.cap > 0 {
        fan.min(rules.cap)
    } else {
        fan
    };
    let total = u64::from(rules.base) << fan;
    if self_draw {
        WinPayment {
            total,
            payer_count: 3,
            total_received: total.saturating_mul(3),
            from_discarder: 0,
            from_each: total,
        }
    } else {
        WinPayment {
            total,
            payer_count: 1,
            total_received: total,
            from_discarder: total,
            from_each: 0,
        }
    }
}

/// 杠分类型。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KongKind {
    /// 直杠（明杠），由放杠者支付。
    Direct,
    /// 弯杠 / 补杠，由每家支付。
    Added,
    /// 暗杠，由每家支付。
    Concealed,
}

/// 杠分支付。倍数按常见成都规则：直杠 3 倍、补杠 2 倍、暗杠 2 倍（每家）。
pub fn kong_payment(kind: KongKind, base: u32) -> (u64, u64) {
    kong_payment_with(kind, base, &SichuanKongRules::default())
}

/// 按杠分规则计算杠分支付。`kong.enabled = false` 时所有杠分均为 0。
pub fn kong_payment_with(kind: KongKind, base: u32, kong: &SichuanKongRules) -> (u64, u64) {
    if !kong.enabled {
        return (0, 0);
    }
    let base = u64::from(base);
    match kind {
        KongKind::Direct => (base * u64::from(kong.direct), 0),
        KongKind::Added => (0, base * u64::from(kong.added)),
        KongKind::Concealed => (0, base * u64::from(kong.concealed)),
    }
}

impl SichuanRules {
    /// 按当前规则配置计算杠分支付。
    pub fn kong_payment(&self, kind: KongKind, base: u32) -> (u64, u64) {
        kong_payment_with(kind, base, &self.kong)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mahjong_core::{parse_tiles, winning_shapes, Hand, HandContext, Variant};

    fn score(text: &str, winning_tile: &str) -> PatternHit {
        let variant = Variant::sichuan();
        let hand = Hand::parse(text, &variant.catalog).unwrap();
        let winning_tile = mahjong_core::Tile::parse(winning_tile).unwrap();
        let shapes =
            winning_shapes(&hand, winning_tile, true, &variant, &HandContext::default()).unwrap();
        let engine = SichuanEngine::default();
        let result = engine
            .score(&shapes[0], &ScoreContext::default())
            .unwrap()
            .remove(0);
        result.patterns[0].clone()
    }

    #[test]
    fn detects_pure_flush_and_pungs() {
        let hit = score("111m222m333m55m999m", "9m");
        assert_eq!(hit.id, "Sichuan.QingDui");
    }

    #[test]
    fn detects_dragon_seven_pairs() {
        let hit = score("1111m2233p4455s66s", "6s");
        assert_eq!(hit.id, "Sichuan.LongQiDui");
    }

    #[test]
    fn ping_hu_is_default() {
        let hit = score("123m456m789m123p11s", "1s");
        assert_eq!(hit.id, "Sichuan.PingHu");
    }

    #[test]
    fn payment_doubles_per_fan() {
        let rules = SichuanRules::default();
        let ron = payment(3, &rules, false);
        assert_eq!(ron.total, 8);
        assert_eq!(ron.from_discarder, 8);
        let self_draw = payment(2, &rules, true);
        assert_eq!(self_draw.from_each, 4);
    }

    #[test]
    fn parse_tiles_are_valid_after_scoring() {
        assert_eq!(parse_tiles("11s").unwrap().len(), 2);
    }
}
