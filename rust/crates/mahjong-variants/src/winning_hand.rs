//! 日麻和牌高层入口：参数校验、和牌形枚举与单一最优结果。
//!
//! 语义对齐 冻结基线实现 `hora/Hora.kt`、`hora/HoraArgs.kt` 与 `hora/HoraResult.kt`：
//! 先按 `WinningHandArgs.validate` 的 `tiles` 分支校验参数，再枚举全部和牌形与分解，
//! 按番数、符数取单一最优解，返回和牌形、役种集合、番、符与庄闲点数。

use mahjong_core::{
    analyze, winning_shapes, Error, Hand, HandContext, Meld, PatternHit, Points, ScoreContext,
    Tile, TileKind, Variant, WinningShape,
};

use crate::config::RuleConfig;
use crate::riichi::{is_limit_id, ExtraPatterns, RiichiEngine, WinningHandOptions};

/// 副露组数上限，对应 冻结基线 `WinningHandArgs.validate` 的 `melds.size > 4` 判定。
pub const MAX_MELDS: usize = 4;

/// 满手规范化张数。
const HAND_SIZE: usize = 14;

/// 自摸前的规范化张数。
const READY_HAND_SIZE: usize = 13;

/// 和牌分析参数，对应 冻结基线 `WinningHandArgs` 的 `tiles` 形态。
///
/// 字段默认值与冻结基线 `WinningHandArgs.Companion` 一致：`bonus_tiles = 0`、自风与场风为 `None`、
/// `extra_patterns` 与 `options` 取默认值。
#[derive(Clone, Debug)]
pub struct WinningHandArgs<'a> {
    /// 门前的牌。
    pub tiles: &'a [Tile],
    /// 副露。
    pub melds: &'a [Meld],
    /// 和牌张。
    pub winning_tile: Tile,
    /// 是否自摸。
    pub self_draw: bool,
    /// 宝牌数目。
    pub bonus_tiles: u32,
    /// 自风。
    pub seat_wind: Option<TileKind>,
    /// 场风。
    pub round_wind: Option<TileKind>,
    /// 额外役种。
    pub extra_patterns: ExtraPatterns,
    /// 规则选项。
    pub options: WinningHandOptions,
}

impl<'a> WinningHandArgs<'a> {
    /// 构造参数，其余字段取 冻结基线 默认值。
    pub fn new(
        tiles: &'a [Tile],
        melds: &'a [Meld],
        winning_tile: Tile,
        self_draw: bool,
    ) -> WinningHandArgs<'a> {
        WinningHandArgs {
            tiles,
            melds,
            winning_tile,
            self_draw,
            bonus_tiles: 0,
            seat_wind: None,
            round_wind: None,
            extra_patterns: ExtraPatterns::default(),
            options: WinningHandOptions::default(),
        }
    }

    /// 设置宝牌数目。
    pub fn with_bonus_tiles(mut self, bonus_tiles: u32) -> WinningHandArgs<'a> {
        self.bonus_tiles = bonus_tiles;
        self
    }

    /// 设置自风与场风。
    pub fn with_winds(
        mut self,
        seat_wind: Option<TileKind>,
        round_wind: Option<TileKind>,
    ) -> WinningHandArgs<'a> {
        self.seat_wind = seat_wind;
        self.round_wind = round_wind;
        self
    }

    /// 设置额外役种。
    pub fn with_extra_patterns(mut self, extra_patterns: ExtraPatterns) -> WinningHandArgs<'a> {
        self.extra_patterns = extra_patterns;
        self
    }

    /// 设置规则选项。
    pub fn with_options(mut self, options: WinningHandOptions) -> WinningHandArgs<'a> {
        self.options = options;
        self
    }

    /// 由参数拼出手牌：花牌通道留空，副露与门清牌分列。
    pub fn hand(&self) -> Hand {
        Hand::new(self.tiles.to_vec(), self.melds.to_vec(), Vec::new())
    }

    /// 参数校验，顺序与冻结基线 `WinningHandArgs.validate` 的 `tiles` 分支一致。
    ///
    /// 逐条对应（冻结基线 错误 → Rust 错误）：
    ///
    /// | 冻结基线 `WinningHandArgsErrorInfo` | Rust `Error` |
    /// |---------------------------|--------------|
    /// | `tilesIsEmpty` | `InvalidTileCount(0)` |
    /// | `tooManyFuro` | `TooManyMelds { count, max: 4 }` |
    /// | `tilesNumIllegal` | `InvalidTileCount(规范化张数)` |
    /// | `agariNotInTiles` | `WinningTileNotInHand(winning_tile)` |
    /// | `anyTileMoreThan4` | `TooManyCopies { tile, copies: 4 }` |
    ///
    /// `TooManyCopies.copies` 是规则允许的张数（通常 4），不是实际张数；
    /// 与底层 [`mahjong_core::Variant::validate`] 的收集式校验不同，本入口只返回
    /// 顺序上的第一条错误（冻结基线的 `WinningHandArgs.validate` 会收集全部错误项）。
    pub fn validate(&self) -> Result<(), Error> {
        self.validate_with(&Variant::riichi())
    }

    /// 按指定规则校验参数；牌集随规则变化，其余校验顺序不变。
    pub fn validate_with(&self, variant: &Variant) -> Result<(), Error> {
        if self.tiles.is_empty() {
            return Err(Error::InvalidTileCount(0));
        }

        if self.melds.len() > MAX_MELDS {
            return Err(Error::TooManyMelds {
                count: self.melds.len(),
                max: MAX_MELDS,
            });
        }

        let normalized = self.tiles.len() + self.melds.len() * 3;
        if normalized != HAND_SIZE && normalized != READY_HAND_SIZE {
            return Err(Error::InvalidTileCount(normalized));
        }

        if normalized == HAND_SIZE && !self.tiles.contains(&self.winning_tile) {
            return Err(Error::WinningTileNotInHand(self.winning_tile));
        }

        let catalog = &variant.catalog;
        let used = self.hand().used_counts(catalog)?;
        for (dense, count) in used.iter().enumerate() {
            let copies = catalog.copies(dense);
            if *count > u16::from(copies) {
                return Err(Error::TooManyCopies {
                    tile: Tile::new(catalog.kind(dense)),
                    copies,
                });
            }
        }

        Ok(())
    }
}

/// 和牌分析结果，对应 冻结基线 `Hora`。
#[derive(Clone, Debug)]
pub struct WinningHand {
    /// 和牌形（分解、和牌张、自摸、听牌形）。
    pub shape: WinningShape,
    /// 役种集合。
    pub patterns: Vec<PatternHit>,
    /// 是否含役满役种。
    pub has_limit: bool,
    /// 番。超过 `u16` 时饱和到 `u16::MAX`（冻结基线侧为 `Int`），青天井极端复合会触发。
    pub fan: u16,
    /// 符。
    pub minipoints: u8,
    /// 庄闲点数；五个档位一次给出，未发生的档位同样填值，由调用方按和牌方式选取。
    pub points: Points,
}

impl WinningHand {
    /// 和牌张。
    pub fn winning_tile(&self) -> Tile {
        self.shape.winning_tile
    }

    /// 是否自摸。
    pub fn is_self_draw(&self) -> bool {
        self.shape.self_draw
    }

    /// 役种 id 集合，按 id 排序，便于与冻结基线 `Set<Yaku>` 比较。
    pub fn pattern_ids(&self) -> Vec<&'static str> {
        let mut ids: Vec<&'static str> = self.patterns.iter().map(|hit| hit.id).collect();
        ids.sort_unstable();
        ids
    }
}

/// 和牌分析。
///
/// 与冻结基线 `hora(tiles = …, …)` 一致：`13` 张规范化手牌自动补上和牌张，
/// 枚举全部和牌形与分解后按 (番, 符) 取单一最优解。
///
/// 手牌不构成和牌形时返回 [`Error::Unsupported`]，对应 冻结基线的 `shantenNotWinningHand`。
pub fn winning_hand(args: &WinningHandArgs) -> Result<WinningHand, Error> {
    analyze_with(args, &Variant::riichi(), args.options)
}

/// 按规则配置的和牌分析。
///
/// 结构（牌集、和牌形态、七对四张同牌等）取 `config.variant`，计分开关取
/// `config` 的 `RiichiConfig`；`args.options` 不再生效。变种不匹配时返回
/// [`Error::Unsupported`]，不会静默回退到默认配置。
pub fn winning_hand_with_config(
    args: &WinningHandArgs,
    config: &RuleConfig,
) -> Result<WinningHand, Error> {
    let riichi = config
        .riichi_config()
        .map_err(|error| Error::Unsupported(error.message))?;
    analyze_with(args, config.variant(), riichi.to_options())
}

fn analyze_with(
    args: &WinningHandArgs,
    variant: &Variant,
    options: WinningHandOptions,
) -> Result<WinningHand, Error> {
    args.validate_with(variant)?;

    let shapes = winning_shapes(
        &args.hand(),
        args.winning_tile,
        args.self_draw,
        variant,
        &HandContext::default(),
    )?;
    if shapes.is_empty() {
        return Err(Error::Unsupported("手牌不构成和牌形".to_owned()));
    }

    let engine = RiichiEngine {
        options,
        extra_patterns: args.extra_patterns,
    };
    let ctx = ScoreContext {
        bonus_tiles: args.bonus_tiles,
        seat_wind: args.seat_wind,
        round_wind: args.round_wind,
        flower_count: 0,
    };
    let analyses = analyze(shapes, &engine, &ctx)?;
    let best = analyses
        .into_iter()
        .next()
        .ok_or_else(|| Error::Unsupported("手牌不构成和牌形".to_owned()))?;
    let result = best
        .results
        .into_iter()
        .next()
        .ok_or_else(|| Error::Unsupported("手牌不构成和牌形".to_owned()))?;

    // 无役判定看役种命中，而不是总番：青天井或宝牌可能让 fan > 0，但没有役仍然不能和。
    let has_yaku = result.patterns.iter().any(|hit| hit.fan > 0);
    if !has_yaku && !options.allow_no_yaku {
        return Err(Error::NoYaku);
    }

    Ok(WinningHand {
        has_limit: result.patterns.iter().any(|hit| is_limit_id(hit.id)),
        shape: best.shape,
        patterns: result.patterns,
        fan: result.fan,
        minipoints: result.minipoints.unwrap_or(0),
        points: result.points.unwrap_or_default(),
    })
}
