//! 规则无关的麻将核心。
//!
//! 分层：牌张身份（[`tile`]）→ 牌集（[`catalog`]）→ 结构（[`meld`]、[`hand`]）
//! → 规则（[`variant`]）→ 形状算法（[`efficiency`](mod@efficiency)）。

pub mod catalog;
pub mod decompose;
pub mod efficiency;
pub mod error;
pub mod hand;
pub mod meld;
pub mod meld_efficiency;
pub mod score;
pub mod tile;
pub mod variant;
pub mod view;

pub use catalog::{Catalog, CatalogBuilder};
pub use decompose::{
    winning_shapes, Decomposition, KnittedStraight, MeldSlot, MeldSlotKind, MeldSource, Wait,
    WinningShape,
};
pub use efficiency::{
    hand_efficiency, hand_efficiency_with_options, no_pair_distance, no_pair_distance_with_options,
    regular_distance, regular_distance_with_options, seven_pairs_distance,
    seven_pairs_distance_with_options, thirteen_orphans_distance,
    thirteen_orphans_distance_with_options, EfficiencyInfo, EfficiencyOptions, HandContext,
    Improvement, PartialSet, PartialSetKind, TileToDistance,
};
pub use error::Error;
pub use hand::Hand;
pub use meld::{Meld, MeldKind};
pub use meld_efficiency::{meld_efficiency, MeldEfficiency, MeldEfficiencyOptions};
pub use score::{analyze, Analysis, PatternHit, Points, ScoreContext, ScoreResult, ScoringEngine};
pub use tile::{parse_tiles, tiles_to_string, Suit, Tile, TileKind};
pub use variant::{Form, Variant};
