use clap::{Args, Parser, Subcommand, ValueEnum};
use mahjong_core::{Suit, TileKind, Variant};

use crate::error::CliError;

/// 麻将计算命令行：向听、副露机会、和牌与番符点数。
#[derive(Parser, Debug)]
#[command(
    name = "mahjong",
    version,
    about = "麻将计算命令行：向听、副露机会、和牌与番符点数"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,

    /// 规则模式
    #[arg(
        long,
        global = true,
        value_enum,
        ignore_case = true,
        default_value = "riichi"
    )]
    pub variant: VariantName,

    /// 输出语言
    #[arg(long, global = true, value_enum)]
    pub lang: Option<Lang>,

    /// 输出单个 JSON 对象
    #[arg(long, global = true)]
    pub json: bool,

    /// 规则配置预设（riichi-standard / sichuan-chengdu / mcr-official）
    #[arg(long, global = true, value_name = "PRESET")]
    pub rule_preset: Option<String>,

    /// 规则配置 JSON 文件（version 1，含 preset 与 overrides）
    #[arg(long, global = true, value_name = "PATH")]
    pub rules: Option<String>,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// 向听分析（手牌效率）
    #[command(name = "hand-efficiency", alias = "shanten")]
    HandEfficiency {
        /// 手牌，如 123m456p789s1122z
        tiles: String,
        /// 副露，逗号分隔，如 123m,111z
        #[arg(long = "melds", value_name = "MELDS")]
        melds: Option<String>,
        /// 川麻定缺花色
        #[arg(long = "lack-suit", value_enum, value_name = "SUIT")]
        lack_suit: Option<SuitArg>,
    },
    /// 副露后的手牌效率
    #[command(name = "meld-efficiency")]
    MeldEfficiency {
        /// 手牌，如 8999m
        tiles: String,
        /// 别人打出的机会牌
        #[arg(value_name = "CHANCE_TILE")]
        chance_tile: String,
        /// 禁止吃
        #[arg(long = "no-chow")]
        no_chow: bool,
        /// 川麻定缺花色
        #[arg(long = "lack-suit", value_enum, value_name = "SUIT")]
        lack_suit: Option<SuitArg>,
    },
    /// 和牌分析（日麻/国标/川麻）
    #[command(name = "winning-hand")]
    WinningHand {
        /// 手牌，如 123m456p789s1122z（国标可带花牌，如 1f2f）
        tiles: String,
        /// 和牌张；14 张时缺省取最后一张非花牌
        #[arg(long = "winning-tile", value_name = "TILE")]
        winning_tile: Option<String>,
        /// 自摸
        #[arg(long = "self-draw", alias = "tsumo", conflicts_with = "discard_win")]
        self_draw: bool,
        /// 荣和（缺省行为，显式指定用于兼容）
        #[arg(long = "discard-win", alias = "ron", conflicts_with = "self_draw")]
        discard_win: bool,
        /// 宝牌数
        #[arg(long = "bonus-tiles", alias = "dora", default_value_t = 0)]
        bonus_tiles: u32,
        /// 自风：E/S/W/N 或 1z..4z
        #[arg(long = "seat-wind", value_name = "WIND")]
        seat_wind: Option<String>,
        /// 场风：E/S/W/N 或 1z..4z
        #[arg(long = "round-wind", value_name = "WIND")]
        round_wind: Option<String>,
        /// 副露，逗号分隔
        #[arg(long = "melds", value_name = "MELDS")]
        melds: Option<String>,
        /// 杠上开花（仅 --variant mcr，要求 --self-draw）
        #[arg(long = "after-kan")]
        after_kan: bool,
        /// 抢杠和（仅 --variant mcr，要求荣和）
        #[arg(long = "robbing-kan")]
        robbing_kan: bool,
        /// 妙手回春（自摸）/ 海底捞月（荣和）（仅 --variant mcr）
        #[arg(long = "last-tile")]
        last_tile: bool,
        /// 和绝张（仅 --variant mcr）
        #[arg(long = "last-copy")]
        last_copy: bool,
        /// 川麻定缺花色
        #[arg(long = "lack-suit", value_enum, value_name = "SUIT")]
        lack_suit: Option<SuitArg>,
        /// 额外役种
        #[command(flatten)]
        extra: ExtraYakuArgs,
        /// 规则选项
        #[command(flatten)]
        rules: RuleOptionArgs,
    },
    /// 规则配置：预设列表与选项 schema
    #[command(name = "rules")]
    Rules,
    /// 番符点数（日麻）
    #[command(name = "score")]
    Score {
        /// 番数
        fan: u16,
        /// 符数
        minipoints: u8,
        /// 自摸
        #[arg(long = "self-draw", alias = "tsumo", conflicts_with = "discard_win")]
        self_draw: bool,
        /// 荣和（缺省行为，显式指定用于兼容）
        #[arg(long = "discard-win", alias = "ron", conflicts_with = "self_draw")]
        discard_win: bool,
        /// 只输出庄家档位
        #[arg(long)]
        dealer: bool,
        /// 计值选项
        #[command(flatten)]
        points: ScorePointArgs,
    },
}

/// `winning-hand` 的额外役开关，映射到库的 `ExtraPatterns`。
#[derive(Args, Debug, Default)]
pub struct ExtraYakuArgs {
    /// 立直
    #[arg(long = "riichi")]
    pub riichi: bool,
    /// 两立直
    #[arg(long = "double-riichi")]
    pub double_riichi: bool,
    /// 一发
    #[arg(long = "ippatsu")]
    pub ippatsu: bool,
    /// 岭上自摸
    #[arg(long = "rinshan")]
    pub rinshan: bool,
    /// 抢杠
    #[arg(long = "chankan")]
    pub chankan: bool,
    /// 海底捞月
    #[arg(long = "haitei")]
    pub haitei: bool,
    /// 河底捞鱼
    #[arg(long = "houtei")]
    pub houtei: bool,
    /// 天和
    #[arg(long = "tenhou")]
    pub tenhou: bool,
    /// 地和
    #[arg(long = "chiihou")]
    pub chiihou: bool,
}

/// `winning-hand` 的规则选项，映射到库的 `WinningHandOptions`。
#[derive(Args, Debug, Default)]
pub struct RuleOptionArgs {
    /// 关闭食断
    #[arg(long = "no-open-all-simples", alias = "no-kuitan")]
    pub no_open_all_simples: bool,
    /// 连风雀头记 2 符（缺省记 4 符）
    #[arg(long = "double-wind-pair-two-fu")]
    pub double_wind_pair_two_fu: bool,
    /// 启用切上满贯
    #[arg(long = "round-up-mangan")]
    pub round_up_mangan: bool,
    /// 关闭累计役满
    #[arg(long = "no-counted-limit")]
    pub no_counted_limit: bool,
    /// 关闭多倍役满
    #[arg(long = "no-multiple-limits")]
    pub no_multiple_limits: bool,
    /// 关闭复合役满
    #[arg(long = "no-compound-limits")]
    pub no_compound_limits: bool,
    /// 青天井：点数不封顶
    #[arg(long = "unlimited-points")]
    pub unlimited_points: bool,
    /// 允许无役和牌
    #[arg(long = "allow-no-yaku")]
    pub allow_no_yaku: bool,
    /// 荣和双碰完成的刻子按暗刻计符并计入暗刻（默认按明刻）
    #[arg(long = "ron-winning-pung-concealed")]
    pub ron_winning_pung_concealed: bool,
}

/// `score` 的计值选项，映射到库的 `PointOptions`。
#[derive(Args, Debug, Default)]
pub struct ScorePointArgs {
    /// 启用切上满贯
    #[arg(long = "round-up-mangan")]
    pub round_up_mangan: bool,
    /// 关闭累计役满
    #[arg(long = "no-counted-limit")]
    pub no_counted_limit: bool,
    /// 青天井：点数不封顶
    #[arg(long = "unlimited-points")]
    pub unlimited_points: bool,
    /// 声明本次查询为真实役满（番数须 >= 13，忽略累计役满开关）
    #[arg(long = "true-yakuman")]
    pub true_yakuman: bool,
}

impl Command {
    pub fn name(&self) -> &'static str {
        match self {
            Command::HandEfficiency { .. } => "hand-efficiency",
            Command::MeldEfficiency { .. } => "meld-efficiency",
            Command::WinningHand { .. } => "winning-hand",
            Command::Rules => "rules",
            Command::Score { .. } => "score",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum VariantName {
    Riichi,
    Sichuan,
    Mcr,
}

impl VariantName {
    pub fn name(self) -> &'static str {
        match self {
            VariantName::Riichi => "riichi",
            VariantName::Sichuan => "sichuan",
            VariantName::Mcr => "mcr",
        }
    }

    pub fn variant(self) -> Variant {
        Variant::by_name(self.name()).expect("VariantName 与 Variant::by_name 必须同步")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum SuitArg {
    #[value(name = "m")]
    Characters,
    #[value(name = "p")]
    Dots,
    #[value(name = "s")]
    Bamboo,
}

impl SuitArg {
    pub fn suit(self) -> Suit {
        match self {
            SuitArg::Characters => Suit::Characters,
            SuitArg::Dots => Suit::Dots,
            SuitArg::Bamboo => Suit::Bamboo,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Lang {
    Zh,
    En,
    Ja,
}

/// 解析风牌：`E/S/W/N`、`EAST/...` 或 `1z..4z`。
pub fn parse_wind(text: &str) -> Result<TileKind, CliError> {
    if let Ok(kind) = TileKind::parse(text) {
        if matches!(kind.rank(), 1..=4) && kind.suit() == Suit::Honor {
            return Ok(kind);
        }
    }
    let kind = match text.to_ascii_uppercase().as_str() {
        "E" | "EAST" => 1,
        "S" | "SOUTH" => 2,
        "W" | "WEST" => 3,
        "N" | "NORTH" => 4,
        _ => {
            return Err(CliError::usage(format!(
                "无法识别风牌 `{text}`，可用 E/S/W/N 或 1z..4z"
            )))
        }
    };
    TileKind::from_parts(Suit::Honor, kind)
        .ok_or_else(|| CliError::usage(format!("无法识别风牌 `{text}`")))
}
