//! 计分契约：规则引擎只依赖统一手牌视图，返回候选结果列表。

use crate::decompose::WinningShape;
use crate::error::Error;
use crate::tile::TileKind;

/// 一条命中的役种或番种。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PatternHit {
    /// 稳定标识，用于互斥与序列化。
    pub id: &'static str,
    pub name: &'static str,
    /// 番数或番值；可复计番种为“单位番值 × 次数”的总番值。
    pub fan: u16,
    /// 命中次数；日麻/川麻恒为 1，国标可复计番种为实际次数。
    pub count: u16,
}

impl PatternHit {
    pub fn new(id: &'static str, name: &'static str, fan: u16) -> PatternHit {
        PatternHit {
            id,
            name,
            fan,
            count: 1,
        }
    }

    /// 设置命中次数；`fan` 应为单位番值乘以 `count`。
    pub fn with_count(mut self, count: u16) -> PatternHit {
        self.count = count;
        self
    }
}

/// 庄闲支付。五个档位一次给出，未发生的档位同样按对应庄闲与和牌方式计算。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Points {
    /// 庄家荣和。
    pub dealer_discard_win: u64,
    /// 庄家自摸时每家的支付。
    pub dealer_self_draw_each: u64,
    /// 闲家荣和。
    pub child_discard_win: u64,
    /// 闲家自摸时庄家的支付。
    pub child_self_draw_from_dealer: u64,
    /// 闲家自摸时其他闲家的支付。
    pub child_self_draw_from_child: u64,
}

/// 单个计分结果。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ScoreResult {
    pub engine: &'static str,
    pub patterns: Vec<PatternHit>,
    /// 总番，含花牌加分。超过 `u16` 时饱和到 `u16::MAX`。
    pub fan: u16,
    /// 计入起和的番；不含花牌。无起和线的规则等于总番。
    pub counted_fan: u16,
    /// 起和线；`None` 表示无起和限制。
    pub minimum_fan: Option<u16>,
    /// `counted_fan >= minimum_fan`；无起和线时为 `true`。
    pub minimum_fan_met: bool,
    /// 仅日麻使用。
    pub minipoints: Option<u8>,
    /// 仅日麻使用。
    pub points: Option<Points>,
}

impl ScoreResult {
    pub fn sort_key(&self) -> (u16, u16, u8) {
        (self.fan, self.counted_fan, self.minipoints.unwrap_or(0))
    }
}

/// 计分上下文。
#[derive(Clone, Copy, Default, Debug)]
pub struct ScoreContext {
    pub bonus_tiles: u32,
    pub seat_wind: Option<TileKind>,
    pub round_wind: Option<TileKind>,
    /// 花牌数量；只影响计分，不进入和牌形与向听。
    pub flower_count: u8,
}

/// 规则计分引擎。
pub trait ScoringEngine {
    fn id(&self) -> &'static str;
    fn score(&self, shape: &WinningShape, ctx: &ScoreContext) -> Result<Vec<ScoreResult>, Error>;
}

/// 一个和牌形状及其全部计分结果。
#[derive(Clone, Debug)]
pub struct Analysis {
    pub shape: WinningShape,
    pub results: Vec<ScoreResult>,
}

/// 分析全部和牌形状并排序。
pub fn analyze(
    shapes: Vec<WinningShape>,
    engine: &dyn ScoringEngine,
    ctx: &ScoreContext,
) -> Result<Vec<Analysis>, Error> {
    if shapes.is_empty() {
        return Err(Error::Unsupported("手牌不构成和牌形".to_owned()));
    }

    let mut analyses = Vec::new();
    for shape in shapes {
        let mut results = engine.score(&shape, ctx)?;
        results.sort_by_key(|result| std::cmp::Reverse(result.sort_key()));
        analyses.push(Analysis { shape, results });
    }

    analyses.sort_by(|a, b| {
        let left = a
            .results
            .first()
            .map(|result| result.sort_key())
            .unwrap_or((0, 0, 0));
        let right = b
            .results
            .first()
            .map(|result| result.sort_key())
            .unwrap_or((0, 0, 0));
        right.cmp(&left)
    });

    Ok(analyses)
}
