# Proposal: sichuan-lack-suit-inference

## Why

`docs/README.md`（`8632006`）把川麻定缺列入「可枚举参数」：定缺只有 `m`、`p`、`s` 三种，
省略时按手牌里张数最少的一门推断。当前实现相反：

- `WinningHandArgs::validate_with` 在 `structural.requires_lack_suit = true` 时返回 `LackSuitRequired`。
- CLI `hand-efficiency` / `meld-efficiency` / `winning-hand --variant sichuan` 缺 `--lack-suit` 时退出码 2。
- `structural.requires_lack_suit` 被分析路径读取，和「牌局层元数据」的定位冲突。

## What Changes

- **定缺可省略**：川麻三个入口不传定缺时按最少的一门推断，不再报错。
- **推断规则**：统计手牌（含副露）每门张数，取最少的一门；并列按 `m` < `p` < `s` 取第一个；
  花牌与字牌不参与（川麻牌集也没有）。
- **显式优先与来源回显**：显式 `--lack-suit` 生效；结果标明来源 `explicit` / `inferred`。
  `winning-hand` 的 `data.inputs` 增加 `lack_suit` 与 `lack_suit_source`；
  两个向听命令的 JSON 顶层增加同名两字段；文本增加「定缺: s（按最少的一门推断）」一行。
- **推断不进入 limitations**：`limitations` 只列真正缺失且无法枚举的参数（目前是风）。
- **和牌与向听按推断定缺**：和牌校验使用推断花色；手牌仍有该门时照旧拒绝，错误信息点明花色。
  向听把该门当死牌，有效向听仍为 `max(结构向听, 死牌数)`。
- **`structural.requires_lack_suit` 去功能化**：保留为 `Variant` 字段与配置键，作为牌局层元数据；
  分析侧不再读取。不新增 `structural.infer_lack_suit` 开关。

## Capabilities

### Modified Capabilities

- `sichuan-config`：`requires_lack_suit` 改为元数据，分析侧不读取。
- `cli`：三个川麻入口的 `--lack-suit` 可选、来源回显、支持矩阵与退出码。
- `sichuan-scoring`：定缺省略时按最少花色推断；和牌错误点明推断花色。

## Impact

- 公开 API：新增 `LackSuitSource`、`WinningHandInputs.lack_suit_source`、
  `Hand::infer_lack_suit`；`WinningHandArgs::validate_with` 不再对缺定缺返回 `LackSuitRequired`。
- `Error::LackSuitRequired` 保留但分析路径不再产生，避免破坏下游 `match`。
- CLI：川麻缺 `--lack-suit` 从退出码 2 变为成功；成功 JSON 增加 additive 字段。
- 既有显式 `--lack-suit` 牌例的番型、总番、向听数值不变。
- 不做牌局流程、不枚举并列花色、不自动清空缺门牌。

## Non-Goals

- 不枚举并列的最少花色，只按 `m` < `p` < `s` 取第一个。
- 不新增推断开关；`structural.requires_lack_suit` 不再影响分析。
- 不改变川麻牌集、番型、支付或血战结算。
- 不修改 `docs/README.md`、`docs/riichi.md`、`docs/sichuan.md`、`docs/mcr.md`。

## Verification

- `winning-hand 123m456m789m123p11p --winning-tile 1p --variant sichuan --self-draw --lang zh`
  不传 `--lack-suit`：成功，回显推断 `s` 与来源 `inferred`。
- `hand-efficiency 123m456m789p11s22p --variant sichuan --lang zh` 不传 `--lack-suit`：
  成功，死牌与显式 `--lack-suit s` 一致。
- `123m456p789s11p22m` 三门都有：回显推断值，并提示该门未清空（和牌时拒绝）。
- 显式与推断不同：显式生效，来源 `explicit`。
- `m` 与 `p` 并列最少：推断取 `m`。
- `cargo test --workspace`、`cargo fmt --all --check`、`cargo clippy --all-targets -- -D warnings`、
  `openspec validate --all --strict`、`openspec doctor`、`git diff --check` 全绿。
