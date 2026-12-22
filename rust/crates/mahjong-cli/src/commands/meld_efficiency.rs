use mahjong_core::{Hand, MeldEfficiencyOptions};
use mahjong_variants::meld_efficiency_with_lack_enumeration;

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
    let options = MeldEfficiencyOptions {
        allow_chow: !no_chow,
        ..MeldEfficiencyOptions::default()
    };
    let (info, choice) =
        meld_efficiency_with_lack_enumeration(&hand, chance, &config, &options, lack)?;

    Ok(Output {
        text: text::meld_efficiency(&info, chance, &choice, messages),
        data: json::with_lack_suit(json::meld_efficiency(&info), &choice),
        rule_config: echo.map(|echo| echo.to_json()),
    })
}
