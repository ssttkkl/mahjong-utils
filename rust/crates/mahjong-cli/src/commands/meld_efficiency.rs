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
    // 先做命令与规则模式合法性检查，保持旧实现的错误优先级。
    common::resolve_command(cli, "meld-efficiency")?;
    // 再解析配置，由最终 `RuleConfig` 决定 `--lack-suit` 是否必填。
    let (config, echo) = common::resolve_rule_config(cli)?;
    let lack = common::resolve_lack(cli, &config, lack, "meld-efficiency")?;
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
