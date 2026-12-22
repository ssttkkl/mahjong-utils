use mahjong_variants::points_by_fan_minipoints;

use super::common;
use super::Output;
use crate::args::Cli;
use crate::error::CliError;
use crate::render::messages::Messages;
use crate::render::{json, text};

pub fn run(
    cli: &Cli,
    fan: u16,
    minipoints: u8,
    self_draw: bool,
    dealer: bool,
    messages: &Messages,
) -> Result<Output, CliError> {
    let _ = common::resolve(cli, None, "score")?;
    let points = points_by_fan_minipoints(fan, minipoints)?;

    Ok(Output {
        text: text::score(fan, minipoints, &points, self_draw, dealer, messages),
        data: serde_json::json!({
            "fan": fan,
            "minipoints": minipoints,
            "points": json::points(&points),
        }),
    })
}
