# Design: hand-analysis-completion

## 1. Context

本 change 只处理手牌域：

- 和牌形分解、役种/番种判定、符数、番数、点数查询。
- 不引入牌局状态机、牌山、摸打、结算或比赛流程。
- 宝牌只保留 `bonus_tiles: u32` 总数；不建模指示牌、里宝、赤宝或杠宝的自动换算。

当前基线：374 个测试通过，工作树干净，`configurable-rule-differences` 与 `mcr-complete-support` 已归档。

## 2. Goals / Non-Goals

**Goals**

- 日麻对碰荣和完成刻子的明暗可配置，且符数与暗刻数使用同一口径。
- `score` 可以显式声明真实役满，避免被累计役满开关降档。
- 国标 CLI 可以传入四种局面番上下文，不要求牌局状态。
- 川麻有与日麻/国标同层的高层和牌入口和 CLI，11 个番型有主规格与完整手牌测试。
- 清理主规格中与当前实现不一致的过期条款。

**Non-Goals**

- 不实现宝牌指示牌、里宝、赤宝、杠宝解析。
- 不实现立直/振听/流局/包牌/多家和/庄家轮转。
- 不实现川麻血战/血流、花猪、查大叫、退税、呼叫转移、支付矩阵。
- 不新增川麻番型；当前 11 个番型是目标成都口径。
- 不改变国标 81 番种表、选番算法和默认番值。

## 3. 日麻：荣和完成刻子

### 3.1 配置

新增：

```rust
pub struct WinningHandOptions {
    // 既有 8 项
    pub ron_winning_pung_open: bool, // 默认 true
}

pub struct RiichiConfig {
    // 既有 8 项
    pub ron_winning_pung_open: bool,
}
```

配置 key：`riichi.ron_winning_pung_open`，`Bool`，默认 `true`，`available = true`。

语义：

- `true`：`Wait::DoublePair` 荣和时，`winning_meld` 指向的刻子按明刻计符，且不计入暗刻。
- `false`：该刻子按暗刻计符，并计入暗刻。
- 该开关只影响“荣和完成的那一副刻子”，不影响其它明刻、暗刻、杠或副露。

### 3.2 核心查询

当前 `WinningShape::is_open_meld` 硬编码：

```rust
!self.self_draw && self.wait == Wait::DoublePair && self.winning_meld == Some(index)
```

改为：

```rust
pub fn is_open_meld(&self, index: usize) -> bool {
    self.is_open_meld_with(index, true)
}

pub fn is_open_meld_with(&self, index: usize, ron_winning_pung_open: bool) -> bool {
    // 明副露仍然明；荣和完成刻子按参数决定
}

pub fn concealed_pung_count(&self) -> usize {
    self.concealed_pung_count_with(true)
}

pub fn concealed_pung_count_with(&self, ron_winning_pung_open: bool) -> usize;
```

日麻计分内部必须统一使用 `_with(options.ron_winning_pung_open)`，包括：

- `calc_minipoints` 的刻子符数；
- `concealed_pung_count` 驱动的三暗刻/四暗刻；
- 任何 `is_open_meld` 的役种判定。

默认方法保留旧行为，避免破坏核心 API。

### 3.3 真实役满查询

新增：

```rust
pub fn points_by_fan_minipoints_with_limit(
    fan: u16,
    minipoints: u8,
    options: PointOptions,
    has_limit: bool,
) -> Result<Points, Error>;
```

- 旧 `points_by_fan_minipoints` / `_with` 行为不变，等价于 `has_limit = false`。
- `has_limit = true` 且 `fan < 13` 返回 `InvalidHan`，避免 `fan / 13 == 0` 得到零分。
- `has_limit = true` 时忽略 `counted_limit`，按真实役满计算；青天井仍走连续公式。
- CLI `score` 新增 `--true-yakuman`；只影响该次查询。

## 4. 国标：CLI 局面番

新增 CLI 参数：

| 参数 | `McrContext` 字段 | 对应番种 |
| --- | --- | --- |
| `--after-kan` | `after_kan` | 杠上开花 |
| `--robbing-kan` | `robbing_kan` | 抢杠和 |
| `--last-tile` | `last_tile` | 妙手回春 / 海底捞月 |
| `--last-copy` | `last_copy` | 和绝张 |

约束：

- 只在 `winning-hand --variant mcr` 可用；其它变种或命令给出时退出码 `2`。
- `--last-tile` 与 `--self-draw` 组合为妙手回春；荣和组合为海底捞月。
- `--after-kan` 要求自摸；`--robbing-kan` 要求荣和；`--last-copy` 不限制和牌方式。
- 不新增牌局状态，调用方负责声明这些上下文。

## 5. 川麻：高层和牌入口

### 5.1 参数

`WinningHandArgs` 增加：

```rust
pub lack_suit: Option<Suit>,
```

`new()` 默认 `None`；新增 `with_lack_suit`。

`validate_with` 在 `variant.requires_lack_suit` 为真时：

- `lack_suit` 必须存在；
- 调用 `variant.validate_lack_suit(lack_suit)`；
- 和牌形枚举使用 `HandContext { lack_suit, ..Default::default() }`。

`requires_lack_suit = false` 时允许 `None`；给出 `Some` 仍按定缺处理。

### 5.2 入口

`winning_hand_with_variant`：

- `riichi`：现有行为；
- `mcr`：现有行为；
- `sichuan`：`SichuanEngine::default()`，严格模式返回低于起和错误（川麻默认无起和，实际不会触发）。

`winning_hand_with_config`：

- `sichuan`：`SichuanEngine::from_config(config.sichuan_config()?)`。

结果：

```rust
WinningHand {
    engine: "sichuan",
    shape,
    patterns,
    has_limit: false,
    fan: total,
    counted_fan: total,
    minimum_fan: None,
    minimum_fan_met: true,
    minipoints: None,
    points: None,
    flowers: vec![],
}
```

川麻不接受 `bonus_tiles` 或日麻额外役；给出时返回 `Unsupported`。

### 5.3 重构

将 `analyze_mcr_inner` 中“校验 → 枚举 → 计分 → 取最优 → 组装 `WinningHand`”抽成通用函数，接受 `&dyn ScoringEngine`、`HandContext`、`ScoreContext` 和 `strict_minimum`。日麻/国标/川麻共用该路径，避免第三份重复。

## 6. 川麻：CLI

- `winning-hand` 支持 `--variant sichuan`。
- `--lack-suit` 只在川麻模式可用；是否必填由最终 `RuleConfig.variant().requires_lack_suit` 决定，而不是基础 `Variant::sichuan()`。
- `--bonus-tiles` 在川麻下拒绝。
- 文本输出：番型与总番（`fan` 已是封顶后的总番，`counted_fan` 与它相同，不重复打印）；不输出符数或点数。
- JSON：`engine`、`patterns`、`fan`、`counted_fan`、`minipoints: null`、`points: null`。

`common::resolve` 拆成两步：

1. 命令与变种合法性检查；
2. `resolve_lack(config, lack)`，读取配置后的 `requires_lack_suit`。

这样 `structural.requires_lack_suit = false` 才能真正生效。

## 7. 川麻番型口径

当前 11 个番型固定为：

| id | 默认 | 互斥/说明 |
| --- | ---: | --- |
| `Sichuan.PingHu` | 1 | 无其它番型时兜底 |
| `Sichuan.DuiDuiHu` | 1 | 标准形全刻子/杠 |
| `Sichuan.QingYiSe` | 4 | 单花色；与清对互斥 |
| `Sichuan.QiDui` | 4 | 七对；与龙七对互斥 |
| `Sichuan.LongQiDui` | 8 | 七对含四张；不再计七对 |
| `Sichuan.QingDui` | 8 | 清一色 + 对对胡；不再计清一色/对对胡 |
| `Sichuan.JiangDui` | 8 | 全 2/5/8 刻子 |
| `Sichuan.YaoJiu` | 8 | 全 1/9 |
| `Sichuan.DaiYaoJiu` | 4 | 每面子含 1/9；与幺九互斥 |
| `Sichuan.JinGouDiao` | 4 | 四副露 + 单钓 |
| `Sichuan.ShiBaLuoHan` | 16 | 四杠 |

附加项：

- `Sichuan.Gen`：非七对时每个四张同牌加 `gen_fan`。
- `Sichuan.SelfDraw`：自摸加 `self_draw_fan`。
- `cap > 0` 时总番封顶。
- 不实现支付、杠分或结算。

## 8. 规格债

- `mcr-config`：删除“未实现选项不伪造结果” requirement；保留“四项全部可用”。
- `cli`：`rules --variant mcr` 改为 `engine_available: true`，四项 `available: true`；川麻 `winning-hand` 支持矩阵改为“是”，并写清 `--lack-suit` 由配置决定。
- `sichuan-config`：高层入口 requirement 改为真实存在的 `winning_hand_with_config`，并说明返回番型/总番、不返回支付。

## 9. 风险

| 风险 | 缓解 |
| --- | --- |
| 只改符数、没改暗刻数导致自相矛盾 | `is_open_meld_with` / `concealed_pung_count_with` 统一入口；符数和三暗刻/四暗刻共用测试 |
| 新增 `WinningHandOptions` 字段破坏大量结构体字面量 | 默认值 `true`；编译器逐处迁移；旧数值对拍 |
| 川麻高层入口与 `SichuanEngine` 数值漂移 | 高层测试与引擎直接结果逐项对拍 |
| 川麻 11 番型不是用户目标口径 | 明确写进 proposal/design；更宽口径另开 `sichuan-fan-matrix` |
| CLI `--lack-suit` 与配置优先级再次分叉 | 先解析配置，再按 `config.variant().requires_lack_suit` 校验 |
| 真实役满查询传错番数 | `has_limit && fan < 13` 返回 `InvalidHan` |

## 10. 实施顺序

1. 日麻配置字段、核心明暗查询、符数/暗刻测试。
2. `score` 真实役满入口与 CLI。
3. 国标 CLI 四个局面参数。
4. 川麻 `WinningHandArgs.lack_suit` 与通用分析路径。
5. 川麻 `winning_hand_with_variant` / `_with_config`。
6. 川麻 CLI 与 `common::resolve` 重构。
7. `sichuan-scoring` 规格、11 番型测试、互斥测试。
8. 规格债、README、全量 QA、归档。

## 11. 实施记录：规格与测试冲突

实施中发现的规格笔误或与目标冲突的既有测试，按「选最接近规格的做法继续」处理，记录如下：

| 位置 | 冲突 | 处理 |
| --- | --- | --- |
| `specs/cli/spec.md`「川麻和牌」场景 | 用 `--lack-suit s` 分析含 `11s` 的手牌，与 `winning_shapes` 的「定缺未清空不能和牌」校验矛盾 | 测试改用不含缺门牌的手牌（如 `123m456m789m123p11p --winning-tile 1p --lack-suit s`）；场景文字在同步主规格时修正 |
| `specs/cli/spec.md`「和绝张」场景 | 期望 `data.patterns` 含 `LastCopy`，而 `FAN_TABLE` 的稳定 id 是 `LastTile`（和绝张，4 番） | 测试按 `LastTile` 断言；主规格同步时改为 `LastTile` |
| `rust/crates/mahjong-cli/tests/cli.rs::winning_hand_rejects_sichuan_variant` | 旧测试断言川麻被 `winning-hand` 拒绝，与本 change 的支持矩阵冲突 | 按 delta 改为川麻成功路径测试 |
| `rust/crates/mahjong-cli/tests/cli.rs::aliases_are_hidden_from_help` | 子串断言 `--ron` 会误伤正式参数 `--ron-winning-pung-concealed` | 改为按词元精确匹配，保持「别名不出现在帮助」的原意 |

### 11.1 独立复核处置记录

首轮复核范围 `d3f3029..9586020`（`cargo test --workspace` 415 通过、`openspec validate --all --strict` 11 通过）；
修复后 `b6212ca` 复跑 419 通过、fmt/clippy 干净。finding 与处置：

| ID | 级别 | 处置 |
| --- | --- | --- |
| H-1 | 高 | **已修**：`SichuanEngine` 输出前丢弃 `fan = 0` 的番型；关闭番型不会回退启用其它番型。补 `gen_fan = 0` / `fans.ping_hu = 0` 回归。 |
| M-1 | 中 | **记录口径**：当前成都口径只实现规格表声明的三组互斥（清对、龙七对、幺九），将对/金钩钓/十八罗汉按规格「可与不冲突的其它番型复合」计值；四张同牌（含杠）按「每个四张同牌计一个根」计。若需更严格的复合互斥矩阵，另开 `sichuan-fan-matrix`。 |
| M-2 | 中 | **记录口径**：`sichuan-scoring` 规定川麻结果 `minimum_fan = None`、`minimum_fan_met = true`，因此 `structural.min_fan` 对川麻引擎不参与计分：配置层按 `sichuan-config` 写入 `Variant::min_fan`，本仓没有牌局层，也没有任何代码消费川麻的该字段。本 change 不改变川麻起和判定；若要让川麻引擎按起和线过滤，须先改 `sichuan-scoring` 的结果字段约定，另开 change。 |
| L-1 | 低 | **已修**：真实役满入口先校验符数再校验番数，`任意番数 + 34 符` 返回 `InvalidFu`。 |
| L-2 | 低 | **记录口径**：青天井下真实役满与普通番数走同一连续公式（design §3.3），`--true-yakuman` 在该组合下不改变结果；已在 `rust/README.md` 说明。 |
| L-3 | 低 | **已修**：国标/川麻专属参数重新放到和牌参数校验之后拒绝；CLI 先做命令与模式合法性检查，再解析配置，恢复旧错误优先级；补库层回归。 |
| L-4 | 低 | **已修**：`Variant::validate_lack_suit` 文档改为“缺省由调用方判定”，与 `LackSuitRequired` 一致。 |
| L-5 | 低 | **已修设计文字**：川麻文本输出 `fan` 即封顶后总番，不重复打印相同的 `counted_fan`。 |
| L-6 | 低 | **记录**：「定缺未清空」沿用既有 `Error::Unsupported` 文案（本 change 前即如此），不是新增语义；需要专用错误时另开 change。 |
| L-7 | 低 | **已修**：CLI 测试更名为 `winning_hand_sichuan_reports_missing_lack_suit`。 |
| L-8 | 低 | **已修**：`has_limit` 只在日麻按役满 id 推导，国标/川麻恒为 `false`，与旧实现一致。 |
| L-9 | 低 | **已记录**：`Error::LackSuitRequired` 为增量变体，`Error` 未标记 `#[non_exhaustive]`，proposal 已注明下游需补分支。 |
| L-10 | 低 | **已修**：补幺九刻子符档测试（明刻 4 符 / 暗刻 8 符，40 符对 50 符）。 |
| L-11 | 低 | **已隔离**：工作树中的 `docs/` 与 README 的 docs 链接来自并行文档工作流，不纳入本 change 的提交与归档。 |

### 11.2 第二轮复核处置

| ID | 级别 | 处置 |
| --- | --- | --- |
| N-1 | 中 | **已修**：CLI 三个命令文件的 `resolve_command` 先行重排已并入提交；`git show HEAD` 与 design 描述一致。 |
| N-2 | 低 | **已修**：幺九符档测试的算术说明改正；新增「荣和完成的刻子本身是幺九」牌例（40 符对 50 符）。 |
| N-3 | 低 | **已修**：`analyze_inner` 的变种差异开关收进 `AnalyzeSettings`，参数降为 5 个，去掉 `too_many_arguments` 允许。 |
| N-4 | 低 | **已修**：M-2 记录改为“配置层写入 `Variant::min_fan`，本仓无牌局层且无消费者”，不再声称由牌局层消费。 |
| N-5 | 低 | **已修**：QA 证据与 10.5–10.11 勾选在归档前补齐（见 tasks.md 末节）。 |
