## 1. 思考

- [x] 1.1 阅读 `openspec/project-context.md`、四个主规格与现有 Kotlin 实现，确认规则假设的分布：编码、搜索空间、固定表、张数校验、单一最优解、日麻专用番符。
- [x] 1.2 量化改造面：核心 4,897 行、核心测试 3,041 行、entry 771 行、CLI 914 行、webapi 43 行、Python 2,856 行、JS 2,133 行。
- [x] 1.3 确认三种规则的结构差异：国标 144 张含花牌、81 番种、8 番起和、不重复原则；川麻 108 张、无字牌、定缺、血战结算；日麻为现有实现。
- [x] 1.4 确认实现载体：Rust 1.100 可用，`mahjong-core` 无第三方依赖，可在全部目标编译。

## 2. 计划

- [x] 2.1 编写 proposal：动机、范围、非目标、能力清单、影响与迁移。
- [x] 2.2 编写 delta specs：新增 `rules-variant`，修改 `tile-model`；`shanten-analysis`、`hora-scoring`、`binding-contract` 已于 2026-12-22 拆分为独立 change。
- [x] 2.3 编写 design：分层、编码、花牌旁路、牌集参数化；定缺公式、番种数据化、全候选、引擎契约与绑定策略随内容迁移。
- [x] 2.4 决议：Rust 库为唯一公共 API，Kotlin 冻结为基线，性能门禁取消；已回写 proposal 与 design。

## 3. 任务拆分与一致性

- [x] 3.1 确认能力 delta 与实现任务在同一 change 内闭合，不再拆分行为变更与实现变更。
- [x] 3.2 运行 `openspec validate --all --strict` 与 `openspec status`，确认 artifacts 无矛盾表述。
- [x] 3.4 在 `openspec/project-context.md` 增补 Rust 工程约定：核心零依赖、`Result` 边界、禁止 panic 跨 FFI、格式化与 clippy 门禁；同时把“Kotlin 核心是事实源”改为“Rust 是事实源、Kotlin 冻结为基线”，并允许核心持有内置牌集/规则预设。

## 4. 构建

### S0 牌集与编码

- [x] 4.1 失败测试：108 张、无字牌牌集下进张不含字牌；见 `crates/mahjong-core/tests/baseline.rs`。
- [x] 4.2 `Catalog`：索引空间、花色长度、字牌数、每种张数、派生分类；见 `crates/mahjong-core/src/catalog.rs`。
- [x] 4.3 搜索空间改由牌集提供（稠密索引 + `search_len`），不再使用 `3 * 9 + 7` 与 `begin / 9..2`。
- [x] 4.4 幺九、三元、风、花由牌集派生，`TILE_CLING` 不再需要。
- [x] 4.5 进张剩余张数取牌集声明的张数，缺字牌种为 0。
- [x] 4.6 牌张索引保持 `0..33` 布局，花牌追加 `34..41`；赤宝牌改用独立 `red` 位，文本仍为 `0m`。

### S1 花牌与规则

- [x] 4.7 花牌测试：`1f`–`8f` 往返、`0f` 非法、花牌不进面子/搭子/进张、不计入张数。
- [x] 4.8 `Hand::flowers` 旁路通道；规则声明是否允许花牌，非法输入报 `FlowersNotAllowed`。
- [x] 4.9 `Variant`：手牌张数、副露上限、起和番、是否允许花牌与吃。
- [x] 4.10 校验改为读取规则与牌集，不再硬编码 13/14 张、4 组、4 张。

### S2 规则注册

- [x] 4.23 `Variant::by_name` 注册表；未实现模式返回 `Unsupported` 错误。

## 5. 审查

- [x] 5.1 建模复核（独立复核上下文，HEAD `cd48ef4`）：第一轮 5 blocking、6 major、13 minor。
  已修复 B1（花牌经 `Hand::new` 进入 `tiles`）、B2（`Meld::tiles` 对非法顺子静默截断，改为 `Result`）、
  B3（川麻“必须定缺”无字段，新增 `requires_lack_suit`）、B4（三元/风未由牌集派生，新增
  `Catalog::{is_dragon,is_wind,dragon_kinds,wind_kinds}`）、M1（杠按 4 张计导致 14 张规范手牌被拒，
  新增 `Hand::normalized_tile_count`）、M2（`u8` 计数溢出，改 `u16` 饱和累加）、M4（`expect`）。
  m9（`Decomposition::pair` 与 `is_open_meld` 越界 panic）补 `# Panics` 与 `debug_assert`；
  B5（`Catalog` 稠密下标访问）采文档化 panic 契约，并在 `binding-contract` 侧要求入口先 `dense()` 校验。
  第二轮复核确认 B1–B4、M1/M2/M4 闭环；剩余项见 6.5。
- [x] 5.2 工程复核：`mahjong-core` 零第三方依赖；公开分析路径的 panic 仅剩“调用方违反稠密下标契约”，
  已在 `# Panics` 与 design D2 声明；错误类型覆盖非法输入、非法副露、超限张数与非法定缺。
- [x] 5.4 最终 diff 复核：改动限于 `rust/`、`openspec/`、`AGENTS.md`、`DOMAIN_GLOSSARY.md`、`.agents/skills/`；
  Kotlin 源码未改，`docs/` 未手工编辑。

## 6. 测试与 QA

- [x] 6.1 `cargo test`：62 个测试通过（核心 26 单元 + 8 基线 + 14 建模，日麻 5、国标 5、川麻 4）。
- [x] 6.4 `cargo fmt --all --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`、`git diff --check` 全部通过；
  `openspec validate --all --strict` 9/9 通过，`openspec doctor` 正常。
- [x] 6.5 残余风险：
  1. 牌集声明粒度不足（D3b）：无法表达花色子集与自定义长度，新增此类变体前必须扩展 `CatalogBuilder`。
  2. 规则预设构造留在 `mahjong-core`（D2 偏离已记录），迁移到 `mahjong-variants` 列入后续规则注册表 change。
  3. 赤宝牌物理张数未约束（`pon(0p)` 可通过），属牌具建模，随计分 change 处理。
  4. `MeldSlot::tiles()` 仍为不可失败展开，`MeldSlot` 字段公开；非法手工构造在 release 下可产出花牌面子。
     正常 `hora_shapes` 输出不受影响，随 `hora-scoring` change 收口。
  5. `Error::Unsupported` 同时表示“规则未实现”和“不构成和牌形”，错误码拆分归 `binding-contract`。
  6. 性能未优化、国标 3 个番种缺失、川麻桌面结算缺失、绑定层未开始；均属其他 change。

## 7. 发布

- [x] 7.1 建模范围不单独发布；随 `mahjong-core` 版本线发布，渠道切换见 `../binding-contract/`，本 change 无发布动作。

## 8. 反思

- [x] 8.1 沉淀可复用结论：牌集稠密索引、花牌旁路与规则描述分层；校验与张数统计必须区分“物理张数”与
  “规范化张数”，否则杠会把合法手牌判为超限；可失败展开（`Result`）优于静默截断。
