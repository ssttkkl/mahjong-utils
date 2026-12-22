//! 规则实现：日麻、国标、川麻与统一规则配置。

pub mod config;
pub mod mcr;
pub mod riichi;
pub mod sichuan;
pub mod winning_hand;

pub use config::{
    engine_available_for_analysis, ConfigError, ConfigErrorKind, ConfigValue, EngineConfig,
    OptionKind, RuleConfig, RuleConfigPatch, RuleOptionSpec, MCR_SPECS, PRESET_NAMES, RIICHI_SPECS,
    SICHUAN_SPECS,
};
pub use mcr::{McrConfig, McrContext, McrEngine};
pub use riichi::{
    is_limit_id, points_by_fan_minipoints, points_by_fan_minipoints_with, ExtraPatterns,
    PointOptions, RiichiConfig, RiichiEngine, WinningHandOptions, LIMIT_IDS,
};
pub use sichuan::{
    kong_payment, kong_payment_with, payment, KongKind, SichuanConfig, SichuanEngine, SichuanFans,
    SichuanKongRules, SichuanRules,
};
pub use winning_hand::{winning_hand, WinningHand, WinningHandArgs, MAX_MELDS};
