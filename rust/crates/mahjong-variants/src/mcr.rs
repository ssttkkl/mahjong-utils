//! 国标（MCR）计分：81 番种、8 番起和、不重复原则下的最大权和。

use mahjong_core::decompose::{Decomposition, MeldSlotKind, MeldSource, Wait, WinningShape};
use mahjong_core::tile::{Suit, TileKind};
use mahjong_core::{Error, PatternHit, ScoreContext, ScoreResult, ScoringEngine};

/// 需要局面信息的番种开关。
#[derive(Clone, Copy, Default, Debug)]
pub struct McrContext {
    /// 杠上开花。
    pub after_kan: bool,
    /// 抢杠和。
    pub robbing_kan: bool,
    /// 海底捞月 / 妙手回春。
    pub last_tile: bool,
    /// 和绝张。
    pub last_copy: bool,
}

/// 国标规则选项。
#[derive(Clone, Copy, Debug)]
pub struct McrEngine {
    pub minimum_fan: u16,
    pub context: McrContext,
    /// 每张花牌的番值（`mcr.flower_value`）。
    pub flower_value: u16,
    /// 无番和的兜底番值（`mcr.no_fan_hand_value`）。
    pub no_fan_hand_value: u16,
    /// “一明杠一暗杠计 5 番”的可选地方口径（`mcr.one_open_one_concealed_kong_five_fan`）。
    pub one_open_one_concealed_kong_five_fan: bool,
}

impl Default for McrEngine {
    fn default() -> Self {
        McrEngine {
            minimum_fan: 8,
            context: McrContext::default(),
            flower_value: 1,
            no_fan_hand_value: 8,
            one_open_one_concealed_kong_five_fan: false,
        }
    }
}

/// 国标规则配置：`mcr.*` 配置键的契约。
///
/// 当前只有 `structural.min_fan` 接入 [`McrEngine::minimum_fan`]；其余三项在
/// MCR 引擎补上花牌、无番和与可选杠番计分前标记为不可用，覆盖时返回
/// `ConfigErrorKind::UnsupportedOption`，不会修改引擎行为。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct McrConfig {
    /// 每张花牌的番值。现有 MCR 计分未读花牌，暂不可用。
    pub flower_value: u16,
    /// 无番和的兜底番值。现有回退写死为 8，暂不可用。
    pub no_fan_hand_value: u16,
    /// “一明杠一暗杠计 5 番”的可选地方口径。番表尚无对应项，暂不可用。
    pub one_open_one_concealed_kong_five_fan: bool,
}

impl Default for McrConfig {
    fn default() -> Self {
        McrConfig {
            flower_value: 1,
            no_fan_hand_value: 8,
            one_open_one_concealed_kong_five_fan: false,
        }
    }
}

impl McrConfig {
    /// 以起和番构造国标引擎。`minimum_fan` 与 `structural.min_fan` 使用同一来源；
    /// 花牌番值、无番和番值与可选杠番口径全部接线。
    pub fn engine(&self, minimum_fan: u16) -> McrEngine {
        McrEngine {
            minimum_fan,
            context: McrContext::default(),
            flower_value: self.flower_value,
            no_fan_hand_value: self.no_fan_hand_value,
            one_open_one_concealed_kong_five_fan: self.one_open_one_concealed_kong_five_fan,
        }
    }
}

/// 国标番种表的一项：稳定标识、显示名与番值。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FanSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub value: u16,
}

const fn fan(id: &'static str, name: &'static str, value: u16) -> FanSpec {
    FanSpec { id, name, value }
}

/// 国标 81 番种表：番值的单一来源，判定函数不得内联另一份番值常量。
pub const FAN_TABLE: &[FanSpec] = &[
    // 88 番
    fan("BigFourWinds", "大四喜", 88),
    fan("BigThreeDragons", "大三元", 88),
    fan("AllGreen", "绿一色", 88),
    fan("NineGates", "九莲宝灯", 88),
    fan("FourKongs", "四杠", 88),
    fan("SevenConsecutivePairs", "连七对", 88),
    fan("ThirteenOrphans", "十三幺", 88),
    // 64 番
    fan("AllTerminals", "清幺九", 64),
    fan("SmallFourWinds", "小四喜", 64),
    fan("SmallThreeDragons", "小三元", 64),
    fan("AllHonors", "字一色", 64),
    fan("FourConcealedPungs", "四暗刻", 64),
    fan("OneSuitDoubleDragon", "一色双龙会", 64),
    // 48 番
    fan("QuadrupleChow", "一色四同顺", 48),
    fan("FourConsecutivePungs", "一色四节高", 48),
    // 32 番
    fan("FourStepChow", "一色四步高", 32),
    fan("ThreeKongs", "三杠", 32),
    fan("AllTerminalsHonors", "混幺九", 32),
    // 24 番
    fan("SevenPairs", "七对", 24),
    fan("SevenHonors", "七星不靠", 24),
    fan("AllEvenPungs", "全双刻", 24),
    fan("FullFlush", "清一色", 24),
    fan("PureTripleChow", "一色三同顺", 24),
    fan("PureShiftedPungs", "一色三节高", 24),
    fan("UpperTiles", "全大", 24),
    fan("MiddleTiles", "全中", 24),
    fan("LowerTiles", "全小", 24),
    // 16 番
    fan("PureStraight", "清龙", 16),
    fan("ThreeSuitDoubleDragon", "三色双龙会", 16),
    fan("PureShiftedChows", "一色三步高", 16),
    fan("AllFives", "全带五", 16),
    fan("TriplePung", "三同刻", 16),
    fan("ThreeConcealedPungs", "三暗刻", 16),
    // 12 番
    fan("LesserHonorsKnitted", "全不靠", 12),
    fan("KnittedStraight", "组合龙", 12),
    fan("BiggerThanFive", "大于五", 12),
    fan("SmallerThanFive", "小于五", 12),
    fan("ThreeWindPungs", "三风刻", 12),
    // 8 番
    fan("MixedStraight", "花龙", 8),
    fan("ReversibleTiles", "推不倒", 8),
    fan("MixedTripleChow", "三色三同顺", 8),
    fan("MixedShiftedPungs", "三色三节高", 8),
    fan("NoFan", "无番和", 8),
    fan("LastTileDraw", "妙手回春", 8),
    fan("LastTileDiscard", "海底捞月", 8),
    fan("KongBlossom", "杠上开花", 8),
    fan("RobbingKong", "抢杠和", 8),
    // 6 番
    fan("AllPungs", "碰碰和", 6),
    fan("HalfFlush", "混一色", 6),
    fan("MixedShiftedChows", "三色三步高", 6),
    fan("FiveGates", "五门齐", 6),
    fan("AllClaims", "全求人", 6),
    fan("TwoConcealedKongs", "双暗杠", 6),
    fan("TwoDragonPungs", "双箭刻", 6),
    // 4 番
    fan("TerminalHonorsEachSet", "全带幺", 4),
    fan("FullyConcealedSelfDraw", "不求人", 4),
    fan("TwoOpenKongs", "双明杠", 4),
    fan("LastTile", "和绝张", 4),
    // 2 番
    fan("DragonPung", "箭刻", 2),
    fan("SeatWind", "门风刻", 2),
    fan("RoundWind", "圈风刻", 2),
    fan("ConcealedHand", "门前清", 2),
    fan("AllChows", "平和", 2),
    fan("TileHog", "四归一", 2),
    fan("DoublePung", "双同刻", 2),
    fan("TwoConcealedPungs", "双暗刻", 2),
    fan("ConcealedKong", "暗杠", 2),
    fan("AllSimples", "断幺", 2),
    // 1 番
    fan("PureDoubleChow", "一般高", 1),
    fan("MixedDoubleChow", "喜相逢", 1),
    fan("ShortStraight", "连六", 1),
    fan("TwoTerminalChows", "老少副", 1),
    fan("TerminalPung", "幺九刻", 1),
    fan("OpenKong", "明杠", 1),
    fan("OneVoidedSuit", "缺一门", 1),
    fan("NoHonors", "无字", 1),
    fan("EdgeWait", "边张", 1),
    fan("ClosedWait", "坎张", 1),
    fan("SingleWait", "单钓将", 1),
    fan("SelfDrawn", "自摸", 1),
    fan("Flower", "花牌", 1),
];

/// 按 id 从番表取番种；判定函数不得内联番值。
fn spec(id: &str) -> FanSpec {
    FAN_TABLE
        .iter()
        .find(|item| item.id == id)
        .copied()
        .unwrap_or_else(|| panic!("番表缺少番种：{id}"))
}

impl ScoringEngine for McrEngine {
    fn id(&self) -> &'static str {
        "mcr"
    }

    fn score(
        &self,
        shape: &WinningShape,
        score_ctx: &ScoreContext,
    ) -> Result<Vec<ScoreResult>, Error> {
        // 不适用 ≠ 缺失：国标不使用宝牌，必须拒绝而不是静默忽略。
        if score_ctx.bonus_tiles > 0 {
            return Err(Error::Unsupported("国标计分不接受宝牌".to_owned()));
        }
        // 自摸只由 WinningShape 提供。
        let mcr_ctx = self.context;
        let mut units = collect_fan_units(shape, mcr_ctx, score_ctx, self);
        // “一明一暗杠计 5 番”的可选口径：恰为一明一暗杠时替换为 5 番组合。
        if self.one_open_one_concealed_kong_five_fan {
            let open = units
                .iter()
                .any(|unit| unit.id == "OpenKong" && unit.count == 1);
            let concealed = units
                .iter()
                .any(|unit| unit.id == "ConcealedKong" && unit.count == 1);
            if open && concealed {
                units.retain(|unit| unit.id != "OpenKong" && unit.id != "ConcealedKong");
                units.push(FanUnit::custom("OneOpenOneConcealedKong", "一明一暗杠", 5));
            }
        }
        let selected = select_max_weight(units)?;
        let mut patterns = aggregate_hits(&selected);
        // 无番和只在“除花牌外没有任何番种”时计入。
        if !patterns.iter().any(|hit| hit.id != "Flower") {
            let no_fan = spec("NoFan");
            patterns.push(PatternHit::new(
                no_fan.id,
                no_fan.name,
                self.no_fan_hand_value,
            ));
        }
        patterns.sort_by(|a, b| b.fan.cmp(&a.fan).then_with(|| a.id.cmp(b.id)));
        let total: u16 = patterns.iter().map(|hit| hit.fan).sum();
        let flower_fan: u16 = patterns
            .iter()
            .find(|hit| hit.id == "Flower")
            .map(|hit| hit.fan)
            .unwrap_or(0);
        let counted_fan = total.saturating_sub(flower_fan);
        let minimum_fan = (self.minimum_fan > 0).then_some(self.minimum_fan);
        let minimum_fan_met = match minimum_fan {
            Some(minimum) => counted_fan >= minimum,
            None => true,
        };

        Ok(vec![ScoreResult {
            engine: "mcr",
            patterns,
            fan: total,
            counted_fan,
            minimum_fan,
            minimum_fan_met,
            minipoints: None,
            points: None,
        }])
    }
}

// ===== 可复计番种单位 =====

/// 一个番种候选单位：可复计番种按“单位番值 × 次数”表达。
#[derive(Clone, Debug)]
struct FanUnit {
    id: &'static str,
    /// 显示名；默认取番表，配置型番种可自定义。
    name: &'static str,
    /// 该单位的命中次数。
    count: u16,
    /// 总番值 = value × count。
    fan: u16,
    /// 幺九刻单位声明的刻子来源（用于按副露来源排除）。
    claims: Vec<TileKind>,
    /// 该单位排除的幺九刻来源（大三元的箭刻不计幺九刻等）。
    excludes: Vec<TileKind>,
    /// 该单位占用的面子下标（低番对子的套算预算）。
    covers: Vec<usize>,
    /// 是否为低番对子家族（一般高/喜相逢/连六/老少副）。
    low: bool,
}

impl FanUnit {
    fn simple(id: &'static str, count: u16) -> FanUnit {
        let spec = spec(id);
        FanUnit {
            id,
            name: spec.name,
            count,
            fan: spec.value.saturating_mul(count),
            claims: Vec::new(),
            excludes: Vec::new(),
            covers: Vec::new(),
            low: false,
        }
    }

    /// 配置型番种（不在 81 项番表内，如可选杠番口径）。
    fn custom(id: &'static str, name: &'static str, fan: u16) -> FanUnit {
        FanUnit {
            id,
            name,
            count: 1,
            fan,
            claims: Vec::new(),
            excludes: Vec::new(),
            covers: Vec::new(),
            low: false,
        }
    }

    fn with_claims(mut self, claims: Vec<TileKind>) -> FanUnit {
        self.claims = claims;
        self
    }

    fn with_excludes(mut self, excludes: Vec<TileKind>) -> FanUnit {
        self.excludes = excludes;
        self
    }

    fn with_covers(mut self, covers: Vec<usize>, low: bool) -> FanUnit {
        self.covers = covers;
        self.low = low;
        self
    }
}

/// 把选中的单位按番种 id 聚合成 PatternHit。
fn aggregate_hits(units: &[FanUnit]) -> Vec<PatternHit> {
    let mut order: Vec<&'static str> = Vec::new();
    let mut by_id: Vec<(&'static str, u16, u16)> = Vec::new();
    for unit in units {
        if let Some(entry) = by_id.iter_mut().find(|(id, _, _)| *id == unit.id) {
            entry.1 += unit.count;
            entry.2 += unit.fan;
        } else {
            order.push(unit.id);
            by_id.push((unit.id, unit.count, unit.fan));
        }
    }
    let mut names: Vec<(&'static str, &'static str)> = Vec::new();
    for unit in units {
        if !names.iter().any(|(id, _)| *id == unit.id) {
            names.push((unit.id, unit.name));
        }
    }
    by_id
        .into_iter()
        .map(|(id, count, fan)| {
            let name = names
                .iter()
                .find(|(name_id, _)| *name_id == id)
                .map(|(_, name)| *name)
                .unwrap_or_else(|| spec(id).name);
            PatternHit::new(id, name, fan).with_count(count)
        })
        .collect()
}

/// 候选单位数上限；超过时返回 `Unsupported` 而不是返回可能错误的低番贪心结果。
const MAX_FAN_UNITS: usize = 96;

/// 最大权和独立集选择：分支定界，权重降序、上界剪枝；
/// 并列时依次比较总番、降序番值列表、稳定 id 列表（取字典序较小者）。
fn select_max_weight(units: Vec<FanUnit>) -> Result<Vec<FanUnit>, Error> {
    if units.len() > MAX_FAN_UNITS {
        return Err(Error::Unsupported(format!(
            "国标番种候选过多（{} > {MAX_FAN_UNITS}），拒绝猜测性结果",
            units.len()
        )));
    }
    let mut units = units;
    units.sort_by(|a, b| {
        b.fan
            .cmp(&a.fan)
            .then_with(|| a.id.cmp(b.id))
            .then_with(|| a.covers.cmp(&b.covers))
    });

    let suffix: Vec<u32> = {
        let mut acc = vec![0u32; units.len() + 1];
        for i in (0..units.len()).rev() {
            acc[i] = acc[i + 1] + u32::from(units[i].fan);
        }
        acc
    };

    struct State {
        best: Vec<usize>,
        best_key: (u32, Vec<u16>, Vec<&'static str>),
    }

    fn better(total: u32, selected: &[usize], units: &[FanUnit], state: &State) -> bool {
        let mut values: Vec<u16> = selected.iter().map(|&i| units[i].fan).collect();
        values.sort_unstable_by(|a, b| b.cmp(a));
        let mut ids: Vec<&'static str> = selected.iter().map(|&i| units[i].id).collect();
        ids.sort_unstable();
        let key = (total, values, ids);
        // 总番大者胜；并列时降序番值列表大者胜；再并列时 id 列表字典序小者胜。
        match key.0.cmp(&state.best_key.0) {
            std::cmp::Ordering::Greater => true,
            std::cmp::Ordering::Less => false,
            std::cmp::Ordering::Equal => match key.1.cmp(&state.best_key.1) {
                std::cmp::Ordering::Greater => true,
                std::cmp::Ordering::Less => false,
                std::cmp::Ordering::Equal => key.2 < state.best_key.2,
            },
        }
    }

    fn conflict(a: &FanUnit, b: &FanUnit, selected: &[&FanUnit]) -> bool {
        if conflicts_global(a.id, b.id) {
            return true;
        }
        // 按副露来源排除幺九刻：任一方向命中即冲突。
        if a.id == "TerminalPung" && !a.claims.is_empty() && b.excludes.contains(&a.claims[0]) {
            return true;
        }
        if b.id == "TerminalPung" && !b.claims.is_empty() && a.excludes.contains(&b.claims[0]) {
            return true;
        }
        // 低番对子预算（见 design §6.4）：
        // 1) 低番边必须无环（不循环组合）；
        // 2) 两个低番单位争用同一个未被已选高番覆盖的面子时，
        //    若双方各自的另一面子都被高番覆盖（即都在“套算”高番牌组），则冲突。
        if a.low && b.low && a.covers.len() == 2 && b.covers.len() == 2 {
            let high_covers: Vec<usize> = selected
                .iter()
                .filter(|unit| !unit.low)
                .flat_map(|unit| unit.covers.iter().copied())
                .collect();
            let (x, y) = (a.covers[0], a.covers[1]);
            let (u, v) = (b.covers[0], b.covers[1]);
            for m in [x, y] {
                if (m == u || m == v) && !high_covers.contains(&m) {
                    let a_other = if x == m { y } else { x };
                    let b_other = if u == m { v } else { u };
                    if high_covers.contains(&a_other) && high_covers.contains(&b_other) {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// 已选低番边构成的图中 `x` 与 `y` 是否连通。
    fn connected(selected: &[&FanUnit], x: usize, y: usize) -> bool {
        let mut visited = std::collections::BTreeSet::new();
        let mut stack = vec![x];
        while let Some(node) = stack.pop() {
            if node == y {
                return true;
            }
            if !visited.insert(node) {
                continue;
            }
            for unit in selected.iter().filter(|unit| unit.low) {
                if unit.covers.len() == 2 {
                    if unit.covers[0] == node {
                        stack.push(unit.covers[1]);
                    }
                    if unit.covers[1] == node {
                        stack.push(unit.covers[0]);
                    }
                }
            }
        }
        false
    }

    let mut state = State {
        best: Vec::new(),
        best_key: (0, Vec::new(), Vec::new()),
    };
    let mut current: Vec<usize> = Vec::new();
    let mut current_total: u32 = 0;
    let mut selected_units: Vec<&FanUnit> = Vec::new();

    fn dfs<'a>(
        index: usize,
        units: &'a [FanUnit],
        suffix: &[u32],
        current: &mut Vec<usize>,
        current_total: &mut u32,
        selected_units: &mut Vec<&'a FanUnit>,
        state: &mut State,
    ) {
        if *current_total + suffix[index] < state.best_key.0 {
            return;
        }
        if index == units.len() {
            if better(*current_total, current, units, state) {
                state.best = current.clone();
                let mut values: Vec<u16> = current.iter().map(|&i| units[i].fan).collect();
                values.sort_unstable_by(|a, b| b.cmp(a));
                let mut ids: Vec<&'static str> = current.iter().map(|&i| units[i].id).collect();
                ids.sort_unstable();
                state.best_key = (*current_total, values, ids);
            }
            return;
        }
        let unit = &units[index];
        // 低番边无环：加入 (x, y) 前 x、y 不得在已选低番边中连通。
        let acyclic = !(unit.low
            && unit.covers.len() == 2
            && connected(selected_units, unit.covers[0], unit.covers[1]));
        let compatible = acyclic
            && selected_units
                .iter()
                .all(|other| !conflict(unit, other, selected_units));
        if compatible {
            current.push(index);
            selected_units.push(unit);
            *current_total += u32::from(unit.fan);
            dfs(
                index + 1,
                units,
                suffix,
                current,
                current_total,
                selected_units,
                state,
            );
            *current_total -= u32::from(unit.fan);
            selected_units.pop();
            current.pop();
        }
        dfs(
            index + 1,
            units,
            suffix,
            current,
            current_total,
            selected_units,
            state,
        );
    }

    dfs(
        0,
        &units,
        &suffix,
        &mut current,
        &mut current_total,
        &mut selected_units,
        &mut state,
    );
    Ok(state.best.into_iter().map(|i| units[i].clone()).collect())
}

/// 全局“不计”关系：两个番种的所有单位不可共存。
const CONFLICTS: &[(&str, &str)] = &[
    // 大番与组成番种
    ("BigFourWinds", "ThreeWindPungs"),
    ("BigFourWinds", "SeatWind"),
    ("BigFourWinds", "RoundWind"),
    ("BigFourWinds", "AllPungs"),
    ("SmallFourWinds", "ThreeWindPungs"),
    ("BigThreeDragons", "TwoDragonPungs"),
    ("BigThreeDragons", "DragonPung"),
    ("SmallThreeDragons", "TwoDragonPungs"),
    ("SmallThreeDragons", "DragonPung"),
    ("TwoDragonPungs", "DragonPung"),
    ("AllGreen", "HalfFlush"),
    ("NineGates", "FullFlush"),
    ("NineGates", "NoHonors"),
    ("NineGates", "ConcealedHand"),
    ("NineGates", "FullyConcealedSelfDraw"),
    ("FullFlush", "OneVoidedSuit"),
    ("HalfFlush", "OneVoidedSuit"),
    ("AllTerminals", "AllTerminalsHonors"),
    ("AllTerminals", "AllPungs"),
    ("AllTerminals", "TerminalPung"),
    ("AllTerminals", "TerminalHonorsEachSet"),
    ("AllTerminalsHonors", "AllHonors"),
    ("AllTerminalsHonors", "AllPungs"),
    ("AllTerminalsHonors", "TerminalPung"),
    ("AllTerminalsHonors", "TerminalHonorsEachSet"),
    ("AllHonors", "AllPungs"),
    ("AllHonors", "TerminalPung"),
    ("AllHonors", "TerminalHonorsEachSet"),
    ("AllHonors", "HalfFlush"),
    ("AllHonors", "NoHonors"),
    // 顺子组合
    ("QuadrupleChow", "PureTripleChow"),
    ("QuadrupleChow", "PureDoubleChow"),
    ("QuadrupleChow", "TileHog"),
    ("PureTripleChow", "PureDoubleChow"),
    ("FourConsecutivePungs", "PureShiftedPungs"),
    ("FourConsecutivePungs", "AllPungs"),
    ("FourStepChow", "PureShiftedChows"),
    ("FourStepChow", "ShortStraight"),
    ("FourStepChow", "TwoTerminalChows"),
    ("PureStraight", "ShortStraight"),
    ("PureStraight", "TwoTerminalChows"),
    ("ThreeSuitDoubleDragon", "AllChows"),
    ("ThreeSuitDoubleDragon", "TwoTerminalChows"),
    ("ThreeSuitDoubleDragon", "MixedDoubleChow"),
    ("OneSuitDoubleDragon", "FullFlush"),
    ("OneSuitDoubleDragon", "AllChows"),
    ("OneSuitDoubleDragon", "PureDoubleChow"),
    ("OneSuitDoubleDragon", "TwoTerminalChows"),
    // 诸刻系列最多同时计 1 项
    ("FourConcealedPungs", "ThreeConcealedPungs"),
    ("FourConcealedPungs", "TwoConcealedPungs"),
    ("ThreeConcealedPungs", "TwoConcealedPungs"),
    // 诸杠组合番种内部两两互斥，且选中组合番种时排除单杠番种
    ("FourKongs", "ThreeKongs"),
    ("FourKongs", "TwoConcealedKongs"),
    ("FourKongs", "TwoOpenKongs"),
    ("FourKongs", "ConcealedKong"),
    ("FourKongs", "OpenKong"),
    ("ThreeKongs", "TwoConcealedKongs"),
    ("ThreeKongs", "TwoOpenKongs"),
    ("ThreeKongs", "ConcealedKong"),
    ("ThreeKongs", "OpenKong"),
    ("TwoConcealedKongs", "TwoOpenKongs"),
    ("TwoConcealedKongs", "ConcealedKong"),
    ("TwoOpenKongs", "OpenKong"),
    // 四杠/三杠与暗刻系列互斥；双暗杠不计双暗刻
    ("FourKongs", "FourConcealedPungs"),
    ("FourKongs", "ThreeConcealedPungs"),
    ("FourKongs", "TwoConcealedPungs"),
    ("ThreeKongs", "FourConcealedPungs"),
    ("ThreeKongs", "ThreeConcealedPungs"),
    ("ThreeKongs", "TwoConcealedPungs"),
    ("TwoConcealedKongs", "TwoConcealedPungs"),
    // 七对与必然门清番种
    ("SevenPairs", "AllPungs"),
    ("SevenPairs", "ConcealedHand"),
    ("SevenPairs", "AllChows"),
    ("SevenPairs", "FullyConcealedSelfDraw"),
    ("SevenConsecutivePairs", "FullyConcealedSelfDraw"),
    ("ThirteenOrphans", "FullyConcealedSelfDraw"),
    ("LesserHonorsKnitted", "FullyConcealedSelfDraw"),
    ("SevenHonors", "LesserHonorsKnitted"),
    ("SevenHonors", "FullyConcealedSelfDraw"),
    ("FourConcealedPungs", "FullyConcealedSelfDraw"),
    // 无字与牌型番种
    ("ReversibleTiles", "OneVoidedSuit"),
    // 四杠/全求人不计单钓将
    ("FourKongs", "SingleWait"),
    ("AllClaims", "SingleWait"),
    // 和牌方式
    ("RobbingKong", "LastTile"),
    ("FullyConcealedSelfDraw", "SelfDrawn"),
    ("LastTileDraw", "SelfDrawn"),
    ("KongBlossom", "SelfDrawn"),
    ("ConcealedHand", "FullyConcealedSelfDraw"),
];

fn conflicts_global(left: &str, right: &str) -> bool {
    CONFLICTS
        .iter()
        .any(|(a, b)| (*a == left && *b == right) || (*a == right && *b == left))
}

// ===== 形状判定辅助 =====

fn is_pure_nine_gates(shape: &WinningShape) -> bool {
    if !shape.is_concealed() || !shape.decomposition.is_standard() || shape.has_honor() {
        return false;
    }
    let counts = shape.kind_counts();
    let mut used_suit = None;
    for suit in 0..3 {
        let total: u8 = counts[suit * 9..suit * 9 + 9].iter().sum();
        if total == 0 {
            continue;
        }
        if total != 14 || used_suit.is_some() {
            return false;
        }
        used_suit = Some(suit);
    }
    let Some(base) = used_suit.map(|suit| suit * 9) else {
        return false;
    };
    counts[base] >= 3 && counts[base + 8] >= 3 && (1..8).all(|offset| counts[base + offset] >= 1)
}

/// 九莲宝灯固定不计的 1 副幺九刻来源（和 2/5/8 时保留另一副）。
fn nine_gates_excluded_claim(shape: &WinningShape) -> Vec<TileKind> {
    let counts = shape.kind_counts();
    let mut used_suit = None;
    for suit in 0..3 {
        let total: u8 = counts[suit * 9..suit * 9 + 9].iter().sum();
        if total > 0 {
            used_suit = Some(suit);
        }
    }
    let Some(base) = used_suit.map(|suit| suit * 9) else {
        return Vec::new();
    };
    let first = TileKind::from_index(base as u8).expect("在局牌种");
    let last = TileKind::from_index((base + 8) as u8).expect("在局牌种");
    let win = shape.winning_tile.kind();
    // 和 1/9 时不计幺九刻；和 2/5/8 时固定排除 1 副、保留另 1 副。
    if win == first || win == last {
        let mut out = Vec::new();
        for kind in [first, last] {
            if shape.pung_kinds().contains(&kind) {
                out.push(kind);
            }
        }
        out
    } else {
        for kind in [first, last] {
            if shape.pung_kinds().contains(&kind) {
                return vec![kind];
            }
        }
        Vec::new()
    }
}

fn is_seven_consecutive_pairs(shape: &WinningShape) -> bool {
    let Decomposition::SevenPairs { pairs } = &shape.decomposition else {
        return false;
    };
    if pairs.len() != 7 || pairs.iter().any(|tile| tile.kind().is_honor()) {
        return false;
    }
    let suit = pairs[0].kind().suit();
    if pairs.iter().any(|tile| tile.kind().suit() != suit) {
        return false;
    }
    let mut ranks: Vec<u8> = pairs.iter().map(|tile| tile.kind().rank()).collect();
    ranks.sort_unstable();
    ranks.windows(2).all(|window| window[1] == window[0] + 1)
}

fn is_one_suit_double_dragon(shape: &WinningShape) -> bool {
    if !shape.decomposition.is_standard() || shape.has_honor() {
        return false;
    }
    let chows = shape.chow_starts();
    if chows.len() != 4 {
        return false;
    }
    let suit = chows[0].0;
    if chows.iter().any(|(other, _)| *other != suit) {
        return false;
    }
    let mut ranks: Vec<u8> = chows.iter().map(|(_, rank)| *rank).collect();
    ranks.sort_unstable();
    ranks == vec![1, 1, 7, 7]
        && shape
            .pair_kind()
            .is_some_and(|kind| kind.rank() == 5 && kind.suit() == suit)
}

fn chow_index_groups(shape: &WinningShape) -> Vec<((Suit, u8), Vec<usize>)> {
    let mut groups: Vec<((Suit, u8), Vec<usize>)> = Vec::new();
    for (index, meld) in shape.melds().iter().enumerate() {
        if !meld.is_chow() {
            continue;
        }
        let key = (meld.tile.kind().suit(), meld.tile.kind().rank());
        if let Some(entry) = groups.iter_mut().find(|(existing, _)| *existing == key) {
            entry.1.push(index);
        } else {
            groups.push((key, vec![index]));
        }
    }
    groups
}

fn has_identical_chows(shape: &WinningShape, need: usize) -> Option<Vec<usize>> {
    chow_index_groups(shape)
        .into_iter()
        .find(|(_, indices)| indices.len() >= need)
        .map(|(_, indices)| indices)
}

fn is_four_identical_chows(shape: &WinningShape) -> Option<Vec<usize>> {
    has_identical_chows(shape, 4)
}

fn consecutive_pungs(shape: &WinningShape, need: usize, step: u8) -> Option<Vec<usize>> {
    let kotsu = shape.pung_kinds();
    if kotsu.len() < need || kotsu.iter().any(|kind| !kind.suit().is_suited()) {
        return None;
    }
    let suit = kotsu[0].suit();
    if kotsu.iter().any(|kind| kind.suit() != suit) {
        return None;
    }
    let mut ranks: Vec<u8> = kotsu.iter().map(|kind| kind.rank()).collect();
    ranks.sort_unstable();
    let mut found = None;
    for window in ranks.windows(need) {
        if window.windows(2).all(|pair| pair[1] == pair[0] + step) {
            let first = window[0];
            let indices: Vec<usize> = shape
                .melds()
                .iter()
                .enumerate()
                .filter(|(_, meld)| {
                    meld.is_pung()
                        && meld.tile.kind().suit() == suit
                        && window.contains(&meld.tile.kind().rank())
                })
                .map(|(index, _)| index)
                .collect();
            if indices.len() >= need {
                found = Some(indices);
                break;
            }
            let _ = first;
        }
    }
    found
}

fn is_four_consecutive_pungs(shape: &WinningShape) -> Option<Vec<usize>> {
    consecutive_pungs(shape, 4, 1)
}

fn is_three_consecutive_pungs(shape: &WinningShape) -> Option<Vec<usize>> {
    consecutive_pungs(shape, 3, 1)
}

fn step_chows(shape: &WinningShape, need: usize, steps: &[u8]) -> Option<Vec<usize>> {
    let chows = shape.chow_starts();
    if chows.len() < need {
        return None;
    }
    // 一色步高只要求同花色的若干顺子构成步高，其余顺子花色不限。
    for suit in Suit::SUITED {
        let mut ranks: Vec<u8> = chows
            .iter()
            .filter(|(other, _)| *other == suit)
            .map(|(_, rank)| *rank)
            .collect();
        ranks.sort_unstable();
        for step in steps {
            for window in ranks.windows(need) {
                if window.windows(2).all(|pair| pair[1] == pair[0] + step) {
                    let indices: Vec<usize> = shape
                        .melds()
                        .iter()
                        .enumerate()
                        .filter(|(_, meld)| {
                            meld.is_chow()
                                && meld.tile.kind().suit() == suit
                                && window.contains(&meld.tile.kind().rank())
                        })
                        .map(|(index, _)| index)
                        .collect();
                    if indices.len() >= need {
                        return Some(indices);
                    }
                }
            }
        }
    }
    None
}

fn is_four_step_chows(shape: &WinningShape) -> Option<Vec<usize>> {
    step_chows(shape, 4, &[1, 2])
}

fn is_three_step_chows(shape: &WinningShape) -> Option<Vec<usize>> {
    step_chows(shape, 3, &[1, 2])
}

/// 清龙：同一花色 123/456/789 三组顺子。
fn pure_straight_indices(shape: &WinningShape) -> Option<Vec<usize>> {
    for suit in Suit::SUITED {
        let starts: Vec<u8> = shape
            .chow_starts()
            .into_iter()
            .filter(|(other, _)| *other == suit)
            .map(|(_, rank)| rank)
            .collect();
        if starts.contains(&1) && starts.contains(&4) && starts.contains(&7) {
            let indices: Vec<usize> = shape
                .melds()
                .iter()
                .enumerate()
                .filter(|(_, meld)| {
                    meld.is_chow()
                        && meld.tile.kind().suit() == suit
                        && matches!(meld.tile.kind().rank(), 1 | 4 | 7)
                })
                .map(|(index, _)| index)
                .collect();
            if indices.len() >= 3 {
                return Some(indices);
            }
        }
    }
    None
}

/// 花龙：三花色 123/456/789 不错位。
fn mixed_straight_indices(shape: &WinningShape) -> Option<Vec<usize>> {
    let chows = shape.chow_starts();
    for first in Suit::SUITED {
        for second in Suit::SUITED {
            for third in Suit::SUITED {
                if first == second || second == third || first == third {
                    continue;
                }
                if chows.contains(&(first, 1))
                    && chows.contains(&(second, 4))
                    && chows.contains(&(third, 7))
                {
                    let indices: Vec<usize> = shape
                        .melds()
                        .iter()
                        .enumerate()
                        .filter(|(_, meld)| {
                            meld.is_chow()
                                && ((meld.tile.kind().suit() == first
                                    && meld.tile.kind().rank() == 1)
                                    || (meld.tile.kind().suit() == second
                                        && meld.tile.kind().rank() == 4)
                                    || (meld.tile.kind().suit() == third
                                        && meld.tile.kind().rank() == 7))
                        })
                        .map(|(index, _)| index)
                        .collect();
                    if indices.len() >= 3 {
                        return Some(indices);
                    }
                }
            }
        }
    }
    None
}

fn is_three_suit_double_dragon(shape: &WinningShape) -> Option<Vec<usize>> {
    let chows = shape.chow_starts();
    if chows.len() != 4 || shape.has_honor() {
        return None;
    }
    for pair_suit in Suit::SUITED {
        let others = Suit::SUITED
            .into_iter()
            .filter(|suit| *suit != pair_suit)
            .collect::<Vec<_>>();
        if others.len() != 2 {
            continue;
        }
        let pair_ok = shape
            .pair_kind()
            .is_some_and(|kind| kind.rank() == 5 && kind.suit() == pair_suit);
        if !pair_ok {
            continue;
        }
        if others
            .iter()
            .all(|suit| chows.contains(&(*suit, 1)) && chows.contains(&(*suit, 7)))
        {
            let indices: Vec<usize> = shape
                .melds()
                .iter()
                .enumerate()
                .filter(|(_, meld)| meld.is_chow() && matches!(meld.tile.kind().rank(), 1 | 7))
                .map(|(index, _)| index)
                .collect();
            return Some(indices);
        }
    }
    None
}

fn is_three_identical_chows(shape: &WinningShape) -> Option<Vec<usize>> {
    has_identical_chows(shape, 3)
}

fn is_three_suited_chows(shape: &WinningShape) -> bool {
    for rank in 1..=7u8 {
        let mut suits = [false; 3];
        for (suit, start) in shape.chow_starts() {
            if start == rank {
                suits[suit.index() as usize] = true;
            }
        }
        if suits.iter().all(|used| *used) {
            return true;
        }
    }
    false
}

/// 三色三步高：只允许三花色顺子依次递增 1；递增 2 不计。
fn is_mixed_shifted_chows(shape: &WinningShape) -> Option<Vec<usize>> {
    let chows = shape.chow_starts();
    for start in 1..=5u8 {
        for a in Suit::SUITED {
            for b in Suit::SUITED {
                for c in Suit::SUITED {
                    if a == b || b == c || a == c {
                        continue;
                    }
                    if chows.contains(&(a, start))
                        && chows.contains(&(b, start + 1))
                        && chows.contains(&(c, start + 2))
                    {
                        let indices: Vec<usize> = shape
                            .melds()
                            .iter()
                            .enumerate()
                            .filter(|(_, meld)| {
                                meld.is_chow()
                                    && matches!(meld.tile.kind().rank(), r if r == start || r == start + 1 || r == start + 2)
                            })
                            .map(|(index, _)| index)
                            .collect();
                        return Some(indices);
                    }
                }
            }
        }
    }
    None
}

fn is_three_suited_pungs(shape: &WinningShape) -> bool {
    for rank in 1..=9u8 {
        let mut suits = [false; 3];
        for kind in shape.pung_kinds() {
            if kind.rank() == rank && kind.suit().is_suited() {
                suits[kind.suit().index() as usize] = true;
            }
        }
        if suits.iter().all(|used| *used) {
            return true;
        }
    }
    false
}

/// 双同刻：每一对跨花色同数字刻子。
fn double_pung_units(shape: &WinningShape) -> Vec<FanUnit> {
    let mut units = Vec::new();
    for rank in 1..=9u8 {
        let indices: Vec<usize> = shape
            .melds()
            .iter()
            .enumerate()
            .filter(|(_, meld)| {
                meld.is_pung()
                    && meld.tile.kind().rank() == rank
                    && meld.tile.kind().suit().is_suited()
            })
            .map(|(index, _)| index)
            .collect();
        for a in 0..indices.len() {
            for b in (a + 1)..indices.len() {
                units.push(
                    FanUnit::simple("DoublePung", 1)
                        .with_covers(vec![indices[a], indices[b]], true),
                );
            }
        }
    }
    units
}

fn is_mixed_shifted_pungs(shape: &WinningShape) -> bool {
    let kotsu = shape.pung_kinds();
    for start in 1..=7u8 {
        for a in Suit::SUITED {
            for b in Suit::SUITED {
                for c in Suit::SUITED {
                    if a == b || b == c || a == c {
                        continue;
                    }
                    if kotsu.contains(&TileKind::from_parts(a, start).unwrap())
                        && kotsu.contains(&TileKind::from_parts(b, start + 1).unwrap())
                        && kotsu.contains(&TileKind::from_parts(c, start + 2).unwrap())
                    {
                        return true;
                    }
                }
            }
        }
    }
    false
}

fn has_five_gates(shape: &WinningShape) -> bool {
    let mut winds = false;
    let mut dragons = false;
    for tile in shape.all_tiles() {
        if tile.kind().is_wind() {
            winds = true;
        }
        if tile.kind().is_dragon() {
            dragons = true;
        }
    }
    let suits = shape.suits_used();
    suits.iter().all(|used| *used) && winds && dragons
}

/// 平和：四副顺子面子（含组合龙顺子）加序数牌将；不要求两面听。
fn is_pinfu_mcr(shape: &WinningShape) -> bool {
    if !shape.decomposition.is_standard() || shape.melds().len() != 4 {
        return false;
    }
    if !shape.melds().iter().all(|meld| meld.is_sequence()) {
        return false;
    }
    shape
        .pair_kind()
        .is_some_and(|pair| pair.suit().is_suited())
}

/// 四归一：每一组四张同种且未开杠的牌。
fn tile_hog_counts(shape: &WinningShape) -> u16 {
    let counts = shape.kind_counts();
    let kan_kinds: Vec<TileKind> = shape
        .melds()
        .iter()
        .filter(|meld| meld.is_kong())
        .map(|meld| meld.tile.kind())
        .collect();
    (0..34)
        .filter(|index| {
            counts[*index] == 4 && !kan_kinds.contains(&TileKind::from_index(*index as u8).unwrap())
        })
        .count() as u16
}

fn is_mixed_double_chow_units(shape: &WinningShape) -> Vec<FanUnit> {
    // 喜相逢：每一对跨花色同起始顺子。
    let mut units = Vec::new();
    for rank in 1..=7u8 {
        let per_suit: Vec<(Suit, Vec<usize>)> = Suit::SUITED
            .iter()
            .filter_map(|suit| {
                let indices: Vec<usize> = shape
                    .melds()
                    .iter()
                    .enumerate()
                    .filter(|(_, meld)| {
                        meld.is_chow()
                            && meld.tile.kind().suit() == *suit
                            && meld.tile.kind().rank() == rank
                    })
                    .map(|(index, _)| index)
                    .collect();
                if indices.is_empty() {
                    None
                } else {
                    Some((*suit, indices))
                }
            })
            .collect();
        for a in 0..per_suit.len() {
            for b in (a + 1)..per_suit.len() {
                for ia in &per_suit[a].1 {
                    for ib in &per_suit[b].1 {
                        units.push(
                            FanUnit::simple("MixedDoubleChow", 1).with_covers(vec![*ia, *ib], true),
                        );
                    }
                }
            }
        }
    }
    units
}

/// 连六：每一对同花色相差 3 的顺子。
fn short_straight_units(shape: &WinningShape) -> Vec<FanUnit> {
    let mut units = Vec::new();
    for suit in Suit::SUITED {
        let groups = chow_index_groups(shape);
        let low: Vec<usize> = groups
            .iter()
            .find(|((s, r), _)| *s == suit && [1u8, 2, 3, 4].contains(r))
            .map(|(_, indices)| indices.clone())
            .unwrap_or_default();
        let _ = low;
        let starts: Vec<(u8, Vec<usize>)> = groups
            .iter()
            .filter(|((s, _), _)| *s == suit)
            .map(|((_, r), indices)| (*r, indices.clone()))
            .collect();
        for (rank, indices) in &starts {
            if let Some((_, high)) = starts.iter().find(|(other, _)| *other == rank + 3) {
                for ia in indices {
                    for ib in high {
                        units.push(
                            FanUnit::simple("ShortStraight", 1).with_covers(vec![*ia, *ib], true),
                        );
                    }
                }
            }
        }
    }
    units
}

/// 老少副：每一对同花色 123 + 789。
fn two_terminal_chow_units(shape: &WinningShape) -> Vec<FanUnit> {
    let mut units = Vec::new();
    for suit in Suit::SUITED {
        let groups = chow_index_groups(shape);
        let low = groups
            .iter()
            .find(|((s, r), _)| *s == suit && *r == 1)
            .map(|(_, indices)| indices.clone());
        let high = groups
            .iter()
            .find(|((s, r), _)| *s == suit && *r == 7)
            .map(|(_, indices)| indices.clone());
        if let (Some(low), Some(high)) = (low, high) {
            for ia in &low {
                for ib in &high {
                    units.push(
                        FanUnit::simple("TwoTerminalChows", 1).with_covers(vec![*ia, *ib], true),
                    );
                }
            }
        }
    }
    units
}

/// 推不倒：筒 1/2/3/4/5/8/9、索 2/4/5/6/8/9、白板；不含 6p/7p。
fn is_reversible_tile(kind: TileKind) -> bool {
    match kind.suit() {
        Suit::Dots => matches!(kind.rank(), 1 | 2 | 3 | 4 | 5 | 8 | 9),
        Suit::Bamboo => matches!(kind.rank(), 2 | 4 | 5 | 6 | 8 | 9),
        Suit::Honor => kind.rank() == 7,
        _ => false,
    }
}

// ===== 番种收集 =====

fn collect_fan_units(
    shape: &WinningShape,
    ctx: McrContext,
    score: &ScoreContext,
    engine: &McrEngine,
) -> Vec<FanUnit> {
    let self_draw = shape.self_draw;
    let mut units: Vec<FanUnit> = Vec::new();
    let tiles = shape.all_tiles();
    let suits = shape.suits_used();
    let suit_count = suits.iter().filter(|used| **used).count();
    let melds = shape.melds();
    let kotsu = shape.pung_kinds();
    let wind_kinds: Vec<TileKind> = kotsu
        .iter()
        .copied()
        .filter(|kind| kind.is_wind())
        .collect();
    let dragon_kinds: Vec<TileKind> = kotsu
        .iter()
        .copied()
        .filter(|kind| kind.is_dragon())
        .collect();
    let kans = shape.kan_count();
    let open_kans = melds
        .iter()
        .filter(|meld| meld.kind == MeldSlotKind::Kong)
        .count();
    let concealed_kans = melds
        .iter()
        .filter(|meld| meld.kind == MeldSlotKind::ConcealedKong)
        .count();
    let concealed_kotsu = shape.concealed_pung_count();
    let is_seven_pairs = shape.is_seven_pairs();
    let is_thirteen_orphans = shape.is_thirteen_orphans();
    let is_no_pair = shape.decomposition.is_no_pair();
    // 标准形专用番种要求“标准形且恰为 4 组面子”，避免七对/无将的空面子集合上
    // `all(...)` 真空成立。
    let standard4 = shape.decomposition.is_standard() && melds.len() == 4;
    let is_concealed = shape.is_concealed();
    let all_tiles =
        |predicate: &dyn Fn(TileKind) -> bool| tiles.iter().all(|tile| predicate(tile.kind()));

    // ===== 88 番 =====
    if wind_kinds.len() == 4 {
        units.push(FanUnit::simple("BigFourWinds", 1).with_excludes(wind_kinds.clone()));
    }
    if dragon_kinds.len() == 3 {
        units.push(FanUnit::simple("BigThreeDragons", 1).with_excludes(dragon_kinds.clone()));
    }
    if all_tiles(&|kind| {
        (kind.suit() == Suit::Bamboo && matches!(kind.rank(), 2 | 3 | 4 | 6 | 8))
            || (kind.is_honor() && kind.rank() == 6)
    }) && !is_no_pair
    {
        units.push(FanUnit::simple("AllGreen", 1));
    }
    if is_pure_nine_gates(shape) {
        units.push(FanUnit::simple("NineGates", 1).with_excludes(nine_gates_excluded_claim(shape)));
    }
    if kans == 4 {
        units.push(FanUnit::simple("FourKongs", 1));
    }
    if is_seven_consecutive_pairs(shape) {
        units.push(FanUnit::simple("SevenConsecutivePairs", 1));
    }
    if is_thirteen_orphans {
        units.push(FanUnit::simple("ThirteenOrphans", 1));
    }

    // ===== 64 番 =====
    if !is_no_pair && all_tiles(&|kind| kind.is_terminal()) {
        units.push(FanUnit::simple("AllTerminals", 1));
    }
    if wind_kinds.len() == 3 && shape.pair_kind().is_some_and(|kind| kind.is_wind()) {
        units.push(FanUnit::simple("SmallFourWinds", 1).with_excludes(wind_kinds.clone()));
    }
    if dragon_kinds.len() == 2 && shape.pair_kind().is_some_and(|kind| kind.is_dragon()) {
        units.push(FanUnit::simple("SmallThreeDragons", 1).with_excludes(dragon_kinds.clone()));
    }
    if !is_no_pair && all_tiles(&|kind| kind.is_honor()) {
        units.push(FanUnit::simple("AllHonors", 1));
    }
    if concealed_kotsu == 4 {
        units.push(FanUnit::simple("FourConcealedPungs", 1));
    }
    if is_one_suit_double_dragon(shape) {
        units.push(FanUnit::simple("OneSuitDoubleDragon", 1));
    }

    // ===== 48 番 =====
    if let Some(indices) = is_four_identical_chows(shape) {
        units.push(FanUnit::simple("QuadrupleChow", 1).with_covers(indices, false));
    }
    if let Some(indices) = is_four_consecutive_pungs(shape) {
        units.push(FanUnit::simple("FourConsecutivePungs", 1).with_covers(indices, false));
    }

    // ===== 32 番 =====
    if let Some(indices) = is_four_step_chows(shape) {
        units.push(FanUnit::simple("FourStepChow", 1).with_covers(indices, false));
    }
    if kans == 3 {
        units.push(FanUnit::simple("ThreeKongs", 1));
    }
    if !is_no_pair
        && !is_thirteen_orphans
        && all_tiles(&|kind| kind.is_terminal_or_honor())
        && !all_tiles(&|kind| kind.is_terminal())
    {
        units.push(FanUnit::simple("AllTerminalsHonors", 1));
    }

    // ===== 24 番 =====
    if is_seven_pairs {
        units.push(FanUnit::simple("SevenPairs", 1));
    }
    if is_no_pair {
        let honor_count = tiles.iter().filter(|tile| tile.kind().is_honor()).count();
        if honor_count == 7 {
            units.push(FanUnit::simple("SevenHonors", 1));
        } else {
            units.push(FanUnit::simple("LesserHonorsKnitted", 1));
        }
        if mahjong_core::KnittedStraight::is_complete(&tiles) {
            units.push(FanUnit::simple("KnittedStraight", 1));
        }
    }
    if standard4
        && shape.is_all_pungs()
        && all_tiles(&|kind| kind.suit().is_suited() && matches!(kind.rank(), 2 | 4 | 6 | 8))
    {
        units.push(FanUnit::simple("AllEvenPungs", 1));
    }
    if !is_no_pair && !is_thirteen_orphans && suit_count == 1 && !shape.has_honor() {
        units.push(FanUnit::simple("FullFlush", 1));
    }
    if let Some(indices) = is_three_identical_chows(shape) {
        units.push(FanUnit::simple("PureTripleChow", 1).with_covers(indices, false));
    }
    if let Some(indices) = is_three_consecutive_pungs(shape) {
        units.push(FanUnit::simple("PureShiftedPungs", 1).with_covers(indices, false));
    }
    if !is_no_pair
        && !shape.has_honor()
        && all_tiles(&|kind| kind.suit().is_suited() && kind.rank() >= 7)
    {
        units.push(FanUnit::simple("UpperTiles", 1));
    }
    if !is_no_pair
        && !shape.has_honor()
        && all_tiles(&|kind| kind.suit().is_suited() && matches!(kind.rank(), 4..=6))
    {
        units.push(FanUnit::simple("MiddleTiles", 1));
    }
    if !is_no_pair
        && !shape.has_honor()
        && all_tiles(&|kind| kind.suit().is_suited() && kind.rank() <= 3)
    {
        units.push(FanUnit::simple("LowerTiles", 1));
    }

    // ===== 16 番 =====
    if let Some(indices) = pure_straight_indices(shape) {
        units.push(FanUnit::simple("PureStraight", 1).with_covers(indices, false));
    }
    if let Some(indices) = is_three_suit_double_dragon(shape) {
        units.push(FanUnit::simple("ThreeSuitDoubleDragon", 1).with_covers(indices, false));
    }
    if let Some(indices) = is_three_step_chows(shape) {
        units.push(FanUnit::simple("PureShiftedChows", 1).with_covers(indices, false));
    }
    // 全带五：每组面子与将都必须有序数牌 5；字牌 5z 不算。
    if standard4
        && melds.iter().all(|meld| {
            meld.tiles()
                .iter()
                .any(|tile| tile.kind().suit().is_suited() && tile.kind().rank() == 5)
        })
        && shape
            .pair_kind()
            .is_some_and(|kind| kind.suit().is_suited() && kind.rank() == 5)
    {
        units.push(FanUnit::simple("AllFives", 1));
    }
    if is_three_suited_pungs(shape) {
        units.push(FanUnit::simple("TriplePung", 1));
    }
    if concealed_kotsu == 3 {
        units.push(FanUnit::simple("ThreeConcealedPungs", 1));
    }

    // ===== 12 番 =====
    if standard4 {
        // 组合龙标准形：3 组 KnittedChow（三花色 147/258/369 不错位）。
        let knitted: Vec<usize> = melds
            .iter()
            .enumerate()
            .filter(|(_, meld)| meld.is_knitted_chow())
            .map(|(index, _)| index)
            .collect();
        if knitted.len() == 3 {
            units.push(FanUnit::simple("KnittedStraight", 1).with_covers(knitted, false));
        }
    }
    if !is_no_pair
        && !shape.has_honor()
        && all_tiles(&|kind| kind.suit().is_suited() && kind.rank() >= 6)
    {
        units.push(FanUnit::simple("BiggerThanFive", 1));
    }
    if !is_no_pair
        && !shape.has_honor()
        && all_tiles(&|kind| kind.suit().is_suited() && kind.rank() <= 4)
    {
        units.push(FanUnit::simple("SmallerThanFive", 1));
    }
    if wind_kinds.len() == 3 {
        units.push(FanUnit::simple("ThreeWindPungs", 1).with_excludes(wind_kinds.clone()));
    }

    // ===== 8 番 =====
    if let Some(indices) = mixed_straight_indices(shape) {
        units.push(FanUnit::simple("MixedStraight", 1).with_covers(indices, false));
    }
    if !is_no_pair && all_tiles(&is_reversible_tile) {
        units.push(FanUnit::simple("ReversibleTiles", 1));
    }
    if is_three_suited_chows(shape) {
        units.push(FanUnit::simple("MixedTripleChow", 1));
    }
    if is_mixed_shifted_pungs(shape) {
        units.push(FanUnit::simple("MixedShiftedPungs", 1));
    }
    if ctx.after_kan {
        units.push(FanUnit::simple("KongBlossom", 1));
    }
    if ctx.robbing_kan {
        units.push(FanUnit::simple("RobbingKong", 1));
    }
    if ctx.last_tile {
        if self_draw {
            units.push(FanUnit::simple("LastTileDraw", 1));
        } else {
            units.push(FanUnit::simple("LastTileDiscard", 1));
        }
    }

    // ===== 6 番 =====
    if standard4 && shape.is_all_pungs() {
        units.push(FanUnit::simple("AllPungs", 1));
    }
    if !is_no_pair && !is_thirteen_orphans && suit_count == 1 && shape.has_honor() {
        units.push(FanUnit::simple("HalfFlush", 1));
    }
    if let Some(indices) = is_mixed_shifted_chows(shape) {
        units.push(FanUnit::simple("MixedShiftedChows", 1).with_covers(indices, false));
    }
    if has_five_gates(shape) && !is_no_pair && !is_thirteen_orphans {
        units.push(FanUnit::simple("FiveGates", 1));
    }
    // 全求人：4 组副露全部为吃/碰/明杠（暗杠为门内，不在此列），且荣和单钓。
    if standard4
        && !self_draw
        && shape.wait == Wait::Pair
        && melds.iter().all(|meld| meld.source == MeldSource::Melded)
    {
        units.push(FanUnit::simple("AllClaims", 1));
    }
    if concealed_kans == 2 {
        units.push(FanUnit::simple("TwoConcealedKongs", 1));
    }
    if dragon_kinds.len() == 2 {
        units.push(FanUnit::simple("TwoDragonPungs", 1).with_excludes(dragon_kinds.clone()));
    }

    // ===== 4 番 =====
    if standard4
        && melds.iter().all(|meld| {
            meld.tiles()
                .iter()
                .any(|tile| tile.kind().is_terminal_or_honor())
        })
        && shape
            .pair_kind()
            .is_some_and(|kind| kind.is_terminal_or_honor())
    {
        units.push(FanUnit::simple("TerminalHonorsEachSet", 1));
    }
    if is_concealed && self_draw && !is_no_pair && !is_seven_pairs && !is_thirteen_orphans {
        units.push(FanUnit::simple("FullyConcealedSelfDraw", 1));
    }
    if open_kans == 2 {
        units.push(FanUnit::simple("TwoOpenKongs", 1));
    }
    if ctx.last_copy {
        units.push(FanUnit::simple("LastTile", 1));
    }

    // ===== 2 番 =====
    for kind in &dragon_kinds {
        units.push(
            FanUnit::simple("DragonPung", 1)
                .with_claims(vec![*kind])
                .with_excludes(vec![*kind]),
        );
    }
    if let Some(seat) = score.seat_wind {
        if kotsu.contains(&seat) {
            units.push(FanUnit::simple("SeatWind", 1).with_excludes(vec![seat]));
        }
    }
    if let Some(round) = score.round_wind {
        if kotsu.contains(&round) {
            units.push(FanUnit::simple("RoundWind", 1).with_excludes(vec![round]));
        }
    }
    if is_concealed && !self_draw && !is_no_pair && !is_seven_pairs && !is_thirteen_orphans {
        units.push(FanUnit::simple("ConcealedHand", 1));
    }
    if is_pinfu_mcr(shape) {
        units.push(FanUnit::simple("AllChows", 1));
    }
    let hog = tile_hog_counts(shape);
    if hog > 0 {
        units.push(FanUnit::simple("TileHog", hog));
    }
    units.extend(double_pung_units(shape));
    if concealed_kotsu >= 2 {
        units.push(FanUnit::simple("TwoConcealedPungs", 1));
    }
    if concealed_kans >= 1 {
        units.push(FanUnit::simple("ConcealedKong", concealed_kans as u16));
    }
    if !is_no_pair && shape.is_all_simple() {
        units.push(FanUnit::simple("AllSimples", 1));
    }

    // ===== 1 番 =====
    // 一般高：每一对同花色同起始顺子。
    for ((_, _), indices) in chow_index_groups(shape) {
        for a in 0..indices.len() {
            for b in (a + 1)..indices.len() {
                // n>=3 时与一色三同顺/四同顺互斥，低番预算内按对展开。
                units.push(
                    FanUnit::simple("PureDoubleChow", 1)
                        .with_covers(vec![indices[a], indices[b]], true),
                );
            }
        }
    }
    units.extend(is_mixed_double_chow_units(shape));
    units.extend(short_straight_units(shape));
    units.extend(two_terminal_chow_units(shape));
    // 幺九刻：每一副幺九/字牌刻子或杠，按来源声明。
    for meld in melds.iter().filter(|meld| meld.is_pung()) {
        let kind = meld.tile.kind();
        if kind.is_terminal_or_honor() {
            units.push(FanUnit::simple("TerminalPung", 1).with_claims(vec![kind]));
        }
    }
    if open_kans >= 1 {
        units.push(FanUnit::simple("OpenKong", open_kans as u16));
    }
    if !is_no_pair && suit_count <= 2 {
        units.push(FanUnit::simple("OneVoidedSuit", 1));
    }
    if !is_no_pair && !shape.has_honor() {
        units.push(FanUnit::simple("NoHonors", 1));
    }
    if !is_no_pair {
        match shape.wait {
            Wait::Edge => units.push(FanUnit::simple("EdgeWait", 1)),
            Wait::Inside => units.push(FanUnit::simple("ClosedWait", 1)),
            Wait::Pair => units.push(FanUnit::simple("SingleWait", 1)),
            _ => {}
        }
    }
    if self_draw {
        units.push(FanUnit::simple("SelfDrawn", 1));
    }
    // 花牌：每张 `flower_value` 番，不计入起和（起和判定由 ScoreResult 承担）。
    if score.flower_count > 0 {
        let flower_spec = spec("Flower");
        let count = u16::from(score.flower_count);
        units.push(FanUnit {
            id: flower_spec.id,
            name: flower_spec.name,
            count,
            fan: engine.flower_value.saturating_mul(count),
            claims: Vec::new(),
            excludes: Vec::new(),
            covers: Vec::new(),
            low: false,
        });
    }

    units
}
