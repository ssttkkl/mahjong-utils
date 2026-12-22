use mahjong_variants::{winning_hand, WinningHandArgs};

use super::common;
use super::Output;
use crate::args::{parse_wind, Cli};
use crate::error::CliError;
use crate::render::messages::Messages;
use crate::render::{json, text};

#[allow(clippy::too_many_arguments)]
pub fn run(
    cli: &Cli,
    tiles: &str,
    winning_tile: Option<&str>,
    self_draw: bool,
    bonus_tiles: u32,
    self_wind: Option<&str>,
    round_wind: Option<&str>,
    melds: Option<&str>,
    messages: &Messages,
) -> Result<Output, CliError> {
    let (variant, _) = common::resolve(cli, None, "winning-hand")?;
    let melds = common::parse_melds(melds)?;
    let tiles = common::parse_tile_list(tiles)?;
    let winning_tile = match winning_tile {
        Some(text) => common::parse_single_tile(text, &variant.catalog)?,
        None => {
            let normalized = tiles.len() + melds.len() * 3;
            if normalized % 3 == 1 {
                return Err(CliError::usage(
                    "13 张手牌必须用 --winning-tile 指定和牌张（14 张时才可缺省取最后一张）",
                ));
            }
            *tiles
                .last()
                .ok_or_else(|| CliError::usage("手牌为空，无法确定和牌张"))?
        }
    };
    let seat = self_wind.map(parse_wind).transpose()?;
    let round = round_wind.map(parse_wind).transpose()?;

    let args = WinningHandArgs::new(&tiles, &melds, winning_tile, self_draw)
        .with_bonus_tiles(bonus_tiles)
        .with_winds(seat, round);
    let result = winning_hand(&args)?;

    Ok(Output {
        text: text::winning_hand(&result, &tiles, &melds, winning_tile, bonus_tiles, messages),
        data: json::winning_hand(&result),
    })
}
