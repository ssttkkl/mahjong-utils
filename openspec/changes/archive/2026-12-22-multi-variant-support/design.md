# Design: multi-variant-support

## Context

改造前，日麻规则假设分散在四个层次：

- 牌张层：`Tile` 以 `code = 种类序号 × 10 + 数字` 编码，`MAX_TILE_CODE = 37`，`TileType` 只有 `M`、`P`、`S`、`Z` 四门，赤宝牌用 `num = 0` 表示。
- 形状层：`RegularHandPatternSearcher` 用 `IntArray(3 * 9 + 7 + 1)` 作为索引空间，顺子枚举写死 `begin / 9..2`；
  `TILE_CLING` 与 `Tile.allYaochu` 是固定表；`getRemainingFromTileCount` 把每种牌默认为 4 张。
- 结构层：`RegularHandPattern` 固定 `k = 4`，`Hand` / `HoraHandPattern` 没有花牌通道，`HoraArgs` 校验写死 13/14 张与每种 4 张。
- 计分层：`Yaku` 携带 `han`、`furoLoss`、`isYakuman`，`CalcYaku` 实现役满优先与门清过滤，`CalcHan` 累加番数，`CalcHu` 计算符数，
  `Hora` 用 `maxBy { han * 1000 + hu }` 只保留一个解。

冻结前的对外表面与规模：

| 表面 | 位置 | 规模 |
|------|------|------|
| 核心库 | `mahjong-utils/src/commonMain` | 4,897 行 |
| 核心测试 | `mahjong-utils/src/commonTest` | 3,041 行 |
| JSON 入口 | `mahjong-utils-entry` | 771 行 |
| CLI | `mahjong-utils-cli` | 914 行 |
| Web API | `mahjong-utils-webapi` | 43 行 |
| Python / JS 绑定 | `python-lib` / `js-lib` | 2,856 / 2,133 行 |

已落地的新实现在 `rust/`：`mahjong-core`（4,317 行中的一半以上）与 `mahjong-variants`，62 个测试通过。

## Goals / Non-Goals

**Goals:**

- 单一规范实现（Rust），供 CLI、Python、Node/JS、Wasm 与 C ABI 复用。
- 牌集与和牌约束从通用算法抽离，新规则以数据接入。
- 日麻的牌张、副露、花牌与校验行为与冻结前实现等价。
- 花牌与缺字成为一等概念，且不污染形状算法。

**Non-Goals:**

- 不实现向听、和牌分解、番种与计分：见 `../shanten-analysis/` 与 `../hora-scoring/`。
- 不实现绑定与分发切换：见 `../binding-contract/`。
- 不实现补花摸牌的对局流程；本库只处理“已确定手牌 + 花牌集合”的分析。
- 不保留 Kotlin/Maven 分发，也不实现 JNI facade。
- 不追求与 Kotlin 内部类型一一对应；只保证公开契约等价。

## Decisions

### D1 工作区布局

```text
rust/
  Cargo.toml                 # workspace
  crates/
    mahjong-core/            # 规则无关：牌张、牌集、结构、形状算法、计分契约
    mahjong-variants/        # riichi / mcr / sichuan 规则与番种表
    mahjong-ffi/             # C ABI + JSON 协议（后续）
    mahjong-py/              # PyO3 + maturin（后续）
    mahjong-node/            # napi-rs（后续）
    mahjong-wasm/            # wasm-bindgen（后续）
    mahjong-cli/             # clap CLI（后续）
```

`mahjong-core` 不依赖任何第三方 crate，保证可在全部目标编译并便于嵌入。

### D2 核心分层与规则无关约束

`tile`（牌张身份）→ `catalog`（在局牌种与张数）→ `meld` / `hand`（结构）→ `variant`（规则）→ `shanten`（形状）
→ `decompose`（和牌分解）→ `score`（计分契约）。

核心算法 MUST NOT 按变体分支：搜索、校验、分解与计分只读 `Catalog` 与 `Variant` 的字段。
`mahjong-core` MAY 持有内置牌集与规则预设（`Catalog::{riichi,sichuan,mcr}`、`Variant::{riichi,sichuan,mcr}`、
`CatalogBuilder` 开关、`Variant::by_name` 名称解析）作为惰性数据与测试基准；新增变体 SHOULD 只增加数据，
不修改算法。D2 初稿要求“核心不得出现规则名称”，实现保留了预设构造与名称解析，偏离理由：算法层已无名称分支
（`score`、`shanten`、`decompose`、`view` 的非测试代码均不引用变体名），名称只出现在构造与注册处；把这些预设迁到
`mahjong-variants` 需要移动约 60 处调用点，列入后续规则注册表 change，不改变行为。

备选方案：在日麻路径上按规则加分支。否决原因是分支会扩散到搜索、校验、番种和计分四处，且无法表达国标选番。

`Variant` 声明手牌张数、副露上限、吃与花牌许可、是否支持定缺；定缺的死牌公式与进张语义见
`../shanten-analysis/design.md` 的 D6，计分引擎契约见 `../hora-scoring/`。

### D3 牌张编码保持既有布局，赤宝牌改用独立位

索引沿用 Kotlin：万 `0..9`、筒 `9..18`、索 `18..27`、字 `27..34`、花 `34..42`。
赤宝牌用独立的 `red` 布尔位，而不是 `num = 0`；文本仍输出 `0m` / `0p` / `0s`。
排序键为 `(花色, 数字 × 2 + 赤位)`，复现“赤五排在 5 与 6 之间”的顺序。

备选方案：重编为连续 42 种索引。否决原因是会破坏既有牌张文本与绑定镜像，收益仅为内部整洁。

### D3b 牌集声明粒度（已知限制）

`CatalogBuilder` 目前只支持“三门数牌全开或全关 + 是否含字牌 + 是否含花牌 + 统一每种张数”，
花色长度固定取 `Suit::rank_count()`（数牌 9、字牌 7、花牌 8）。rules-variant 规格要求“牌集声明各花色的长度”，
当前三套内置变体的行为正确，但无法表达“只含两门”“某花色 1–7”或“某花色 3 张、其余 4 张”。
新增这类变体前 MUST 扩展 `CatalogBuilder`（接受花色列表、每门长度与每种张数），并补对应场景；
本阶段记录为已知限制，不阻塞建模范围。

### D4 搜索使用稠密索引

`Catalog` 构建稠密索引：在局牌种连续排列，花牌排在最后，`search_len()` 标记搜索上界。
搜索只遍历 `0..search_len()`，缺字规则下不会访问字牌索引；剩余张数直接取 `copies`，不在局牌种为 0。

备选方案：保留 34 长度数组并用 0 张数屏蔽。否决原因是仍会遍历不存在的牌种，且无法表达“中间花色不在局”。

### D5 花牌走旁路通道

`Hand::flowers` 与计分上下文独立存放花牌。花牌不进入 `tiles`、不进搜索索引、不参与张数校验，
只在计分与校验阶段由规则读取。国标补花不占手牌位，因此这是唯一正确的建模。

备选方案：花牌作为第五门参与形状搜索。否决原因是花牌不能成面子，参与搜索只会放大状态空间并产生非法分解。

## Risks / Trade-offs

- **Maven/KMP 断裂**：已决议停止 Kotlin 分发，JVM/Native 消费者必须迁移到 Rust 绑定或停留在旧版本。
  风险由发布说明与迁移文档承担；绑定层切换见 `../binding-contract/`。
- **双实现漂移**：Kotlin 冻结后仍可能被误改。缓解方式是 CI 只跑 Rust，Kotlin 目录标注冻结。
- **花牌通道泄漏**：花牌必须始终走旁路，任何进入 `tiles` 或搜索索引的实现都是回归。

## Alternatives

| 方案 | 结论 |
|------|------|
| 只做 Kotlin 重构 | 成本最低、无分发断裂，但保留手写镜像与 V8 依赖，且无法表达国标选番 |
| Rust 核心 + JNI facade 保留 KMP | 消费者无感，但 facade 的平台矩阵维护成本高，已决议放弃 |
