//! 规则实现：日麻、国标、川麻与统一规则配置。

pub mod config;
pub mod lack_suit;
pub mod mcr;
pub mod riichi;
pub mod sichuan;
pub mod winning_hand;

pub use config::{
    engine_available_for_analysis, hand_efficiency_with_config, meld_efficiency_with_config,
    ConfigError, ConfigErrorKind, ConfigValue, EngineConfig, OptionKind, RuleConfig,
    RuleConfigPatch, RuleOptionSpec, MCR_SPECS, PRESET_NAMES, RIICHI_SPECS, SICHUAN_SPECS,
};
pub use lack_suit::{
    hand_efficiency_with_lack_enumeration, meld_efficiency_with_lack_enumeration,
    winning_lack_choice, LackSuitChoice, LackSuitSource,
};
pub use mcr::{FanSpec, McrConfig, McrContext, McrEngine, FAN_TABLE};
pub use riichi::{
    is_limit_id, points_by_fan_minipoints, points_by_fan_minipoints_with,
    points_by_fan_minipoints_with_limit, ExtraPatterns, PointOptions, RiichiConfig, RiichiEngine,
    WinningHandOptions, LIMIT_IDS,
};
pub use sichuan::{
    kong_payment, kong_payment_with, payment, KongKind, SichuanConfig, SichuanEngine, SichuanFans,
    SichuanKongRules, SichuanRules,
};
pub use winning_hand::{
    analyze_winning_hand_with_config, analyze_winning_hand_with_variant, winning_hand,
    winning_hand_with_config, winning_hand_with_variant, AnalysisLimitation, UnresolvedInput,
    WinningHand, WinningHandArgs, WinningHandInputs, MAX_BONUS_TILES, MAX_MELDS,
};
