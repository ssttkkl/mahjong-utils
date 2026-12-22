# Tasks: configurable-rule-differences

## 1. 思考

- [x] 1.1 阅读 `AGENTS.md`、`openspec/project-context.md`、`rules-variant`、`hora-scoring`、`cli`、
  `mcr-complete-support` 与 `DOMAIN_GLOSSARY.md`
- [x] 1.2 审计 `WinningHandOptions`、`SichuanRules` / `SichuanFans`、`McrEngine` 和 CLI 参数中
  已有的规则差异
- [x] 1.3 确认只配置已知变种内的差异，不通过配置新增牌集、形态或番型集合
- [x] 1.4 确认默认 preset 必须复现现有日麻/川麻行为；MCR 以 `mcr-complete-support` 为准
- [x] 1.5 确认本 change 不实现川麻血战结算、国标番种和完整牌局流程

## 2. 计划

- [x] 2.1 写 `proposal.md`、`design.md` 与五份 delta spec
- [x] 2.2 定义 `ConfigValue` / `OptionKind` / `RuleOptionSpec`（含 `available`）/ `RuleConfigPatch` / `ConfigError`
- [x] 2.3 定义 `RuleConfig` / `EngineConfig` / `RiichiConfig` / `SichuanConfig` / `McrConfig`
- [x] 2.4 固定选项 key、默认值、范围和说明；记录三变种选项矩阵
- [x] 2.5 明确与 `mcr-complete-support` 的依赖和未接线选项的 `UnsupportedOption` 行为
- [x] 2.6 记录推进顺序：配置契约 → 日麻 → 川麻 → CLI → 国标 → 回归归档

## 3. 任务拆分与一致性

- [x] 3.1 检查每个 requirement 都有可执行场景和测试
- [x] 3.2 检查 `rule-config`、`riichi-config`、`sichuan-config`、`mcr-config`、`cli`、
  `rules-variant` delta 范围一致
- [x] 3.3 检查默认值表与现有代码逐项一致
- [x] 3.4 检查结构选项白名单不会修改牌集、张数、形态和副露上限
- [x] 3.5 检查 CLI 旧命令、旧 JSON 和旧退出码不被改坏

## 4. 构建：配置契约

- [x] 4.1.1 先写失败测试：key 唯一、类型、默认值、范围、枚举列表
- [x] 4.1.2 实现 `ConfigValue`、`OptionKind`、`RuleOptionSpec`、`ConfigError`
- [x] 4.1.3 实现 `RuleConfigPatch` 的 preset 解析、逐项覆盖和原子失败
- [x] 4.1.4 实现 `RuleConfig` 的 `validate`、`specs`、`effective`（按 key 排序）
- [x] 4.1.5 实现 `RuleConfig::by_preset`、`id` 和未知 preset 错误
- [x] 4.1.6 加 schema、覆盖、越界、类型错误、确定性、导出重建测试

## 5. 构建：日麻适配

- [x] 5.1.1 先写失败测试：`RiichiConfig::default()` 与 `WinningHandOptions::DEFAULT` 八字段相等
- [x] 5.1.2 实现 `RiichiConfig` 与 `WinningHandOptions` 双向映射
- [x] 5.1.3 将 `riichi.*` 八个 key 接入现有日麻分析路径
- [x] 5.1.4 接入日麻结构选项：`min_fan`、`allows_chi`、`requires_lack_suit`、
  `seven_pairs_allows_quad`
- [x] 5.1.5 加食断、切上、累计/多倍/复合、连风雀头、青天井、无役和牌回归
- [x] 5.1.6 跑既有 `parity_*` 和 `riichi` 测试，断言默认数值不变

## 6. 构建：川麻适配

- [x] 6.1.1 先写失败测试：默认 `SichuanConfig` 与现有 `SichuanRules` / `SichuanFans` 逐字段相等
- [x] 6.1.2 实现 `SichuanConfig` 映射 base、cap、self_draw_fan、gen_fan 和 11 个番值
- [x] 6.1.3 实现 `SichuanKongRules` 与直杠/补杠/暗杠配置
- [x] 6.1.4 接入川麻结构选项：`min_fan`、`allows_chi`、`requires_lack_suit`、
  `seven_pairs_allows_quad`
- [x] 6.1.5 加番值覆盖、封顶、自摸、根、杠分和默认数值对拍测试
- [x] 6.1.6 明确不实现血战结算；相关字段和命令不进入本 change

## 7. 构建：CLI 与 MCR

- [x] 7.1.1 先写失败测试：`--rule-preset`、`--rules`、preset/variant 不匹配
- [x] 7.1.2 实现版本化 JSON、未知字段/未知 key/越界/版本错误
- [x] 7.1.3 实现 `rules --json`：preset 列表、schema、默认值、`engine_available`
- [x] 7.1.4 实现 `rule_config` additive 回显和配置优先级
- [x] 7.1.5 加旧日麻命令、旧 JSON、退出码回归
- [x] 7.2.1 先写失败测试：`mcr-official` 可加载，`min_fan` 接线，未实现选项返回 `UnsupportedOption`
- [x] 7.2.2 实现 `McrConfig` schema、`availability` 标记和 `structural.min_fan` 映射
- [x] 7.2.3 记录 MCR 未接线选项和 `UnsupportedOption` 行为，交由 `mcr-complete-support` 接线（行为由 `tests/mcr_config.rs` 固定：配置层不改变 MCR 引擎结果）

## 8. 审查、测试与 QA

- [x] 8.1 规则复核：默认值、结构白名单、日麻/川麻选项语义
- [x] 8.2 工程复核：schema、patch 原子性、错误路径、CLI 优先级
- [x] 8.3 契约复核：公开类型、JSON、旧命令兼容
- [x] 8.4 最终 diff 复核：规格、词表、README、测试与代码一致
- [x] 8.5 `cargo test --workspace`
- [x] 8.6 `cargo fmt --all --check`
- [x] 8.7 `cargo clippy --all-targets -- -D warnings`
- [x] 8.8 `openspec validate --all --strict`
- [x] 8.9 `openspec doctor`
- [x] 8.10 `git diff --check`
- [x] 8.11 记录 `HEAD`、命令、结果、时间、残余风险和独立复核结论

  验证证据（2026-12-22，分支 `grumpy-camel`，各步提交见 git log）：
  - `cd rust && cargo test --workspace`：24 个测试二进制全绿，共 297 个测试通过；
  - `cargo fmt --all --check` 通过；`cargo clippy --all-targets -- -D warnings` 通过（退出 0）；
  - `openspec validate --all --strict`：11 项全过；`openspec doctor` 正常；`git diff --check` 干净；
  - 默认对拍：`RiichiConfig::default().to_options() == WinningHandOptions::DEFAULT`、
    `SichuanConfig::default().to_rules() == SichuanRules::default()`、三个 preset 的
    `effective()` 与 `Variant` 结构字段逐项相等，既有 `parity_*` / `riichi` / CLI 回归全绿；
  - 独立复核结论：默认 preset 逐项复现现有日麻/川麻行为；配置只改声明字段，算法无变种名分支；
    MCR 未接线选项覆盖返回 `UnsupportedOption`，不接 MCR 引擎；残余风险见 9.6。

## 9. 发布与反思

- [x] 9.1 记录版本影响：本次不发布、不触发 Release（工作区仍为未发布的 0.1.0，无版本 bump、无 tag）
- [x] 9.2 记录回滚顺序：CLI → 配置层 → 日麻 → 川麻 → MCR（各步独立提交，可按提交粒度回退；默认 preset 与旧入口行为逐项对拍，回退不丢数据）
- [x] 9.3 检查未取得授权的 push/Release 不执行
- [x] 9.4 记录默认值对拍和配置键稳定性的防复发测试
- [x] 9.5 复盘 `RuleConfig` 是否应独立 crate，或保持 `mahjong-variants` 子模块
- [x] 9.6 记录川麻血战结算和国标引擎作为后续独立 change（川麻血战/血流结算、查花猪、查大叫、退税、呼叫转移另开 change；MCR 花牌、无番和、可选杠番由 `mcr-complete-support` 接线）
