use mahjong_core::{Hand, HandContext, MeldEfficiencyOptions};
use mahjong_variants::meld_efficiency_with_config;

use super::common;
use super::Output;
use crate::args::{Cli, SuitArg};
use crate::error::CliError;
use crate::render::messages::Messages;
use crate::render::{json, text};

pub fn run(
    cli: &Cli,
    tiles: &str,
    chance_tile: &str,
    no_chow: bool,
    lack: Option<SuitArg>,
    messages: &Messages,
) -> Result<Output, CliError> {
    let (_, lack) = common::resolve(cli, lack, "meld-efficiency")?;
    let (config, echo) = common::resolve_rule_config(cli)?;
    let variant = config.variant().clone();
    let hand = Hand::parse(tiles, &variant.catalog)?;
    let chance = common::parse_single_tile(chance_tile, &variant.catalog)?;
    let ctx = HandContext { lack_suit: lack };
    let options = MeldEfficiencyOptions {
        allow_chow: !no_chow,
        ..MeldEfficiencyOptions::default()
    };
    let info = meld_efficiency_with_config(&hand, chance, &config, &ctx, &options)?;

    Ok(Output {
        text: text::meld_efficiency(&info, chance, messages),
        data: json::meld_efficiency(&info),
        rule_config: echo.map(|echo| echo.to_json()),
    })
}
