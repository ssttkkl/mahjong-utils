use mahjong_core::{parse_tiles, Catalog, Meld, Suit, Tile, Variant};

use crate::args::{Cli, SuitArg, VariantName};
use crate::error::CliError;

/// 解析命令的规则模式与定缺约束。
///
/// - `winning-hand` / `score` 只支持日麻；
/// - 川麻必须给出 `--lack-suit`；
/// - 其他模式给出 `--lack-suit` 一律拒绝。
pub fn resolve(
    cli: &Cli,
    lack: Option<SuitArg>,
    command: &'static str,
) -> Result<(Variant, Option<Suit>), CliError> {
    if command == "winning-hand" || command == "score" {
        if cli.variant != VariantName::Riichi {
            return Err(CliError::usage(format!(
                "命令 `{command}` 不支持规则模式 `{}`，目前只支持 `riichi`",
                cli.variant.name()
            )));
        }
        return Ok((Variant::riichi(), None));
    }

    let lack = match cli.variant {
        VariantName::Sichuan => {
            let suit = lack
                .ok_or_else(|| CliError::usage("川麻模式必须用 --lack-suit m|p|s 指定定缺花色"))?;
            Some(suit.suit())
        }
        _ => {
            if lack.is_some() {
                return Err(CliError::usage("--lack-suit 只在 --variant sichuan 下可用"));
            }
            None
        }
    };

    let variant = cli.variant.variant();
    variant.validate_lack_suit(lack)?;
    Ok((variant, lack))
}

/// 解析逗号分隔的副露文本；空串视为无副露。
pub fn parse_melds(text: Option<&str>) -> Result<Vec<Meld>, CliError> {
    let Some(text) = text else {
        return Ok(Vec::new());
    };
    if text.trim().is_empty() {
        return Ok(Vec::new());
    }
    text.split(',')
        .map(|part| Meld::parse_with_concealed_kong(part.trim(), false).map_err(CliError::from))
        .collect()
}

/// 解析一组牌张。
pub fn parse_tile_list(text: &str) -> Result<Vec<Tile>, CliError> {
    let tiles = parse_tiles(text).map_err(CliError::from)?;
    if tiles.is_empty() {
        return Err(CliError::usage("牌张不能为空"));
    }
    Ok(tiles)
}

/// 解析恰好一张牌，并确认它在当前牌集中。
pub fn parse_single_tile(text: &str, catalog: &Catalog) -> Result<Tile, CliError> {
    let tiles = parse_tiles(text).map_err(CliError::from)?;
    if tiles.len() != 1 {
        return Err(CliError::usage(format!(
            "`{text}` 必须是恰好一张牌，例如 `2z`"
        )));
    }
    let tile = tiles[0];
    if !catalog.contains(tile) {
        return Err(CliError::usage(format!("牌张 `{tile}` 不在当前规则牌集中")));
    }
    Ok(tile)
}
