use mahjong_variants::{
    points_by_fan_minipoints_with, points_by_fan_minipoints_with_limit, ConfigValue,
    RuleConfigPatch,
};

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
    let (mut config, mut echo) = common::resolve_rule_config(cli)?;
    // score 只接受日麻配置；显式计值开关优先于配置文件。
    let mut flag_overrides: Vec<(&'static str, ConfigValue)> = Vec::new();
    if flags.round_up_mangan {
        flag_overrides.push(("riichi.round_up_mangan", ConfigValue::Bool(true)));
    }
    if flags.no_counted_limit {
        flag_overrides.push(("riichi.counted_limit", ConfigValue::Bool(false)));
    }
    if flags.unlimited_points {
        flag_overrides.push(("riichi.unlimited_points", ConfigValue::Bool(true)));
    }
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
    let point_options = config
        .riichi_config()
        .map_err(common::config_error)?
        .to_options()
        .point_options();
    // `--true-yakuman` 只影响本次查询：声明真实役满，番数不足 13 时由库返回 InvalidHan（退出码 2）。
    let points = if flags.true_yakuman {
        points_by_fan_minipoints_with_limit(fan, minipoints, point_options, true)?
    } else {
        points_by_fan_minipoints_with(fan, minipoints, point_options)?
    };

    Ok(Output {
        text: text::score(fan, minipoints, &points, self_draw, dealer, messages),
        data: serde_json::json!({
            "fan": fan,
            "minipoints": minipoints,
            "points": json::points(&points),
        }),
        rule_config: echo.map(|echo| echo.to_json()),
    })
}
