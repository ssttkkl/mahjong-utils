# Proposal: multi-variant-support

## Why

当前实现对日麻规则是硬编码的，牌集、和牌形、番种和计值都写在算法与模型内部，无法在不破坏既有语义的前提下接入其他麻将模式：

- `Tile.MAX_TILE_CODE = 3*10+7` 与 `TileType` 的四门枚举固定了 34 种牌，没有花牌；
- `RegularHandSearcher` 用 `3*9+7` 作为牌张索引空间，并用 `begin/9..2` 限定三门的顺子枚举；
- `TILE_CLING`、`Tile.allYaochu` 是固定表，无法随规则变化；
- 进张剩余张数把每种牌默认为 4 张，缺字规则下会给出字牌进张；
- `Hora.kt` 用 `maxBy { han * 1000 + hu }` 只保留一个解，无法表达国标“不重复原则下取最大权和”；
- `CalcYaku` / `CalcHan` / `CalcHu` 的门清、役满、符数语义只适用于日麻，国标没有符，川麻不是加和。

国标需要 144 张（含 8 张花牌）、81 个番种、8 番起和和不重复原则；川麻需要 108 张、缺门定缺和血战到底的桌面级结算。
两者都无法通过在现有日麻路径上加分支实现。

同时确认：**用 Rust 承载重构后的核心**，理由不是“更快”，而是：

1. **一套实现，多种绑定。** 当前 Python 与 JS 是手写镜像（`python-lib` 2,856 行、`js-lib` 2,133 行、entry 771 行），
   每次模型变更要同步三处；PyO3、napi-rs、wasm-bindgen 与 C ABI 可以让镜像层大幅收缩。
2. **Python 绑定当前依赖 V8。** `python-lib` 通过 `mini-racer` 在进程内加载 Kotlin/JS 构建产物执行，
   打包体积、启动时间和线程模型都受制于这一层。
3. **CLI 分发。** 现在按 5 个目标交叉编译 Kotlin/Native；Rust 的交叉编译工具链更成熟，产物体积更小。
4. **规则建模。** 牌种、花色、和牌形态可以用 `enum` 穷尽匹配，面子与搭子不需要 value class 的整数打包技巧。

**决议（2026-12-22）：Rust 库是唯一的公共 API。** Kotlin/Maven/KMP 分发不再对外，Kotlin 源码保留在仓库作为
行为参考与回归基线，但不再新增能力、不再发布。JNI facade 与 cinterop 方案取消。

## What Changes

### 行为

- 引入牌集描述与规则描述，牌张、面子、手牌与校验上限从规则读取参数，不再读固定常量。
- 牌张模型增加花牌种类，并把花牌建模为不参与形状的附加牌通道；缺字由牌集声明，不进手牌。
- 手牌张数、副露上限、是否允许吃、是否允许花牌、是否支持定缺由规则声明。
- 未注册的规则模式明确失败，不回退到日麻语义。

### 实现

- 新增 `rust/` Cargo 工作区，作为唯一实现与公共 API。
- `mahjong-core`：牌张、牌集、面子、手牌、规则描述。
- `mahjong-variants`：日麻、国标、川麻三套规则的牌集与约束描述。
- Kotlin 侧冻结：保留源码与测试作为行为基线，停止发布 Maven 工件。

## Capabilities

### New Capabilities

- `rules-variant`: 规则描述、牌集描述与模式注册，定义“一种麻将规则”由哪些部分构成，以及未实现规则的失败方式。

### Modified Capabilities

- `tile-model`: 增加花牌种类；牌种分类改由牌集派生；花牌明确不参与形状构造。

## Impact

- 新增 `rust/` 工作区；Kotlin 各模块冻结，不再发布。
- 受影响分发渠道：Maven Central 停止更新；其余渠道切换见 `../binding-contract/`。
- 已完成的可验证部分：62 个测试通过，其中牌集、副露、花牌、定缺与含杠张数的建模用例 14 个；
  136 / 108 / 144 张牌集与每种牌张数一致。
- 破坏性 API 变更（crate 尚未发布，无迁移成本）：`Meld::tiles`、`Hand::all_tiles`、`Hand::used_counts`
  改为返回 `Result`；`Hand::used_counts`、`Hand::concealed_counts` 与 `Catalog::initial_counts`
  改为 `u16` 口径；`Variant` 新增 `requires_lack_suit`，`Hand` 新增 `normalized_tile_count` 与
  `extend_flowers`，`Catalog` 新增 `is_dragon`、`is_wind`、`dragon_kinds`、`wind_kinds`。

## 拆分

本 change 只保留基本建模。拆分前混在同一 change 的内容移出如下：

| change | 范围 | 迁移的设计决策 |
|--------|------|----------------|
| `../shanten-analysis/` | 向听、进张、定缺死牌、性能基准 | D6、D12 |
| `../hora-scoring/` | 和牌分解、全候选、番种数据化、三套计分引擎 | D7、D8、D9、D11 |
| `../binding-contract/` | C ABI、Python、Node/Wasm、CLI、Web API、迁移收尾 | D10 |

## 已决议

1. **公共 API**：只保留 Rust 库。Kotlin 冻结为行为基线，Maven/KMP 分发停止。
2. **迁移节奏**：一次性迁移到 Rust，保留 Kotlin 源码与测试用于对照，不做双发布。
3. **性能**：门禁取消，优先完成功能；基准数据继续记录。

