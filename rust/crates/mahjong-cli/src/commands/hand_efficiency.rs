use mahjong_core::{Hand, HandContext};
use mahjong_variants::hand_efficiency_with_config;

use super::common;
use super::Output;
use crate::args::{Cli, SuitArg};
use crate::error::CliError;
use crate::render::messages::Messages;
use crate::render::{json, text};

pub fn run(
    cli: &Cli,
    tiles: &str,
    melds: Option<&str>,
    lack: Option<SuitArg>,
    messages: &Messages,
) -> Result<Output, CliError> {
    let (_, lack) = common::resolve(cli, lack, "hand-efficiency")?;
    let (config, echo) = common::resolve_rule_config(cli)?;
    let variant = config.variant().clone();
    let melds = common::parse_melds(melds)?;
    let hand = Hand::parse(tiles, &variant.catalog)?.with_melds(melds);
    let ctx = HandContext { lack_suit: lack };
    let info = hand_efficiency_with_config(&hand, &config, &ctx)?;

    Ok(Output {
        text: text::hand_efficiency(&info, &hand, &variant, &ctx, messages)?,
        data: json::efficiency_info(&info),
        rule_config: echo.map(|echo| echo.to_json()),
    })
}
