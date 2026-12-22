//! 规则实现：日麻、国标、川麻。

pub mod mcr;
pub mod riichi;
pub mod sichuan;
pub mod winning_hand;

pub use mcr::{McrContext, McrEngine};
pub use riichi::{
    is_limit_id, points_by_fan_minipoints, points_by_fan_minipoints_with, ExtraPatterns,
    PointOptions, RiichiEngine, WinningHandOptions, LIMIT_IDS,
};
pub use sichuan::{kong_payment, payment, KongKind, SichuanEngine, SichuanFans, SichuanRules};
pub use winning_hand::{winning_hand, WinningHand, WinningHandArgs, MAX_MELDS};
