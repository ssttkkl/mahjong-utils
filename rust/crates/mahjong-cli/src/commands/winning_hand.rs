use mahjong_core::Meld;
use mahjong_variants::{winning_hand, ExtraPatterns, WinningHandArgs, WinningHandOptions};

use super::common;
use super::Output;
use crate::args::{parse_wind, Cli, ExtraYakuArgs, RuleOptionArgs};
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
    extra: &ExtraYakuArgs,
    rules: &RuleOptionArgs,
    messages: &Messages,
) -> Result<Output, CliError> {
    let (variant, _) = common::resolve(cli, None, "winning-hand")?;
    let melds = common::parse_melds(melds)?;
    validate_flags(extra, &melds, self_draw)?;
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
        .with_winds(seat, round)
        .with_extra_patterns(extra_patterns(extra))
        .with_options(options(rules));
    let result = winning_hand(&args)?;

    Ok(Output {
        text: text::winning_hand(&result, &tiles, &melds, winning_tile, bonus_tiles, messages),
        data: json::winning_hand(&result),
    })
}

fn extra_patterns(extra: &ExtraYakuArgs) -> ExtraPatterns {
    ExtraPatterns {
        ready: extra.riichi,
        one_shot: extra.ippatsu,
        after_quad: extra.rinshan,
        robbing_quad: extra.chankan,
        last_draw: extra.haitei,
        last_discard: extra.houtei,
        wready: extra.double_riichi,
        heavenly_hand: extra.tenhou,
        earthly_hand: extra.chiihou,
    }
}

fn options(rules: &RuleOptionArgs) -> WinningHandOptions {
    WinningHandOptions {
        unlimited_points: rules.unlimited_points,
        allow_open_all_simples: !rules.no_open_all_simples,
        double_wind_pair_four_fu: !rules.double_wind_pair_two_fu,
        round_up_mangan: rules.round_up_mangan,
        counted_limit: !rules.no_counted_limit,
        multiple_limits: !rules.no_multiple_limits,
        compound_limits: !rules.no_compound_limits,
        allow_no_yaku: rules.allow_no_yaku,
    }
}

fn validate_flags(extra: &ExtraYakuArgs, melds: &[Meld], self_draw: bool) -> Result<(), CliError> {
    if extra.riichi && extra.double_riichi {
        return Err(CliError::usage(
            "参数冲突：--riichi 与 --double-riichi 不能同时使用",
        ));
    }
    if extra.tenhou && extra.chiihou {
        return Err(CliError::usage(
            "参数冲突：--tenhou 与 --chiihou 不能同时使用",
        ));
    }
    if (extra.tenhou || extra.chiihou)
        && (extra.riichi
            || extra.double_riichi
            || extra.ippatsu
            || extra.rinshan
            || extra.chankan
            || extra.haitei
            || extra.houtei)
    {
        return Err(CliError::usage(
            "参数冲突：--tenhou/--chiihou 不能与立直、一发、岭上、抢杠、海底、河底同时使用",
        ));
    }
    if extra.ippatsu && !(extra.riichi || extra.double_riichi) {
        return Err(CliError::usage(
            "参数冲突：--ippatsu 需要同时给出 --riichi 或 --double-riichi",
        ));
    }
    if extra.rinshan && extra.chankan {
        return Err(CliError::usage(
            "参数冲突：--rinshan 与 --chankan 不能同时使用",
        ));
    }
    if extra.haitei && extra.houtei {
        return Err(CliError::usage(
            "参数冲突：--haitei 与 --houtei 不能同时使用",
        ));
    }
    if !self_draw && (extra.rinshan || extra.haitei || extra.tenhou || extra.chiihou) {
        return Err(CliError::usage(
            "参数冲突：--rinshan/--haitei/--tenhou/--chiihou 需要 --self-draw",
        ));
    }
    if self_draw && (extra.chankan || extra.houtei) {
        return Err(CliError::usage(
            "参数冲突：--chankan/--houtei 是荣和，不能与 --self-draw 同时使用",
        ));
    }
    if melds.iter().any(|meld| !meld.is_concealed()) && (extra.riichi || extra.double_riichi) {
        return Err(CliError::usage(
            "参数冲突：有明副露时不能声明 --riichi 或 --double-riichi",
        ));
    }
    Ok(())
}
