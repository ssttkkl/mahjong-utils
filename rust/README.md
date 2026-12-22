# Rust 核心

多规则麻将的规范实现，也是本仓库唯一的公共 API。Kotlin 实现已冻结为行为基线，不再发布。

## 状态

| 模块 | 状态 |
|------|------|
| `tile` 牌张身份、赤宝牌、文本往返、排序 | 完成 |
| `catalog` 牌集（34 / 27 / 42 含花牌）、稠密索引 | 完成 |
| `meld` / `hand` 副露与手牌、花牌旁路、副露文本往返 | 完成 |
| `variant` 日麻 / 川麻 / 国标规则描述 | 完成 |
| `efficiency` 手牌效率（向听）、进张、好型进张、改良、打牌与暗杠候选、定缺死牌、七对、国士 | 完成（性能未优化） |
| `decompose` 和牌分解、听牌形解释 | 完成 |
| `score` 计分契约、多候选排序 | 完成 |
| 日麻 `winning_hand` 入口、`WinningHandOptions`、额外番种、番种、符、点数、fan / minipoints 查询 | 完成（44 役种 + 9 额外役） |
| 国标番种与选番 | 78/81 形状番种；全不靠、七星不靠、组合龙待补 |
| 副露机会向听（吃、碰、明杠） | 完成 |
| 川麻番型、根、支付、杠分 | 完成（单局）；血战桌面结算未实现 |
| `mahjong-cli` 四命令、三语输出、JSON、规则模式 | 完成（`winning-hand` / `score` 仅日麻） |

## 命令行

```shell
cd rust
~/.cargo/bin/cargo run -p mahjong-cli -- hand-efficiency 113579m2246p579s --lang zh
~/.cargo/bin/cargo run -p mahjong-cli -- meld-efficiency 3467m119p 5m
~/.cargo/bin/cargo run -p mahjong-cli -- winning-hand 123m456p789s111z22z --winning-tile 1z --self-draw
~/.cargo/bin/cargo run -p mahjong-cli -- score 2 30
```

`--variant riichi|sichuan|mcr` 缺省 `riichi`；`--json` 输出单个 JSON 对象；
川麻必须给 `--lack-suit m|p|s`。`hand-efficiency` / `meld-efficiency` 支持三种模式，
`winning-hand` / `score` 目前只支持日麻。
兼容别名：`shanten`、`--tsumo`、`--ron`、`--dora`，均隐藏且不改变输出。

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

- 国标 `全不靠`、`七星不靠`、`组合龙` 需要“无将”分解形态，当前 `Decomposition` 尚未支持，因此未计入。
- 对碰荣和的符数口径与 Kotlin `calcHuForRegular` 有 2 符差异（Rust 按主规格按明刻计），冻结用例未覆盖该形态。
- 库层没有序列化；JSON 输出只在 `mahjong-cli` 中实现，且不回显 `bonus_tiles` / `extra_patterns` / `options`。
- 向听改为枚举全部手牌形后，示例基准（5 组手牌、200 轮）平均 5.78 ms/次；优化按后续性能 change 推进。
- 国标 `推不倒` 的牌张集合按常见口径实现（全部筒子、索子 2/4/5/6/8/9、白板），需与权威版本核对。
- 国标互斥矩阵覆盖主要冲突，未逐条对齐官方“不重复原则”全表。
- 川麻按成都血战常见配置实现单局计分；查花猪、查大叫、多家和牌等桌面级结算未实现。
- 性能：进张仍用暴力重算；性能不作为当前门禁。
- 仅在 `aarch64-apple-darwin` 上验证；其他目标需要安装对应 `rustup` target 后补跑。
