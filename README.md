# mahjong-utils

多规则麻将引擎，当前唯一实现是 Rust 工作区。

支持规则：

- 日麻（Riichi）：役种、符、宝牌、立直与番符点数
- 国标（MCR）：81 番种（含全不靠、七星不靠、组合龙）、8 番起和、花牌计分、可复计与互斥选番、无将向听
- 川麻（Sichuan）：定缺、缺一门、11 个番型与高层和牌入口

规则细节、和牌要求、计分口径与各规则的支持度清单见 [`docs/`](docs/README.md)。

## 目录

| 路径 | 内容 |
| --- | --- |
| `rust/crates/mahjong-core` | 规则无关的牌张、牌集、手牌、和牌分解、效率分析与计分契约 |
| `rust/crates/mahjong-variants` | 日麻、国标、川麻的规则与计分实现 |
| `rust/crates/mahjong-cli` | 命令行入口 `mahjong` |
| `docs/` | 日麻、川麻、国标的规则说明与支持度清单 |
| `openspec/specs/` | 当前行为的规格事实源 |
| `DOMAIN_GLOSSARY.md` | 领域术语与代码标识符 |

## 命令行

```shell
cd rust
~/.cargo/bin/cargo run -p mahjong-cli -- hand-efficiency 113579m2246p579s --lang zh
~/.cargo/bin/cargo run -p mahjong-cli -- meld-efficiency 3467m119p 5m
~/.cargo/bin/cargo run -p mahjong-cli -- winning-hand 123m456p789s111z22z --winning-tile 1z --self-draw
~/.cargo/bin/cargo run -p mahjong-cli -- winning-hand 123m456p789s111z22z --winning-tile 1z --self-draw --riichi --ippatsu
~/.cargo/bin/cargo run -p mahjong-cli -- score 2 30
~/.cargo/bin/cargo run -p mahjong-cli -- score 3 60 --round-up-mangan
~/.cargo/bin/cargo run -p mahjong-cli -- winning-hand 555z666z777z123m11p --winning-tile 1p --variant mcr --self-draw
```

`--variant riichi|sichuan|mcr` 缺省 `riichi`；`--json` 输出单个 JSON 对象。
川麻 `--lack-suit m|p|s` 可省略：省略时枚举三门定缺，回显来源 `enumerated` 与候选；
显式给出时来源 `explicit`。`structural.requires_lack_suit` 只是牌局层元数据，分析侧不读取。

规则配置：分析命令接受全局 `--rule-preset riichi-standard|sichuan-chengdu|mcr-official`
与 `--rules <path>`（version 1 的 JSON，含 `preset` 与 `overrides`）；
`mahjong rules [--variant X] [--json]` 列出预设与当前变种的选项 schema。
提供配置参数时，成功 JSON 会 additive 地增加 `rule_config` 回显；
未提供时行为与旧版完全一致。`winning-hand` 支持日麻、国标与川麻：国标用 `--variant mcr`
（花牌写在手牌中，可加 `--after-kan` / `--robbing-kan` / `--last-tile` / `--last-copy` 声明局面番），
川麻用 `--variant sichuan`（`--lack-suit` 可省略；结果只含番型与总番，`minipoints` / `points` 为 `null`）。
日麻额外役与规则选项仅日麻可用，`--ron-winning-pung-concealed` 把荣和完成刻子改按暗刻计；
`score` 支持切上满贯、累计役满、青天井与 `--true-yakuman`；无役和牌默认拒绝，`--allow-no-yaku`
可保留 0 番分析。

外部参数可以只给一部分。缺失的自风/场风按「忽略」处理：不推断、不阻断分析，风牌役仍按
「不匹配」计算，但结果必须说明局限。`winning-hand` 的 JSON 增加 `inputs` 与 `limitations`
（失败时是 `error.limitations`），文本追加「局限」段；无役与未达起和的结论保留，
`error.kind` 与退出码不变。川麻不接受宝牌与风、国标不接受宝牌；低层引擎、高层入口与 CLI 一致拒绝这些不适用输入。

## 验证

```shell
cd rust
~/.cargo/bin/cargo test
~/.cargo/bin/cargo fmt --all -- --check
~/.cargo/bin/cargo clippy --all-targets --all-features -- -D warnings
```

更详细的实现状态、已知限制与设计要点见 [`rust/README.md`](rust/README.md)。

## 许可

MIT，见 [`LICENSE`](LICENSE)。
