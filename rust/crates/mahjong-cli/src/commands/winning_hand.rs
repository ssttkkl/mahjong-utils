use mahjong_core::{Error, Meld};
use mahjong_variants::{
    analyze_winning_hand_with_config, winning_hand_with_config, ConfigValue, ExtraPatterns,
    McrContext, RuleConfigPatch, WinningHandArgs,
};

use super::common;
use super::Output;
use crate::args::{parse_wind, Cli, ExtraYakuArgs, RuleOptionArgs, SuitArg, VariantName};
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
    after_kan: bool,
    robbing_kan: bool,
    last_tile: bool,
    last_copy: bool,
    lack_suit: Option<SuitArg>,
    extra: &ExtraYakuArgs,
    rules: &RuleOptionArgs,
    messages: &Messages,
) -> Result<Output, CliError> {
    // 先做命令与规则模式合法性检查，保持旧实现的错误优先级。
    common::resolve_command(cli, "winning-hand")?;
    // 再解析配置，由最终 `RuleConfig` 决定 `--lack-suit` 是否必填。
    let (mut config, mut echo) = common::resolve_rule_config(cli)?;
    let lack = common::resolve_lack(cli, &config, lack_suit, "winning-hand")?;
    let variant = config.variant().clone();
    let melds = common::parse_melds(melds)?;
    validate_flags(extra, &melds, self_draw)?;
    let tiles = common::parse_tile_list(tiles)?;
    let is_mcr = cli.variant == VariantName::Mcr;
    let is_sichuan = cli.variant == VariantName::Sichuan;
    // 国标局面番参数只在 `winning-hand --variant mcr` 可用，且不引入牌局状态。
    if (after_kan || robbing_kan || last_tile || last_copy) && !is_mcr {
        return Err(CliError::usage(
            "--after-kan/--robbing-kan/--last-tile/--last-copy 只在 `winning-hand --variant mcr` 下可用",
        ));
    }
    if after_kan && !self_draw {
        return Err(CliError::usage(
            "参数冲突：--after-kan 是杠上开花，需要 --self-draw",
        ));
    }
    if robbing_kan && self_draw {
        return Err(CliError::usage(
            "参数冲突：--robbing-kan 是抢杠和，是荣和，不能与 --self-draw 同时使用",
        ));
    }
    if is_mcr && bonus_tiles > 0 {
        return Err(CliError::usage(
            "国标不使用宝牌：--bonus-tiles 在 mcr 下不可用，花牌请直接写在 <tiles> 中，如 1f2f",
        ));
    }
    if is_mcr && extra_patterns(extra) != ExtraPatterns::default() {
        return Err(CliError::usage(
            "国标不支持日麻额外役种（--riichi 等开关在 mcr 下不可用）",
        ));
    }
    if is_sichuan && bonus_tiles > 0 {
        return Err(CliError::usage(
            "川麻不使用宝牌：--bonus-tiles 在 sichuan 下不可用",
        ));
    }
    if is_sichuan && (self_wind.is_some() || round_wind.is_some()) {
        return Err(CliError::usage(
            "川麻不使用风牌：--seat-wind / --round-wind 在 sichuan 下不可用",
        ));
    }
    if is_sichuan && extra_patterns(extra) != ExtraPatterns::default() {
        return Err(CliError::usage(
            "川麻不支持日麻额外役种（--riichi 等开关在 sichuan 下不可用）",
        ));
    }
    let winning_tile = match winning_tile {
        Some(text) => {
            let tile = common::parse_single_tile(text, &variant.catalog)?;
            if tile.kind().is_flower() {
                return Err(CliError::usage(
                    "和牌张不能是花牌：--winning-tile 请给非花牌，花牌写在 <tiles> 中",
                ));
            }
            tile
        }
        None => {
            let normalized =
                tiles.iter().filter(|tile| !tile.kind().is_flower()).count() + melds.len() * 3;
            if normalized % 3 == 1 {
                return Err(CliError::usage(
                    "13 张手牌必须用 --winning-tile 指定和牌张（14 张时才可缺省取最后一张非花牌）",
                ));
            }
            *tiles
                .iter()
                .rev()
                .find(|tile| !tile.kind().is_flower())
                .ok_or_else(|| CliError::usage("手牌中没有非花牌，无法确定和牌张"))?
        }
    };
    let seat = self_wind.map(parse_wind).transpose()?;
    let round = round_wind.map(parse_wind).transpose()?;

    // 显式单选项参数优先于配置文件：只在 flag 给出时作为覆盖应用。
    let flag_overrides = flag_overrides(rules);
    if !flag_overrides.is_empty() {
        config
            .apply(&RuleConfigPatch::overrides(&flag_overrides))
            .map_err(common::config_error)?;
        if let Some(echo) = &mut echo {
            echo.overrides
                .extend(flag_overrides.iter().map(|(key, _)| key.to_string()));
            echo.overrides.sort();
            echo.overrides.dedup();
            echo.id = config.id.clone();
        }
    }
    let options = if is_mcr || is_sichuan {
        Default::default()
    } else {
        config
            .riichi_config()
            .map_err(common::config_error)?
            .to_options()
    };

    let args = WinningHandArgs::new(&tiles, &melds, winning_tile, self_draw)
        .with_bonus_tiles(bonus_tiles)
        .with_winds(seat, round)
        .with_extra_patterns(extra_patterns(extra))
        .with_options(options)
        .with_mcr_context(McrContext {
            after_kan,
            robbing_kan,
            last_tile,
            last_copy,
        })
        .with_lack_suit(lack);
    // 国标/川麻走分析接口：低于起和仍以退出码 0 输出 `minimum_fan_met = false`。
    let result = (if is_mcr || is_sichuan {
        analyze_winning_hand_with_config(&args, &config)
    } else {
        winning_hand_with_config(&args, &config)
    })
    .map_err(|error| {
        // 否定性结论保留，但已知缺参时必须同时给出说明；错误分类与退出码不变。
        let negative = matches!(error, Error::NoYaku | Error::BelowMinimumFan { .. });
        let cli = CliError::from(error);
        if negative {
            cli.with_limitations(args.limitations())
        } else {
            cli
        }
    })?;

    Ok(Output {
        text: text::winning_hand(&result, &tiles, &melds, winning_tile, bonus_tiles, messages),
        data: json::winning_hand(&result),
        rule_config: echo.map(|echo| echo.to_json()),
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

/// 把显式给出的规则开关翻译成 `riichi.*` 覆盖；未给出的开关不产生覆盖。
fn flag_overrides(rules: &RuleOptionArgs) -> Vec<(&'static str, ConfigValue)> {
    let mut out: Vec<(&'static str, ConfigValue)> = Vec::new();
    let mut push = |key: &'static str, value: bool| {
        out.push((key, ConfigValue::Bool(value)));
    };
    if rules.unlimited_points {
        push("riichi.unlimited_points", true);
    }
    if rules.no_open_all_simples {
        push("riichi.allow_open_all_simples", false);
    }
    if rules.double_wind_pair_two_fu {
        push("riichi.double_wind_pair_four_fu", false);
    }
    if rules.round_up_mangan {
        push("riichi.round_up_mangan", true);
    }
    if rules.no_counted_limit {
        push("riichi.counted_limit", false);
    }
    if rules.no_multiple_limits {
        push("riichi.multiple_limits", false);
    }
    if rules.no_compound_limits {
        push("riichi.compound_limits", false);
    }
    if rules.allow_no_yaku {
        push("riichi.allow_no_yaku", true);
    }
    if rules.ron_winning_pung_concealed {
        push("riichi.ron_winning_pung_open", false);
    }
    out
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
