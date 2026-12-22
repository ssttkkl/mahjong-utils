use mahjong_core::{hand_efficiency, Hand, HandContext};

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
    let (variant, lack) = common::resolve(cli, lack, "hand-efficiency")?;
    let melds = common::parse_melds(melds)?;
    let hand = Hand::parse(tiles, &variant.catalog)?.with_melds(melds);
    let ctx = HandContext { lack_suit: lack };
    let info = hand_efficiency(&hand, &variant, &ctx)?;

    Ok(Output {
        text: text::hand_efficiency(&info, &hand, &variant, &ctx, messages)?,
        data: json::efficiency_info(&info),
    })
}
