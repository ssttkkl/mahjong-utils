use mahjong_variants::{points_by_fan_minipoints_with, PointOptions};

use super::common;
use super::Output;
use crate::args::{Cli, ScorePointArgs};
use crate::error::CliError;
use crate::render::messages::Messages;
use crate::render::{json, text};

#[allow(clippy::too_many_arguments)]
pub fn run(
    cli: &Cli,
    fan: u16,
    minipoints: u8,
    self_draw: bool,
    dealer: bool,
    flags: &ScorePointArgs,
    messages: &Messages,
) -> Result<Output, CliError> {
    let _ = common::resolve(cli, None, "score")?;
    let options = PointOptions {
        unlimited_points: flags.unlimited_points,
        round_up_mangan: flags.round_up_mangan,
        counted_limit: !flags.no_counted_limit,
    };
    let points = points_by_fan_minipoints_with(fan, minipoints, options)?;

    Ok(Output {
        text: text::score(fan, minipoints, &points, self_draw, dealer, messages),
        data: serde_json::json!({
            "fan": fan,
            "minipoints": minipoints,
            "points": json::points(&points),
        }),
    })
}
