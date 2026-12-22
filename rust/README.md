# Rust 核心

多规则麻将的规范实现，也是本仓库唯一的公共 API。

## 状态

| 模块 | 状态 |
|------|------|
| `tile` 牌张身份、赤宝牌、文本往返、排序 | 完成 |
| `catalog` 牌集（34 / 27 / 42 含花牌）、稠密索引 | 完成 |
| `meld` / `hand` 副露与手牌、花牌旁路、副露文本往返 | 完成 |
| `variant` 日麻 / 川麻 / 国标规则描述、七对四张同牌口径 | 完成 |
| `efficiency` 手牌效率（向听）、进张、好型进张、改良、打牌与暗杠候选、定缺死牌、七对、国士、无将（国标） | 完成（进张张数为自家视角上限；性能未优化） |
| `decompose` 和牌分解（标准形含组合龙特殊顺子、七对、国士、无将）、听牌形解释 | 完成 |
| `score` 计分契约、多候选排序 | 完成 |
| 日麻 `winning_hand` 入口、`WinningHandOptions`、额外番种、番种、符、点数、fan / minipoints 查询 | 完成（36 个手牌役 + 9 个额外役；标准七对、二杯口、切上、无役默认拒绝；荣和完成刻子明暗可配置；结果回显 `inputs` 与 `limitations`） |
| 国标番种与选番 | 81/81 番种；可复计、互斥/就高选番、8 番起和、花牌计分、无将（全不靠/七星不靠）与组合龙均已支持 |
| 副露机会向听（吃、碰、明杠） | 完成 |
| 川麻番型、根、支付、杠分、高层和牌入口 | 完成（单局 11 番型 + 高层入口，`minipoints` / `points` 为空；`WinPayment` 给出付款人数与实收）；血战桌面结算未实现 |
| `config` 统一规则配置（`RuleConfig`、schema、preset、覆盖）、`riichi.*` / `sichuan.*` / `mcr.*` 选项 | 完成（`structural.min_fan`、`mcr.flower_value`、`mcr.no_fan_hand_value`、`mcr.one_open_one_concealed_kong_five_fan` 全部接线） |
| `mahjong-cli` 五命令、三语输出、JSON、规则模式、`--rule-preset` / `--rules`、`rules` 命令、日麻额外役与计值选项 | 完成（`winning-hand` 支持日麻、国标与川麻，JSON 含 `inputs` / `limitations`；`score` 仅日麻，含 `--true-yakuman`） |

## 命令行

```shell
cd rust
~/.cargo/bin/cargo run -p mahjong-cli -- hand-efficiency 113579m2246p579s --lang zh
~/.cargo/bin/cargo run -p mahjong-cli -- meld-efficiency 3467m119p 5m
~/.cargo/bin/cargo run -p mahjong-cli -- winning-hand 123m456p789s111z22z --winning-tile 1z --self-draw
~/.cargo/bin/cargo run -p mahjong-cli -- winning-hand 123m456p789s111z22z --winning-tile 1z --self-draw --riichi --ippatsu
~/.cargo/bin/cargo run -p mahjong-cli -- score 2 30
~/.cargo/bin/cargo run -p mahjong-cli -- score 3 60 --round-up-mangan
~/.cargo/bin/cargo run -p mahjong-cli -- winning-hand 555z666z777z123m11p --winning-tile 1p --variant mcr --self-draw --lang zh
~/.cargo/bin/cargo run -p mahjong-cli -- winning-hand 147m258p369s234m55m1f2f --winning-tile 5m --variant mcr --json
```

`--variant riichi|sichuan|mcr` 缺省 `riichi`；`--json` 输出单个 JSON 对象。
`hand-efficiency` / `meld-efficiency` / `winning-hand` 支持三种模式，`score` 只支持日麻。
川麻 `--lack-suit m|p|s` 可省略：省略时枚举三门定缺并回显来源 `enumerated` 与候选，
显式给出时来源 `explicit`。`structural.requires_lack_suit` 只是牌局层元数据，分析侧不读取。
国标花牌直接写在手牌中，如 `1f2f`，
低于起和番时退出码仍为 0 但 `minimum_fan_met=false`；川麻结果只含番型与总番，
`minipoints` / `points` 为 `null`。

规则配置：`hand-efficiency` / `meld-efficiency` / `winning-hand` / `score` 接受全局
`--rule-preset <name>` 与 `--rules <path>`；新增 `rules` 命令：

```shell
~/.cargo/bin/cargo run -p mahjong-cli -- rules --variant riichi --json
~/.cargo/bin/cargo run -p mahjong-cli -- hand-efficiency 123m456m789p11s22p --variant sichuan --lack-suit s --rule-preset sichuan-chengdu
~/.cargo/bin/cargo run -p mahjong-cli -- score 3 60 --rules rules.json   # {"version":1,"overrides":{"riichi.round_up_mangan":true}}
```

内置 preset：`riichi-standard`、`sichuan-chengdu`、`mcr-official`（大小写不敏感）。
配置 key 为稳定点分名：`structural.*`（`min_fan` / `allows_chi` / `requires_lack_suit` /
`seven_pairs_allows_quad`）、`riichi.*` 九项、`sichuan.*`（底分、封顶、自摸、根、11 番值、杠分）、
`mcr.*`（`mcr.flower_value`、`mcr.no_fan_hand_value`、`mcr.one_open_one_concealed_kong_five_fan` 均已接线）。
提供配置参数时成功 JSON 增加 additive 的 `rule_config`（`preset` / `id` / `overrides`），
未提供时输出与旧版一致；preset 与 `--variant` 不匹配、未知 key、越界、版本不符均以退出码 2 拒绝。
兼容别名：`shanten`、`--tsumo`、`--ron`、`--dora`，均隐藏且不改变输出。

`winning-hand` 的额外役开关：`--riichi`、`--double-riichi`、`--ippatsu`、`--rinshan`、
`--chankan`、`--haitei`、`--houtei`、`--tenhou`、`--chiihou`。规则选项：
`--no-open-all-simples`（别名 `--no-kuitan`）、`--double-wind-pair-two-fu`、
`--round-up-mangan`、`--no-counted-limit`、`--no-multiple-limits`、`--no-compound-limits`、
`--unlimited-points`、`--allow-no-yaku`。`score` 支持 `--round-up-mangan`、
`--no-counted-limit`、`--unlimited-points`。

### 缺参与局限

外部参数可以只给一部分。缺失的自风/场风按「忽略」处理：不推断、不补默认结论、不阻断分析，
风牌役与连风雀头符仍按「不匹配」计算，番数、符数与点数不变。结果必须说明局限：

- `WinningHand` 增加 `inputs`（宝牌数、自风、场风、额外役、国标局面、定缺）与
  `limitations`（每项含 `input` 与 `effect`）。
- CLI 成功 JSON 增加 `data.inputs` 与 `data.limitations`；失败 JSON 增加 `error.limitations`。
- CLI 文本在末尾输出「局限」段；无役或未达起和时，结论与说明同时出现，`error.kind` 与退出码不变。
- 只有和牌形里实际出现风牌、且对应风未给出时才列出风局限；无风手牌没有局限项。
- 不适用不等于缺失：`SichuanEngine` 拒绝宝牌与风，`McrEngine` 拒绝宝牌；
  川麻的风在高层入口与 CLI 同样拒绝（`--seat-wind` / `--round-wind` 在 `sichuan` 下不可用）。
  川麻定缺不属于缺失项：省略时枚举 `m` / `p` / `s`，显式值优先；
  `structural.requires_lack_suit` 保留为牌局层元数据，分析侧不读取。

日麻默认按标准口径：七对只接受不同牌种的对子，四张同顺子计二杯口，切上满贯覆盖
4 番 30 符与 3 番 60 符，无役和牌返回 `NoYaku`；需要保留 0 番分析时显式加
`--allow-no-yaku`。荣和双碰完成的刻子默认按明刻计符，加 `--ron-winning-pung-concealed`
改为按暗刻计符并计入三暗刻/四暗刻（配置 key `riichi.ron_winning_pung_open`）。
川麻与国标允许七对把四张同种牌计为两对。

国标 `winning-hand` 可声明局面番：`--after-kan`（杠上开花，要求 `--self-draw`）、
`--robbing-kan`（抢杠和，要求荣和）、`--last-tile`（自摸妙手回春 / 荣和海底捞月）、
`--last-copy`（和绝张）。这些参数只在 `--variant mcr` 可用，不引入牌局状态。
`score` 的 `--true-yakuman` 把本次查询声明为真实役满：忽略累计役满开关，
番数低于 13 时以退出码 2 拒绝；与 `--unlimited-points` 同用时按青天井连续公式计值，
该开关不改变结果。

`--tenhou` 与 `--chiihou` 只按自摸解释，不接受地方规则中“地和荣和”的读法；
`--rinshan` / `--haitei` 要求 `--self-draw`，`--chankan` / `--houtei` 要求荣和。

## 验证

```shell
~/.cargo/bin/cargo test
~/.cargo/bin/cargo fmt --all --check
~/.cargo/bin/cargo clippy --all-targets -- -D warnings
~/.cargo/bin/cargo run --release --example bench_efficiency -p mahjong-core
```

## 设计要点

- **牌张布局稳定**：万 `0..9`、筒 `9..18`、索 `18..27`、字 `27..34`、花 `34..42`。
- **花牌是旁路通道**：`Hand::flowers` 不进入 `tiles`，不参与形状搜索与张数校验，只用于计分。
- **牌集驱动搜索**：搜索只遍历在局牌种，缺字规则下不会访问字牌索引。
- **定缺用死牌**：缺门牌从计数数组移除但保留在总张数中，有效向听为 `max(结构向听, 死牌数)`。
- **计分与规则解耦**：`ScoringEngine` 只接收 `WinningShape`，番种判定通过 `view` 上的辅助方法完成。

## 已知限制

- 对碰荣和完成刻子默认按明刻计符；`--ron-winning-pung-concealed` 可改为暗刻，符数与三暗刻/四暗刻同步变化。
- 宝牌仍只按 `--bonus-tiles` 的数量计入，没有指示牌、里宝牌与赤宝牌自动换算；
  赤五不自动加总，调用方负责把赤宝牌、指示牌与杠宝合并成 `bonus_tiles`。
  入口上限 `MAX_BONUS_TILES = 64`，超过时返回 `TooManyBonusTiles`；这不是规则上限。
- `score` 默认把 13 番按累计役满处理；显式加 `--true-yakuman` 才按真实役满计，且要求番数不小于 13。
- 库层没有序列化；JSON 输出只在 `mahjong-cli` 中实现。`winning-hand` 回显 `inputs`
  （含 `bonus_tiles` / `extra_patterns` / `mcr_context` / `lack_suit` /
  `lack_suit_source` / `lack_suit_candidates` / 风），
  并给出 `limitations`；规则配置仍在给出 `--rule-preset` / `--rules` 时回显 `rule_config`。
- 向听改为枚举全部手牌形后，示例基准（5 组手牌、200 轮）平均 5.78 ms/次；优化按后续性能 change 推进。
- 国标 `推不倒` 的牌张集合按常见口径实现（全部筒子、索子 2/4/5/6/8/9、白板），需与权威版本核对。
- 川麻按成都血战常见配置实现单局计分；查花猪、查大叫、多家和牌等桌面级结算未实现。
- 性能：进张仍用暴力重算；性能不作为当前门禁。川麻省略 `--lack-suit` 时向听按三门各算一遍，
  实测耗时约为三次单门之和（`123m456m789p11s22p`：m 0.002 / p 0.005 / s 0.039 /
  枚举 0.046 ms，release，见 `openspec/changes/archive/2026-12-22-sichuan-lack-suit-enumeration/design.md` §9）。
- 川麻三门齐全的手牌在 `winning-hand` 下没有合法定缺，返回 `NoLackSuitSolution` 并列出三门张数；
  这是规则结论，不是缺参错误。
- 仅在 `aarch64-apple-darwin` 上验证；其他目标需要安装对应 `rustup` target 后补跑。
