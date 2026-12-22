# Mahjong Utils Agent 工作流

本仓库的代码改动采用 **OpenSpec + 仓库自有工作流**。`AGENTS.md` 是变更流程、审查、验证和外部写授权的唯一规则；
`openspec/project-context.md` 是跨变更的算法、平台与契约工程原则；`openspec/specs/` 是当前行为的唯一事实源；
`DOMAIN_GLOSSARY.md` 是领域术语与命名的唯一来源。
纯文档、术语和 Agent 约定改动不创建 OpenSpec 变更。`CLAUDE.md` 是本文件的符号链接，修改 Agent 约定时只编辑本文件。

所有门禁均为强约束。任务持续推进，直到完成、缺少关键决策、外部授权或必需环境条件。

## 需求澄清门禁

- 每项变更在开始实施前 MUST 显式调用 `grill-me` 技能，由它加载 `grilling` 执行逐轮访谈，直到目标、范围、非目标、
  具体内容、验收标准、边界条件和关键风险明确。`grill-me` 是用户入口，`grilling` 是实际访谈技能；Vibe 使用 `skill` 工具，
  Codex / Claude / OpenCode 使用各自入口（如 `$grill-me`），不得把技能名当作 shell 子命令，也不得以 `command -v` 判断可用性。
- 访谈 MUST 覆盖：受影响的麻将规则语义、是否触及牌张记法或序列化字段、Rust 公共 API 与主规格 delta、
  是否需要迁移与版本策略、最小验证集合与验收牌例。澄清不能以自行推测或简短确认替代。
- 事实由执行者自查（`rust/`、`openspec/specs/`、`openspec/changes/`、测试与构建命令），只有决策交给用户；
  不得把可查证的仓库事实当作问题抛给用户。
- 澄清结论 MUST 写入对应 OpenSpec `proposal.md`、`design.md`、`tasks.md` 或目标文档。纯文档改动将结论直接写入目标文档即可。
- 若仍存在会改变范围、规则语义或验收标准的歧义，MUST 暂停实施并向用户提出具体问题。
- 只读排查、查询状态和只读验证不属于实施变更，不受本门禁限制。

## 工具边界

- 环境必须提供 OpenSpec CLI `1.7.0+` 与 Node.js `20.19.0+`；接入或升级后以 `openspec --version` 确认。
- OpenSpec 技能（`openspec-propose`、`openspec-explore`、`openspec-apply-change`、`openspec-update-change`、
  `openspec-sync-specs`、`openspec-archive-change`）由运行时技能机制调用：Vibe 使用 `skill` 工具，
  Codex / Claude / OpenCode 使用各自入口。不得把技能名当作 shell 子命令，也不得以 `command -v` 作为技能可用性的判据。
- 项目自有技能（`grill-me`、`grilling`、`domain-glossary`、`chinese-documentation`）以 `.agents/skills/` 为唯一来源；
  `.vibe/skills/`、`.codex/skills/`、`.claude/skills/`、`.opencode/skills/` 下的同名条目是指向它的符号链接。
  新增或修改技能只改 `.agents/skills/`，不得在各运行时目录各存一份副本。
- 代码改动 MUST 提交相应的 `openspec/`、`.vibe/skills/openspec-*`、`openspec/specs/` 与 `openspec/changes/` 记录。
- `docs/` 是 `./gradlew dokkaGfm` 的生成物，不得手工编辑；KDoc 与生成任务才是事实源。

## 变更分级

以下分级适用于包含代码改动的变更。分级只调整八阶段的深度，不降低算法正确性、契约兼容性或可回滚性。
分类存疑时使用 A 类。

| 等级 | 适用条件 | OpenSpec 与最小验证 |
|------|----------|--------------------|
| A：完整变更 | 规则语义、牌张或编码、向听与和牌算法、番种与计值、公共 API 或序列化契约、多平台源集、依赖边界、发布与构建流程，或超过 3 个独立模块。 | 完整 change：`explore → propose → validate → apply → archive`；受影响测试、完整回归、多平台编译、跨绑定契约检查、`git diff --check`、序列化兼容检查和独立复核。 |
| B：轻量变更 | 既有架构内的局部能力，不改变规则语义、编码、公开契约、序列化形态或依赖。 | 小型 change 记录目标、非目标、验收、受影响文件、风险和证据；受影响测试、相称编译和 `git diff --check`。 |
| C：局部缺陷修复 | 根因明确、恢复既定行为，且少量回归测试可以证明。 | 最小 change；先复现并写失败回归测试，再作最小修复；新增回归测试、受影响测试和相称编译。 |

根因不明、同一修复连续失败 2 次，或涉及牌张编码、序列化判别字段、公开 API、多平台源集、依赖、发布流程、
规则解释变化时，升级为 A 类。

## 八阶段强度矩阵

所有包含代码改动的 A/B/C 变更按「思考、计划、任务拆分与一致性、构建、审查、测试与 QA、发布、反思」组织；
每个阶段在 `tasks.md` 记录动作、结论或不适用理由。B/C 可以合并相邻轻量动作，但必须保留八阶段、测试先行、
审查、验证证据与外部写授权。发现新需求、架构决策、规格缺口或阻断性 finding 时，Flow-Back 到最近正确的阶段和 artifact。

| 阶段 | A：完整变更 | B：轻量变更 | C：局部缺陷修复 |
|------|-------------|-------------|-----------------|
| 1. 思考 | 阅读项目上下文、主规格、active changes、词表、代码和测试；使用 `openspec-explore`；有取舍或范围疑问时用 `grill-me` 完成逐轮澄清；确认规则语义与现有行为基线。 | 阅读受影响规格、代码和测试，记录目标、非目标、风险与不升级理由。 | 确认根因、既定行为和复现路径；根因不明则升级 A。 |
| 2. 计划 | 完整 proposal、delta spec、design；覆盖场景、失败模式、兼容、回滚、平台与绑定影响。 | 小型 change 记录验收、受影响文件、实现选择和风险；新架构决策补充 design。 | 记录缺陷、预期行为、最小修复边界和非目标；出现取舍或需求解释则升级。 |
| 3. 任务拆分与一致性 | 任务覆盖每项 requirement、场景、失败测试、实施、审查和验证，并检查 artifacts 一致性。 | 覆盖验收、失败测试、最小实现、范围复核和验证。 | 先安排失败回归测试，再安排最小修复、复核和验证。 |
| 4. 构建 | 在独立 feature 分支或 worktree 中按 tasks 实施；每项测试先失败再转绿。 | 在隔离 worktree 小步实施；先失败测试再转绿。 | 以失败回归测试驱动最小修复，只恢复既定行为。 |
| 5. 审查 | 规则/算法、工程、契约兼容和最终 diff 必做；安全与发布视角按风险触发。 | 范围化 diff 必做，其他视角按改动触发。 | 复核根因、修复边界与回归风险。 |
| 6. 测试与 QA | OpenSpec 校验、完整回归、多平台编译、跨绑定契约、范围化术语核对和全部适用专项检查。 | 受影响测试、相称编译和 `git diff --check`。 | 新增回归测试、受影响测试和相称编译。 |
| 7. 发布 | 记录发布准备、版本与渠道影响、回滚和观察项。 | 记录交付证据；发布时补充相称回滚信息。 | 记录验证证据；发布时升级到相称强度。 |
| 8. 反思 | 在里程碑、发布或重复失败后沉淀改进。 | 出现可复用决策、风险或重复问题时沉淀。 | 记录防复发测试或规则；重复问题触发升级。 |

## 规则与算法正确性门禁

- 算法或规则改动 MUST 以具体牌例表达：牌张输入、副露、和牌张、期望向听数 / 和牌形 / 番种 / 番符 / 点数。
- 已有牌例回归 MUST 保持通过。不得为了让新牌例通过而放宽既有断言；确需变更既有期望时，必须在 `proposal.md`
  说明规则依据，并在 `tasks.md` 记录旧值与新值。
- 分解类改动 MUST 证明完备性：列出该形状的全部合法分解，而不是只覆盖一个最优解。测试至少包含一个存在多种分解、
  且不同分解给出不同番种的牌例。
- 向听类改动 MUST 覆盖：听牌、一向听、退向打法、暗杠候选、已用满四张的进张排除，以及 `structural_distance`
  与 `distance` 的差异。
- 计值改动 MUST 覆盖：门前 / 副露的番数差异、役满替代、宝牌计入条件、符数构成和庄闲 / 荣和自摸的点数。
- 参考表（番种、役种、符、点数）MUST 在代码中保持单一来源；测试不得复制一份独立常量表来绕过实现。

## 多平台编译门禁

- 共享源集改动 MUST 至少通过 `./gradlew :mahjong-utils:jvmTest`；触及 `commonMain` 时还必须编译本机可用的其他目标。
- 涉及平台专属 API 时 MUST 全矩阵验证：`jvm`、`js`、`wasmJs`、`wasmWasi` 和 Native 目标；本地工具链缺失时，
  在 `tasks.md` 记录未跑目标和准确补跑条件，不得声称已通过。
- 不得在 `commonMain` 引入 `java.*`、Node API、平台 IO、平台随机数或平台默认字符集依赖。
- 新增依赖 MUST 在 `design.md` 说明必要性、目标平台可用性和对产物体积的影响。

## 跨绑定契约门禁

- 触及 `mahjong-utils` 公共模型或结果类型时 MUST 同步评估：`mahjong-utils-entry` 的 DTO、`python-lib/mahjong_utils/models/*`、
  `js-lib/src/models/*`、CLI 输出和 web API 响应。
- 同一牌例 MUST 在可运行的绑定上产出等价结果；无法运行时记录未覆盖的绑定和补跑条件。
- 新增 entry 方法 MUST 同时更新 web API 的可调用性、Python 与 JS 的封装和类型声明，并在 `tasks.md` 登记。
- 错误语义 MUST 保持一致：错误码、HTTP 状态、异常类型和消息字段不得在绑定间漂移。

## 序列化与兼容门禁

- 改动牌张字符串、`Meld` / `MeldSlot` / `PartialSet` 文本编码或 JSON 判别字段时 MUST 提供往返测试和旧样本兼容测试。
- 新增可选字段 MUST 保持旧 JSON 可反序列化；删除或重命名字段按破坏性变更处理，并在 `proposal.md` 给出迁移路径。
- `python-lib/tests/` 与 `js-lib/src/**/*.spec.ts` 中已有的编码断言是兼容基线，MUST 保持通过。

## 发布门禁

- 版本变更使用 `python3 update-version.py X.Y.Z` 同步 Gradle、Python 与 JavaScript 版本；不得复用已发布版本。
- 发布准备 MUST 记录：受影响渠道（Maven Central、npm、PyPI、CLI 可执行文件、容器）、产物差异和回滚方式。
- `proposal.md` 命中公开 API 或序列化契约时，`tasks.md` 必须包含发布前兼容性核对项。
- 不得在未获授权时触发 GitHub Release、tag、发布工作流或任何外部写入。

## OpenSpec 事实源与回写

- `openspec/project-context.md` 定义工程原则；`openspec/specs/<capability>/spec.md` 定义当前行为；
  `openspec/changes/<name>/` 定义未完成变更；`openspec/changes/archive/YYYY-MM-DD-<name>/` 保留完成变更的审计记录。
- `proposal.md` 记录价值、范围、非目标和验收；delta spec 记录行为变化；`design.md` 记录架构、算法、
  平台差异、接口、风险和回滚；`tasks.md` 记录阶段、实施、审查、验证与发布准备。
- 代码改动导致需求、规则语义、架构、编码或契约变化时，先更新相应 artifact 再实施。纯实现细节只更新 design、tasks 或代码。
- 新能力使用 `openspec-propose`；当前 active change 变更范围、验收或规则语义时使用 `openspec-update-change`。
  `MODIFIED` delta requirement MUST 包含完整更新后的 requirement 和场景。
- 归档前 MUST 同步 delta 到主规格，并运行 `openspec validate --all --strict` 与 `openspec doctor`。

## 审查与验证证据

- 规则/算法复核检查规则依据、分解完备性、边界牌例和数值正确性；工程复核检查边界、数据流、失败模式、
  兼容、回滚、测试和复杂度；契约复核检查多平台编译、跨绑定等价和序列化兼容；最终 diff 复核检查 artifact 偏离、
  遗漏测试和回归。安全复核在涉及入口解析、web API 或依赖时触发。
- 审查由独立复核上下文、人工或可用辅助工具完成。每次在正式 artifact 记录范围、覆盖风险、按严重级别排序的 finding、
  采纳 / 拒绝或延期理由及回写位置；阻断性 finding 修复后重新复核。
- 在 `tasks.md` 记录实际命令、结果、当前 `HEAD`、比较基线、执行时间、未解决风险和审查结论。
  未运行项 MUST 记录不适用原因、残余风险与准确补跑条件；`HEAD`、目标分支或依赖变化后重跑受影响验证。

## 开发节奏与外部写授权

- 默认按可验证、范围明确的小步推进代码、测试、规格、文档和配置；每完成一个语义聚焦的小步，就在相称检查通过后尽快提交。
- 只有在用户明确授权当前仓库和目标分支的提交 / 推送后，执行者才可以进行对应的 `commit` 和 `push`；
  每次提交前必须检查 `git status`、`git diff --check` 和受影响验证。
- 该授权仅覆盖同一仓库、同一目标分支的提交和推送；目标改变、用户撤回授权，或需要 PR、合并、部署、
  发布（Maven / npm / PyPI / 容器）和任何第三方写入时，必须重新确认。范围外改动必须拆分或请求确认。
- 未获授权时保留工作树与验证证据；`openspec archive` 只整理仓库内记录，不代表发布授权。

## 中文术语与文案

- 修改文档、注释、KDoc 或程序文案时，先使用 `domain-glossary` 技能读取 `DOMAIN_GLOSSARY.md`、主规格、active change 与代码上下文；
  新概念、语义变化或歧义先更新词表，再改目标文本。随后按 `chinese-documentation` 技能复核本次适用文本。
- 新增或重写的文档、注释、KDoc 与程序文案使用中文；代码标识符、字段、参数、枚举、协议字面量和牌张记法保持原样并使用反引号。
- 牌张记法统一：`1m`–`9m` 万、`1p`–`9p` 筒、`1s`–`9s` 索、`1z` 东 … `7z` 白、`0m` / `0p` / `0s` 赤五、
  `1f`–`8f` 花牌。变体专属记法不得跨变体复用。
- 术语以 `DOMAIN_GLOSSARY.md` 为唯一命名来源；本阶段固定用词：门清、副露、面子、搭子、雀头、向听、进张、改良、番、符、
  役种、番种、宝牌、赤宝牌、庄家、闲家、定缺、缺一门、牌集、和牌形态。
  新增术语或语义变化 MUST 先确认既有用法，更新词表后再在对应规格或设计中定义。
