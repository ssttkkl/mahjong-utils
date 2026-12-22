# Proposal: hand-analysis-completion

## Why

三种规则目前已经覆盖手牌向听、和牌分解和大部分计分，但手牌域仍有几处“能算一部分、入口不完整”的缺口：

- 日麻对碰荣和时，和牌张完成的那副刻子固定按明刻处理，无法按规则配置改回暗刻；`score` 也无法区分真实役满与累计役满。
- 国标 81 番种已完整，但 CLI 没有暴露 `McrContext`，杠上开花、抢杠和、海底捞月/妙手回春、和绝张只能从库内传入。
- 川麻已有 11 个番型和 `SichuanEngine`，但没有高层 `WinningHand` 入口，CLI `winning-hand` 不支持川麻；`structural.requires_lack_suit = false` 在 CLI 上被忽略。
- 主规格里 `mcr-config` 和 `cli` 仍保留“MCR 未接线”的旧条款，`sichuan-config` 写着不存在的高层入口。

本 change 只补手牌判定、算番、算分相关能力。不实现宝牌指示牌解析、牌局流程、血战结算或比赛编排。

## What Changes

- **日麻**：
  - 新增 `riichi.ron_winning_pung_open`（Bool，默认 `true`）。
  - `true` 时，对碰荣和完成的那副刻子按明刻计符且不计入暗刻；`false` 时按暗刻计符并计入暗刻。
  - 新增带 `has_limit` 的点数查询入口；CLI `score` 增加 `--true-yakuman`，真实役满不再被 `counted_limit=false` 降档。
- **国标**：
  - CLI `winning-hand --variant mcr` 新增 `--after-kan`、`--robbing-kan`、`--last-tile`、`--last-copy`，映射到 `McrContext`。
  - 不修改 81 番种表或选番算法。
  - 清理 `mcr-config` 与 `cli` 中过期的“未接线”条款。
- **川麻**：
  - `winning_hand_with_variant` / `winning_hand_with_config` 支持 `sichuan`，返回番型、总番与封顶结果，`minipoints` / `points` 为空。
  - CLI `winning-hand --variant sichuan` 支持 `--lack-suit`；`structural.requires_lack_suit = false` 时不再强制要求定缺。
  - 新增 `sichuan-scoring` 主规格，固定当前 11 个番型、根、自摸、封顶和互斥关系。
  - 只扩展手牌域，不新增血战/血流、花猪、查大叫、退税、呼叫转移或支付矩阵。
- **规格债**：
  - `mcr-config` 删除“未实现选项不伪造结果”的过期 requirement。
  - `cli` 更新 MCR `rules` 的 `engine_available` / `available` 和川麻 `winning-hand` 支持矩阵。
  - `sichuan-config` 更新高层入口与定缺配置语义。

## Capabilities

### New Capabilities

- `sichuan-scoring`：川麻 11 个番型、根、自摸、封顶、互斥与高层和牌结果。

### Modified Capabilities

- `riichi-config`：新增 `riichi.ron_winning_pung_open`。
- `hora-scoring`：荣和完成刻子明暗可配置；真实役满查询入口。
- `mcr-config`：删除过期“未实现选项”要求。
- `cli`：MCR 局面番参数、川麻 `winning-hand`、`rules` 可用性同步。
- `sichuan-config`：高层入口和定缺覆盖真正生效。

## Impact

- 受影响 crate：`mahjong-core`（`WinningShape` 明暗刻查询的可配置变体）、`mahjong-variants`（日麻选项、川麻高层入口）、`mahjong-cli`（参数、输出、错误）。
- 公开 API：
  - `WinningHandOptions` / `RiichiConfig` 增加 `ron_winning_pung_open`。
  - `WinningShape` 增加带参数的明暗刻查询；旧方法保留并等价于默认 `true`。
  - `WinningHandArgs` 增加 `lack_suit`；旧构造方式默认 `None`。
  - 新增 `points_by_fan_minipoints_with_limit`。
  - `mahjong_core::Error` 增加 `LackSuitRequired`（增量变体；`Error` 未标记 `#[non_exhaustive]`，
    下游穷尽匹配需补分支）。
- CLI：新增参数为增量；旧命令、旧 JSON 字段、退出码保持。
- 兼容性：默认值保持现有行为；川麻新增入口不改变现有 `SichuanEngine` 的番值。

## Non-Goals

- 不解析宝牌指示牌、里宝牌、赤宝牌、杠宝牌；调用方继续用 `bonus_tiles` 传入总数。
- 不实现立直宣言、振听、流局、包牌、多家和、庄家轮转或任何牌局状态机。
- 不实现川麻血战/血流结算、花猪、查大叫、退税、呼叫转移、支付矩阵。
- 不扩展川麻 11 个番型之外的番种；若需要更宽口径，另开 `sichuan-fan-matrix`。
- 不改变国标 81 番种表、选番算法或默认番值。

## Verification

- `cargo test --workspace`
- `cargo fmt --all --check`
- `cargo clippy --all-targets -- -D warnings`
- `openspec validate --all --strict`
- `openspec doctor`
- `git diff --check`
- 日麻：默认 `true` 与旧行为逐项对拍；`false` 时符数与暗刻数同时改变。
- 国标：四个 CLI 局面参数各自命中对应番种，关闭时不影响默认结果。
- 川麻：11 个番型各至少一个牌例；高层入口与 `SichuanEngine` 数值一致；`requires_lack_suit=false` 时 CLI 不要求 `--lack-suit`。
