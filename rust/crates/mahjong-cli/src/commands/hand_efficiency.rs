use mahjong_core::{Hand, HandContext};
use mahjong_variants::hand_efficiency_with_lack_enumeration;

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
    // 先做命令与规则模式合法性检查，保持旧实现的错误优先级。
    common::resolve_command(cli, "hand-efficiency")?;
    // 再解析配置，由最终 `RuleConfig` 决定 `--lack-suit` 是否必填。
    let (config, echo) = common::resolve_rule_config(cli)?;
    let lack = common::resolve_lack(cli, &config, lack, "hand-efficiency")?;
    let variant = config.variant().clone();
    let melds = common::parse_melds(melds)?;
    let hand = Hand::parse(tiles, &variant.catalog)?.with_melds(melds);
    let (info, choice) = hand_efficiency_with_lack_enumeration(&hand, &config, lack)?;
    let ctx = HandContext {
        lack_suit: choice.suit,
    };

    Ok(Output {
        text: text::hand_efficiency(&info, &hand, &variant, &ctx, &choice, messages)?,
        data: json::with_lack_suit(json::efficiency_info(&info), &choice),
        rule_config: echo.map(|echo| echo.to_json()),
    })
}
