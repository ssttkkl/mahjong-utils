use mahjong_core::{meld_efficiency, Hand, HandContext, MeldEfficiencyOptions};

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
    let (variant, lack) = common::resolve(cli, lack, "meld-efficiency")?;
    let hand = Hand::parse(tiles, &variant.catalog)?;
    let chance = common::parse_single_tile(chance_tile, &variant.catalog)?;
    let ctx = HandContext { lack_suit: lack };
    let options = MeldEfficiencyOptions {
        allow_chow: !no_chow,
        ..MeldEfficiencyOptions::default()
    };
    let info = meld_efficiency(&hand, chance, &variant, &ctx, &options)?;

    Ok(Output {
        text: text::meld_efficiency(&info, chance, messages),
        data: json::meld_efficiency(&info),
    })
}
