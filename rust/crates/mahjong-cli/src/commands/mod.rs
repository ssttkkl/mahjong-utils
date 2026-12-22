mod common;
mod hand_efficiency;
mod meld_efficiency;
mod rules;
mod score;
mod winning_hand;

use serde_json::Value;

use crate::args::{Cli, Command};
use crate::error::CliError;
use crate::render::messages::Messages;

/// 一条命令的输出：文本渲染与 JSON 数据共用同一份计算结果。
pub struct Output {
    pub text: String,
    pub data: Value,
    /// 提供规则配置参数时的 additive `rule_config` 回显。
    pub rule_config: Option<Value>,
}

pub fn run(cli: &Cli, messages: &Messages) -> Result<Output, CliError> {
    match &cli.command {
        Command::HandEfficiency {
            tiles,
            melds,
            lack_suit,
        } => hand_efficiency::run(cli, tiles, melds.as_deref(), *lack_suit, messages),
        Command::MeldEfficiency {
            tiles,
            chance_tile,
            no_chow,
            lack_suit,
        } => meld_efficiency::run(cli, tiles, chance_tile, *no_chow, *lack_suit, messages),
        Command::WinningHand {
            tiles,
            winning_tile,
            self_draw,
            discard_win: _,
            bonus_tiles,
            seat_wind,
            round_wind,
            melds,
            after_kan,
            robbing_kan,
            last_tile,
            last_copy,
            lack_suit,
            extra,
            rules,
        } => winning_hand::run(
            cli,
            tiles,
            winning_tile.as_deref(),
            *self_draw,
            *bonus_tiles,
            seat_wind.as_deref(),
            round_wind.as_deref(),
            melds.as_deref(),
            *after_kan,
            *robbing_kan,
            *last_tile,
            *last_copy,
            *lack_suit,
            extra,
            rules,
            messages,
        ),
        Command::Rules => rules::run(cli, messages),
        Command::Score {
            fan,
            minipoints,
            self_draw,
            discard_win: _,
            dealer,
            points,
        } => score::run(
            cli,
            *fan,
            *minipoints,
            *self_draw,
            *dealer,
            points,
            messages,
        ),
    }
}
