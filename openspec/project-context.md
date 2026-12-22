# Mahjong Utils 项目上下文

本文是 OpenSpec 变更共享的工程约束。它约束所有 `openspec/changes/`，不替代具体能力的主规格；能力行为以
`openspec/specs/` 为准。变更流程、分级、审查和外部写授权以根目录 `AGENTS.md` 为唯一来源，
术语以 `DOMAIN_GLOSSARY.md` 为准。

## 不可妥协的原则

### 规则语义与算法正确性

- 牌张、面子、向听、和牌分解和番种计值都是可验证的领域规则。任何改动 MUST 能用具体牌例说明输入、期望输出和判定依据。
- 算法结果 MUST 确定：相同输入产生相同输出，包括集合与映射的稳定顺序。不得依赖 `HashMap` 迭代顺序、时间、随机数或平台。
- 向听搜索、和牌分解和番种枚举属于热路径。复杂度或常数因子的退化 MUST 在 `design.md` 记录并给出可比较的基准。
- 不得为了让某个牌例通过而调整判定逻辑；先确认规则定义，再改代码和测试。
- 参考数据和规则表（番种、役种、点数表）MUST 可追溯：每个取值都能对应到公开规则来源或项目内既有测试。
- 规则差异 MUST 用数据表达：核心算法（搜索、校验、分解、计分）MUST NOT 按变体名称分支。
  `mahjong-core` 可以持有内置牌集与规则预设（`Catalog::riichi`、`Variant::riichi`、`Variant::by_name`）
  作为惰性数据与测试基准；新增变体 SHOULD 只增加数据。迁移预设到 `mahjong-variants` 属后续变更。

### 依赖与平台边界

- `mahjong-core` MUST 保持零第三方依赖；`mahjong-variants` 只允许依赖同工作区的核心 crate。
- 核心 MUST NOT 引入文件系统、时钟、随机数、线程、网络或平台 IO；分析入口是纯函数，错误通过 `Result` 返回。
- 核心 MUST 能在已声明目标编译；跨平台分发由 Rust 工作区自身承担，未安装的目标记录补跑条件，不得声称已通过。

### 公共 API 与 CLI 契约

- Rust 库是语义事实源与唯一公共 API；`mahjong-cli` 是唯一可执行入口。
- CLI 只做参数解析、调用与渲染，MUST NOT 自行实现、补齐或修补核心规则。
- 同一牌例在库测试与 CLI 输出中 MUST 给出等价数值；CLI JSON 字段 MUST 与库字段同名，或保留明确的映射测试。
- 错误语义 MUST 稳定：CLI 退出码、`error.kind` 与消息不得随入口漂移，也不得退化为空结果。

### 序列化与 API 兼容

- 牌张记法 `1m`、`0p`、`5z`、`0m`（赤五）、`1f`（花牌）是公开契约；Rust `Tile` 的文本往返 MUST 保持既有形态。
- CLI 的 `{"command","variant","ok","data"}` 与失败对象 `{"command","variant","ok","error"}` 是公开契约，MUST 保持稳定。
- 破坏性变更 MUST 在 `proposal.md` 写明迁移路径和版本策略，并在 `design.md` 说明受影响入口与回滚方式。
- Rust 公共类型改名、字段增删、CLI 参数改名或错误类型变化按破坏性处理，必须在 change 中显式声明。

### 测试基准与验证证据

- 可执行行为、算法、编码和公开契约变更 MUST 先有能因目标行为缺失而失败的自动化测试。
- 测试 MUST 覆盖正常、边界和错误路径；算法改动 MUST 保留既有已知牌例回归。
- 交付前 MUST 记录当前 `HEAD`、比较基线、实际命令、结果和未覆盖风险。不得用计划或推测替代验证证据。
- 性能只记录基准，不作为功能门禁；未能在本地运行的目标 MUST 记录为未完成项和准确补跑条件。

### 文档与生成物

- `README.md`、`README-zh.md` 与 `rust/README.md` 面向使用者，属于公开说明，改动需要与实现同步；
  `rust/README.md` 的状态表必须反映当前实现与已知限制。
- 注释与文档使用中文，牌张记法统一为 `1m`、`5p`、`1z`（东）、`0m`（赤五万）、`1f`（春）。

## 变更流程

变更分级、升级条件、八阶段强度、审查视角、验证证据和外部写授权以根目录 `AGENTS.md` 为唯一来源。
本文件只定义跨变更工程原则；每个 OpenSpec change 必须按其风险遵守这些原则并在相应 artifact 中留下证据。

## OpenSpec 工作约定

- `openspec/specs/` 是当前行为的唯一规格事实源，按能力目录组织。
- `openspec/changes/<name>/` 是未完成变更，至少包含 `proposal.md`、`specs/<capability>/spec.md`、`design.md` 和 `tasks.md`。
- `openspec/changes/archive/YYYY-MM-DD-<name>/` 是已完成变更的审计记录；归档前必须把 delta 同步到主规格。
- 主规格写行为合同：使用 `### Requirement:` 和 `#### Scenario:`，每条 requirement 至少有一个可验证场景，使用 `MUST` 或 `SHALL`。
- 设计细节进入 `design.md`，执行顺序进入 `tasks.md`；不要把内部类名、框架选择或逐行实现步骤塞进主规格。
- 一个 change 只覆盖一个可独立验收的范围；范围过大时按能力拆分，父 change 先归档，子 change 通过 delta 增补主规格。
- 纯文档、术语和 Agent 约定改动不创建 OpenSpec 变更，也不生成空的 scaffolding。
- 每次变更完成后运行 `openspec validate --all --strict` 和 `openspec doctor`。

## 运行基线

- Rust 工具链：`~/.cargo/bin/cargo`（1.100.1），本地仅安装 `aarch64-apple-darwin` 目标。
- 测试：`cd rust && ~/.cargo/bin/cargo test`；格式：`cargo fmt --all --check`；静态检查：`cargo clippy --all-targets -- -D warnings`。
- 基准：`cargo run --release --example bench_efficiency -p mahjong-core`，只记录数值。
- 发布：`RELEASING.md`；Rust 工作区版本以 `rust/Cargo.toml` 为准，不得复用已发布版本。
