//! 日麻和牌高层入口：参数校验、和牌形枚举与单一最优结果。
//!
//! 语义对齐 冻结基线实现 `hora/Hora.kt`、`hora/HoraArgs.kt` 与 `hora/HoraResult.kt`：
//! 先按 `WinningHandArgs.validate` 的 `tiles` 分支校验参数，再枚举全部和牌形与分解，
//! 按番数、符数取单一最优解，返回和牌形、役种集合、番、符与庄闲点数。

use mahjong_core::{
    analyze, winning_shapes, Error, Hand, HandContext, Meld, PatternHit, Points, ScoreContext,
    ScoringEngine, Suit, Tile, TileKind, Variant, WinningShape,
};

use crate::config::RuleConfig;
use crate::lack_suit::{winning_lack_choice, LackSuitSource};
use crate::mcr::{McrContext, McrEngine};
use crate::riichi::{is_limit_id, ExtraPatterns, RiichiEngine, WinningHandOptions};
use crate::sichuan::SichuanEngine;

/// 副露组数上限，对应 冻结基线 `WinningHandArgs.validate` 的 `melds.size > 4` 判定。
pub const MAX_MELDS: usize = 4;

/// 宝牌数上限。只防明显错误的输入，不是规则上限。
///
/// 赤五不自动换算：`bonus_tiles` 是调用方把赤宝牌、宝牌指示牌、杠宝等加总后的总数。
pub const MAX_BONUS_TILES: u32 = 64;

/// 满手规范化张数。
const HAND_SIZE: usize = 14;

/// 自摸前的规范化张数。
const READY_HAND_SIZE: usize = 13;

/// 未给出、且可能影响结论的输入。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UnresolvedInput {
    /// 自风。
    SeatWind,
    /// 场风。
    RoundWind,
}

impl UnresolvedInput {
    /// 稳定标识，用于 JSON 与文本输出。
    pub fn as_str(self) -> &'static str {
        match self {
            UnresolvedInput::SeatWind => "seat_wind",
            UnresolvedInput::RoundWind => "round_wind",
        }
    }
}

/// 一项缺失输入及其对结论的影响。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AnalysisLimitation {
    /// 缺失的输入。
    pub input: UnresolvedInput,
    /// 影响说明：缺失项按「不匹配」计算，结论可能偏低。
    pub effect: &'static str,
}

/// 参与本次分析的输入回显；字段与 [`WinningHandArgs`] 同名。
#[derive(Clone, Debug)]
pub struct WinningHandInputs {
    /// 宝牌数目；赤五不自动换算，调用方负责加总。
    pub bonus_tiles: u32,
    /// 自风；未给出时为 `None`。
    pub seat_wind: Option<TileKind>,
    /// 场风；未给出时为 `None`。
    pub round_wind: Option<TileKind>,
    /// 额外役种。
    pub extra_patterns: ExtraPatterns,
    /// 国标局面信息。
    pub mcr_context: McrContext,
    /// 本次生效的定缺花色；可能是枚举采用值。
    pub lack_suit: Option<Suit>,
    /// 定缺来源；非川麻时为空。
    pub lack_suit_source: Option<LackSuitSource>,
    /// 满足缺一门的候选花色；显式与非和牌路径为空。
    pub lack_suit_candidates: Vec<Suit>,
}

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
    /// 宝牌数目；赤五不自动换算，调用方负责加总。
    pub bonus_tiles: u32,
    /// 自风。
    pub seat_wind: Option<TileKind>,
    /// 场风。
    pub round_wind: Option<TileKind>,
    /// 额外役种。
    pub extra_patterns: ExtraPatterns,
    /// 规则选项。
    pub options: WinningHandOptions,
    /// 国标局面信息（杠上开花、抢杠和、海底/妙手、和绝张）；日麻/川麻忽略。
    pub mcr_context: McrContext,
    /// 定缺花色（川麻）；`None` 表示未声明定缺。
    pub lack_suit: Option<Suit>,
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
            mcr_context: McrContext::default(),
            lack_suit: None,
        }
    }

    /// 设置国标局面信息。
    pub fn with_mcr_context(mut self, mcr_context: McrContext) -> WinningHandArgs<'a> {
        self.mcr_context = mcr_context;
        self
    }

    /// 设置定缺花色（川麻）。
    pub fn with_lack_suit(mut self, lack_suit: Option<Suit>) -> WinningHandArgs<'a> {
        self.lack_suit = lack_suit;
        self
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

    /// 由参数拼出手牌：`tiles` 中的花牌自动归入花牌通道，不占门清张数。
    pub fn hand(&self) -> Hand {
        Hand::new(self.tiles.to_vec(), self.melds.to_vec(), Vec::new())
    }

    /// 定缺候选用的手牌：13 张输入会把和牌张计入，因为成和时它已进入手牌。
    fn lack_hand(&self) -> Hand {
        let mut tiles = self.tiles.to_vec();
        if self.concealed_len() + self.melds.len() * 3 == READY_HAND_SIZE {
            tiles.push(self.winning_tile);
        }
        Hand::new(tiles, self.melds.to_vec(), Vec::new())
    }

    /// 缺失输入及其影响：只看手牌与副露里实际出现的风牌。
    ///
    /// 风牌要进入和牌形，手牌或副露里至少已有一张同种风牌（和牌张本身也在手牌中，
    /// 或为单骑/双碰所需的对子），因此该结果与按和牌形扫描一致。
    /// 便捷入口返回 `NoYaku` / `BelowMinimumFan` 时，调用方也可用它给出同样说明。
    pub fn limitations(&self) -> Vec<AnalysisLimitation> {
        let has_wind = self.tiles.iter().any(|tile| tile.kind().is_wind())
            || self.melds.iter().any(|meld| {
                meld.tiles()
                    .is_ok_and(|tiles| tiles.iter().any(|tile| tile.kind().is_wind()))
            });
        wind_limitations(has_wind, self.seat_wind, self.round_wind)
    }

    /// 门清牌张数（不含花牌）。
    fn concealed_len(&self) -> usize {
        self.tiles
            .iter()
            .filter(|tile| !tile.kind().is_flower())
            .count()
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
        if self.concealed_len() == 0 {
            return Err(Error::InvalidTileCount(0));
        }

        if self.winning_tile.kind().is_flower() {
            return Err(Error::InvalidTileText(self.winning_tile.to_string()));
        }

        if self.melds.len() > MAX_MELDS {
            return Err(Error::TooManyMelds {
                count: self.melds.len(),
                max: MAX_MELDS,
            });
        }

        let normalized = self.concealed_len() + self.melds.len() * 3;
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

        if self.bonus_tiles > MAX_BONUS_TILES {
            return Err(Error::TooManyBonusTiles {
                count: self.bonus_tiles,
                max: MAX_BONUS_TILES,
            });
        }

        // 定缺可省略：分析入口枚举三门；显式值仍须被规则支持且在牌集中。
        variant.validate_lack_suit(self.lack_suit)?;

        Ok(())
    }
}

/// 和牌分析结果，对应 冻结基线 `Hora`。
#[derive(Clone, Debug)]
pub struct WinningHand {
    /// 计分引擎标识（`riichi` / `mcr` / `sichuan`）。
    pub engine: &'static str,
    /// 和牌形（分解、和牌张、自摸、听牌形）。
    pub shape: WinningShape,
    /// 役种或番种集合。
    pub patterns: Vec<PatternHit>,
    /// 是否含役满役种。
    pub has_limit: bool,
    /// 总番，含花牌加分。
    pub fan: u16,
    /// 计入起和的番，不含花牌。
    pub counted_fan: u16,
    /// 起和线；`None` 表示无起和限制。
    pub minimum_fan: Option<u16>,
    /// 是否达到起和线。
    pub minimum_fan_met: bool,
    /// 符；仅日麻有值。
    pub minipoints: Option<u8>,
    /// 庄闲点数；仅日麻有值。
    pub points: Option<Points>,
    /// 花牌；仅允许花牌的规则有值。
    pub flowers: Vec<Tile>,
    /// 本次分析的输入回显。
    pub inputs: WinningHandInputs,
    /// 缺失输入及其影响；为空表示结论不依赖未给出的输入。
    pub limitations: Vec<AnalysisLimitation>,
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
    winning_hand_with_variant(&Variant::riichi(), args)
}

/// 按规则选择的和牌分析高层入口；`winning_hand` 是其日麻便捷入口。
///
/// 结构（牌集、和牌形态）取 `variant`，计分引擎按规则选择：
/// 日麻走 [`RiichiEngine`]，国标走 [`McrEngine`]，川麻走 [`SichuanEngine`]
/// （结果 `minipoints` / `points` 为 `None`，不返回支付矩阵）。
/// 国标与川麻下 `bonus_tiles`、额外役种与日麻规则选项非默认时 MUST 返回可识别错误；
/// 最优结果未达到起和线时返回 [`Error::BelowMinimumFan`]。
pub fn winning_hand_with_variant(
    variant: &Variant,
    args: &WinningHandArgs,
) -> Result<WinningHand, Error> {
    match variant.name {
        "mcr" => {
            let engine = McrEngine {
                context: args.mcr_context,
                ..McrEngine::default()
            };
            let ctx = mcr_score_context(args);
            analyze_inner(
                args,
                variant,
                &engine,
                &ctx,
                AnalyzeSettings {
                    strict_minimum_fan: true,
                    allow_no_yaku: true,
                    non_riichi_label: Some("国标"),
                    detect_limit: false,
                },
            )
        }
        "riichi" => {
            let engine = RiichiEngine {
                options: args.options,
                extra_patterns: args.extra_patterns,
            };
            let ctx = ScoreContext {
                bonus_tiles: args.bonus_tiles,
                seat_wind: args.seat_wind,
                round_wind: args.round_wind,
                flower_count: 0,
            };
            analyze_inner(
                args,
                variant,
                &engine,
                &ctx,
                AnalyzeSettings {
                    strict_minimum_fan: false,
                    allow_no_yaku: args.options.allow_no_yaku,
                    non_riichi_label: None,
                    detect_limit: true,
                },
            )
        }
        "sichuan" => analyze_inner(
            args,
            variant,
            &SichuanEngine::default(),
            &sichuan_score_context(args),
            AnalyzeSettings {
                strict_minimum_fan: true,
                allow_no_yaku: true,
                non_riichi_label: Some("川麻"),
                detect_limit: false,
            },
        ),
        other => Err(Error::Unsupported(format!(
            "规则模式 {other} 暂无和牌高层入口"
        ))),
    }
}

/// 按规则配置的和牌分析。
///
/// 结构（牌集、和牌形态、七对四张同牌等）取 `config.variant`，计分开关取
/// `config` 的变种计分配置；`args.options` 在日麻下生效、在国标/川麻下非默认时拒绝。
/// 变种不匹配时返回 [`Error::Unsupported`]，不会静默回退到默认配置。
pub fn winning_hand_with_config(
    args: &WinningHandArgs,
    config: &RuleConfig,
) -> Result<WinningHand, Error> {
    match config.variant().name {
        "mcr" => {
            let engine = McrEngine {
                context: args.mcr_context,
                ..config
                    .mcr_engine()
                    .map_err(|error| Error::Unsupported(error.message))?
            };
            let ctx = mcr_score_context(args);
            analyze_inner(
                args,
                config.variant(),
                &engine,
                &ctx,
                AnalyzeSettings {
                    strict_minimum_fan: true,
                    allow_no_yaku: true,
                    non_riichi_label: Some("国标"),
                    detect_limit: false,
                },
            )
        }
        "riichi" => {
            let riichi = config
                .riichi_config()
                .map_err(|error| Error::Unsupported(error.message))?;
            let options = riichi.to_options();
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
            analyze_inner(
                args,
                config.variant(),
                &engine,
                &ctx,
                AnalyzeSettings {
                    strict_minimum_fan: false,
                    allow_no_yaku: options.allow_no_yaku,
                    non_riichi_label: None,
                    detect_limit: true,
                },
            )
        }
        "sichuan" => {
            let sichuan = config
                .sichuan_config()
                .map_err(|error| Error::Unsupported(error.message))?;
            let engine = SichuanEngine::from_config(sichuan);
            analyze_inner(
                args,
                config.variant(),
                &engine,
                &sichuan_score_context(args),
                AnalyzeSettings {
                    strict_minimum_fan: true,
                    allow_no_yaku: true,
                    non_riichi_label: Some("川麻"),
                    detect_limit: false,
                },
            )
        }
        other => Err(Error::Unsupported(format!(
            "规则模式 {other} 暂无和牌高层入口"
        ))),
    }
}

/// 分析接口（不因低于起和而丢弃结果）：同 [`winning_hand_with_variant`]。
/// 但最优结果未达到起和线时仍返回，仅 `minimum_fan_met = false`。
pub fn analyze_winning_hand_with_variant(
    variant: &Variant,
    args: &WinningHandArgs,
) -> Result<WinningHand, Error> {
    match variant.name {
        "mcr" => {
            let engine = McrEngine {
                context: args.mcr_context,
                ..McrEngine::default()
            };
            let ctx = mcr_score_context(args);
            analyze_inner(
                args,
                variant,
                &engine,
                &ctx,
                AnalyzeSettings {
                    strict_minimum_fan: false,
                    allow_no_yaku: true,
                    non_riichi_label: Some("国标"),
                    detect_limit: false,
                },
            )
        }
        "riichi" => {
            let engine = RiichiEngine {
                options: args.options,
                extra_patterns: args.extra_patterns,
            };
            let ctx = ScoreContext {
                bonus_tiles: args.bonus_tiles,
                seat_wind: args.seat_wind,
                round_wind: args.round_wind,
                flower_count: 0,
            };
            analyze_inner(
                args,
                variant,
                &engine,
                &ctx,
                AnalyzeSettings {
                    strict_minimum_fan: false,
                    allow_no_yaku: args.options.allow_no_yaku,
                    non_riichi_label: None,
                    detect_limit: true,
                },
            )
        }
        "sichuan" => analyze_inner(
            args,
            variant,
            &SichuanEngine::default(),
            &sichuan_score_context(args),
            AnalyzeSettings {
                strict_minimum_fan: false,
                allow_no_yaku: true,
                non_riichi_label: Some("川麻"),
                detect_limit: false,
            },
        ),
        other => Err(Error::Unsupported(format!(
            "规则模式 {other} 暂无和牌高层入口"
        ))),
    }
}

/// 按规则配置的分析接口；结构取 `config.variant()`，引擎取配置，低于起和不报错。
pub fn analyze_winning_hand_with_config(
    args: &WinningHandArgs,
    config: &RuleConfig,
) -> Result<WinningHand, Error> {
    match config.variant().name {
        "mcr" => {
            let engine = McrEngine {
                context: args.mcr_context,
                ..config
                    .mcr_engine()
                    .map_err(|error| Error::Unsupported(error.message))?
            };
            let ctx = mcr_score_context(args);
            analyze_inner(
                args,
                config.variant(),
                &engine,
                &ctx,
                AnalyzeSettings {
                    strict_minimum_fan: false,
                    allow_no_yaku: true,
                    non_riichi_label: Some("国标"),
                    detect_limit: false,
                },
            )
        }
        "riichi" => {
            let riichi = config
                .riichi_config()
                .map_err(|error| Error::Unsupported(error.message))?;
            let options = riichi.to_options();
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
            analyze_inner(
                args,
                config.variant(),
                &engine,
                &ctx,
                AnalyzeSettings {
                    strict_minimum_fan: false,
                    allow_no_yaku: options.allow_no_yaku,
                    non_riichi_label: None,
                    detect_limit: true,
                },
            )
        }
        "sichuan" => {
            let sichuan = config
                .sichuan_config()
                .map_err(|error| Error::Unsupported(error.message))?;
            let engine = SichuanEngine::from_config(sichuan);
            analyze_inner(
                args,
                config.variant(),
                &engine,
                &sichuan_score_context(args),
                AnalyzeSettings {
                    strict_minimum_fan: false,
                    allow_no_yaku: true,
                    non_riichi_label: Some("川麻"),
                    detect_limit: false,
                },
            )
        }
        other => Err(Error::Unsupported(format!(
            "规则模式 {other} 暂无和牌高层入口"
        ))),
    }
}

/// 国标/川麻拒绝日麻专属参数：宝牌、额外役种与日麻规则选项非默认时返回可识别错误。
fn validate_non_riichi_args(args: &WinningHandArgs, variant_label: &str) -> Result<(), Error> {
    if args.bonus_tiles > 0 {
        return Err(Error::Unsupported(format!(
            "{variant_label}不使用宝牌；花牌请直接写在手牌中"
        )));
    }
    if args.extra_patterns != ExtraPatterns::default() {
        return Err(Error::Unsupported(format!(
            "{variant_label}不支持日麻额外役种"
        )));
    }
    if args.options != WinningHandOptions::default() {
        return Err(Error::Unsupported(format!(
            "{variant_label}不支持日麻规则选项"
        )));
    }
    Ok(())
}

/// 国标计分上下文：花牌计入 `flower_count`，宝牌恒为 0。
fn mcr_score_context(args: &WinningHandArgs) -> ScoreContext {
    ScoreContext {
        bonus_tiles: 0,
        seat_wind: args.seat_wind,
        round_wind: args.round_wind,
        flower_count: args.hand().flowers().len() as u8,
    }
}

/// 缺失风的影响说明；只有手牌里出现风牌时才列出。
fn wind_limitations(
    has_wind: bool,
    seat_wind: Option<TileKind>,
    round_wind: Option<TileKind>,
) -> Vec<AnalysisLimitation> {
    if !has_wind {
        return Vec::new();
    }
    let mut limitations = Vec::new();
    if seat_wind.is_none() {
        limitations.push(AnalysisLimitation {
            input: UnresolvedInput::SeatWind,
            effect: "未提供自风，按不匹配计算：日麻自风役、连风雀头符与国标门风刻（2 番）未计；番数与点数可能偏低，国标起和判定可能翻转",
        });
    }
    if round_wind.is_none() {
        limitations.push(AnalysisLimitation {
            input: UnresolvedInput::RoundWind,
            effect: "未提供场风，按不匹配计算：日麻场风役与国标圈风刻（2 番）未计；番数与点数可能偏低，国标起和判定可能翻转",
        });
    }
    limitations
}

/// 川麻计分上下文：牌集无风牌，风由引擎按不适用输入拒绝。
fn sichuan_score_context(args: &WinningHandArgs) -> ScoreContext {
    ScoreContext {
        bonus_tiles: 0,
        seat_wind: args.seat_wind,
        round_wind: args.round_wind,
        flower_count: 0,
    }
}

/// 通用分析路径的变种差异开关。
struct AnalyzeSettings {
    /// 最优结果低于起和线时是否返回 [`Error::BelowMinimumFan`]。
    strict_minimum_fan: bool,
    /// 无任何 `fan > 0` 役种命中时是否允许和牌（日麻门禁）。
    allow_no_yaku: bool,
    /// 非日麻变种标签：给出时在校验后拒绝宝牌/额外役/日麻选项。
    non_riichi_label: Option<&'static str>,
    /// 是否按役满 id 推导 `has_limit`（仅日麻）。
    detect_limit: bool,
}

/// 通用和牌分析：校验 → 枚举和牌形（带定缺上下文）→ 计分 → 取最优 → 组装结果。
///
/// `settings.strict_minimum_fan` 为真时，最优结果低于起和线返回
/// [`Error::BelowMinimumFan`]；`settings.allow_no_yaku` 为假且没有任何
/// `fan > 0` 的役种命中时返回 [`Error::NoYaku`]（日麻门禁；国标/川麻恒允许，
/// 由各自起和线负责）。
fn analyze_inner(
    args: &WinningHandArgs,
    variant: &Variant,
    engine: &dyn ScoringEngine,
    ctx: &ScoreContext,
    settings: AnalyzeSettings,
) -> Result<WinningHand, Error> {
    args.validate_with(variant)?;
    // 非日麻专属参数在参数校验之后拒绝，保持旧实现的错误优先级。
    if let Some(label) = settings.non_riichi_label {
        validate_non_riichi_args(args, label)?;
    }

    let (lack_suit, lack_suit_source, lack_suit_candidates) = if let Some(suit) = args.lack_suit {
        variant.validate_lack_suit(Some(suit))?;
        (Some(suit), Some(LackSuitSource::Explicit), Vec::new())
    } else if variant.supports_lack_suit {
        let choice = winning_lack_choice(&args.lack_hand())?;
        (choice.suit, choice.source, choice.candidates)
    } else {
        (None, None, Vec::new())
    };

    let hand = args.hand();
    let hand_ctx = HandContext { lack_suit };
    let shapes = winning_shapes(&hand, args.winning_tile, args.self_draw, variant, &hand_ctx)?;
    if shapes.is_empty() {
        return Err(Error::Unsupported("手牌不构成和牌形".to_owned()));
    }

    let analyses = analyze(shapes, engine, ctx)?;
    let best = analyses
        .into_iter()
        .next()
        .ok_or_else(|| Error::Unsupported("手牌不构成和牌形".to_owned()))?;
    let result = best
        .results
        .into_iter()
        .next()
        .ok_or_else(|| Error::Unsupported("手牌不构成和牌形".to_owned()))?;

    if settings.strict_minimum_fan {
        if let Some(minimum) = result.minimum_fan {
            if result.counted_fan < minimum {
                return Err(Error::BelowMinimumFan {
                    counted_fan: result.counted_fan,
                    minimum,
                });
            }
        }
    }

    // 无役判定看役种命中，而不是总番：青天井或宝牌可能让 fan > 0，但没有役仍然不能和。
    let has_yaku = result.patterns.iter().any(|hit| hit.fan > 0);
    if !has_yaku && !settings.allow_no_yaku {
        return Err(Error::NoYaku);
    }

    // 缺参不阻断分析：缺失的风按「不匹配」参与计算，这里只把缺失项与影响写进结果。
    let has_wind = best
        .shape
        .all_tiles()
        .iter()
        .any(|tile| tile.kind().is_wind());
    let limitations = wind_limitations(has_wind, args.seat_wind, args.round_wind);
    let inputs = WinningHandInputs {
        bonus_tiles: args.bonus_tiles,
        seat_wind: args.seat_wind,
        round_wind: args.round_wind,
        extra_patterns: args.extra_patterns,
        mcr_context: args.mcr_context,
        lack_suit,
        lack_suit_source,
        lack_suit_candidates,
    };

    Ok(WinningHand {
        engine: result.engine,
        has_limit: settings.detect_limit && result.patterns.iter().any(|hit| is_limit_id(hit.id)),
        shape: best.shape,
        patterns: result.patterns,
        fan: result.fan,
        counted_fan: result.counted_fan,
        minimum_fan: result.minimum_fan,
        minimum_fan_met: result.minimum_fan_met,
        minipoints: result.minipoints,
        points: result.points,
        flowers: hand.flowers().to_vec(),
        inputs,
        limitations,
    })
}
