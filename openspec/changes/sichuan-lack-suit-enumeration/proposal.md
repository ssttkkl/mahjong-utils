# Proposal: sichuan-lack-suit-enumeration

## Why

`docs/README.md` 与 `docs/sichuan.md`（`8632006`、`db131e9`）把川麻定缺列为可枚举参数：
定缺只有 `m`、`p`、`s` 三种，省略时三门都枚举，而不是替调用方挑一个。当前实现相反：

- `WinningHandArgs::validate_with` 在 `structural.requires_lack_suit = true` 时返回 `LackSuitRequired`。
- CLI 三个川麻入口缺 `--lack-suit` 时退出码 2。
- 刚提交的「按最少张数推断」（`a13c648`）仍是挑一个默认值，与新口径不符，必须替换。

## What Changes

- **三门枚举，不选默认值**：省略 `--lack-suit` 时对 `m`、`p`、`s` 各算一遍。
- **和牌**：
  - 保留满足缺一门的枚举项：手牌（含副露）不含该门。
  - 只有一个满足：用它，回显花色、来源 `enumerated` 与候选列表。
  - 手牌只含一门时有两项满足，结果同值，去重只输出一份，回显选中花色与候选列表。
  - 三门都出现：报可识别的缺一门无解错误，列出三门张数与三种定缺各自为何不成立。
    这是规则结论，不是缺参错误；退出码沿用校验错误约定（`2`）。
- **向听**：`hand-efficiency` / `meld-efficiency` 三种定缺各算一遍，取最优：
  距离小 → 进张数大 → 结构向听小 → `m` < `p` < `s`。
- **显式优先**：显式 `--lack-suit` 永远优先，不参与枚举，来源 `explicit`；
  枚举与显式同一门的结果必须逐字段一致。
- **来源与回显**：`LackSuitSource` 取 `explicit` / `enumerated`；
  `winning-hand` 的 `data.inputs` 增加 `lack_suit`、`lack_suit_source`、`lack_suit_candidates`；
  两个向听命令的 JSON 顶层增加 `lack_suit` / `lack_suit_source`；文本回显采用花色与来源。
- **移除推断**：删除 `Hand::infer_lack_suit` 与「最少的一门」逻辑，改为 `Hand::suit_counts`。
- **`structural.requires_lack_suit` 去功能化**：保留为牌局层元数据，分析侧不再读取；
  不新增枚举开关。

## Capabilities

### Modified Capabilities

- `sichuan-config`：`requires_lack_suit` 改为元数据，分析侧不读取。
- `cli`：三个川麻入口的 `--lack-suit` 可选、枚举来源回显、无解错误与退出码。
- `sichuan-scoring`：定缺省略时枚举三门；和牌无解错误点明三门张数。

## Impact

- 公开 API：新增 `LackSuitSource`、`WinningHandInputs.lack_suit_source` / `lack_suit_candidates`、
  `Hand::suit_counts`、`Error::NoLackSuitSolution`；删除 `Hand::infer_lack_suit`。
- `WinningHandArgs::validate_with` 不再对缺定缺返回 `LackSuitRequired`；
  `Error::LackSuitRequired` 保留但分析路径不再产生。
- CLI：川麻缺 `--lack-suit` 从退出码 2 变为成功；三门齐全的和牌变为缺一门无解错误（仍为 2）。
- 向听省略定缺的耗时约为单门的 3 倍；记录实测，不作为门禁。
- 既有显式 `--lack-suit` 牌例的番型、总番、向听数值不变。
- 不做牌局流程；不改变川麻牌集、番型或支付。

## Non-Goals

- 不选默认定缺，也不按最少张数推断。
- 不新增枚举开关；`structural.requires_lack_suit` 不再影响分析。
- 不改变川麻牌集、番型、支付或血战结算。
- 不修改 `docs/README.md`、`docs/riichi.md`、`docs/sichuan.md`、`docs/mcr.md`。

## Verification

- `winning-hand 123m456m789m123p11p --winning-tile 1p --variant sichuan --self-draw --lang zh`
  无索子：成功，回显定缺 `s` 与来源 `enumerated`。
- `winning-hand 123m234m456m789m11m --winning-tile 1m --variant sichuan --lang zh`
  单门手牌：`p` 与 `s` 都满足，同值去重只输出一份，回显候选列表。
- `winning-hand 123m456m456p789s55p --winning-tile 5p --variant sichuan --lang zh`
  三门齐全：缺一门无解，列出三门张数。
- `hand-efficiency 123m456m789p11s22p --variant sichuan --lang zh`
  等于分别显式传 `m`/`p`/`s` 三者中的最优。
- 显式优先：来源 `explicit`，结果与该门单算逐字段一致。
- `cargo test --workspace`、`cargo fmt --all --check`、`cargo clippy --all-targets -- -D warnings`、
  `openspec validate --all --strict`、`openspec doctor`、`git diff --check` 全绿。
