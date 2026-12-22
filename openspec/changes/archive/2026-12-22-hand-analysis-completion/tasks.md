# Tasks: hand-analysis-completion

## 1. 思考

- [x] 1.1 阅读 `AGENTS.md`、`openspec/project-context.md`、`hora-scoring`、`riichi-config`、`mcr-config`、`cli`、`sichuan-config` 与 `sichuan.rs`
- [x] 1.2 确认本 change 只做手牌域；宝牌只保留 `bonus_tiles` 总数，不解析指示牌
- [x] 1.3 确认川麻 11 个番型是目标成都口径；更宽番型另开 change
- [x] 1.4 确认 `riichi.ron_winning_pung_open` 默认 `true`，与当前行为一致
- [x] 1.5 记录基线 `HEAD`、374 个测试和现有 `score` / `winning-hand` 行为

## 2. 计划

- [x] 2.1 写 `proposal.md`、`design.md` 与六份 delta spec
- [x] 2.2 定义日麻新配置 key、类型、默认值和 CLI 映射
- [x] 2.3 定义 `WinningShape` 明暗刻带参数查询的兼容策略
- [x] 2.4 定义真实役满查询 API 和 `fan < 13` 错误
- [x] 2.5 定义川麻高层结果字段和 `lack_suit` 参数
- [x] 2.6 定义 `common::resolve` 两阶段重构
- [x] 2.7 检查每个 requirement 都有可执行场景和测试

## 3. 构建：日麻荣和刻子配置

- [x] 3.1.1 先写失败测试：默认 `true` 时对碰荣和完成刻子按明刻计符
- [x] 3.1.2 先写失败测试：`false` 时同一手牌符数按暗刻增加，三暗刻/四暗刻计数同步变化
- [x] 3.1.3 给 `WinningHandOptions` / `RiichiConfig` 增加 `ron_winning_pung_open`，默认 `true`
- [x] 3.1.4 给 `RIICHI_SPECS` 增加 `riichi.ron_winning_pung_open` 与 patch 映射
- [x] 3.1.5 实现 `WinningShape::is_open_meld_with` / `concealed_pung_count_with`，旧方法委托 `true`
- [x] 3.1.6 让 `calc_minipoints`、三暗刻/四暗刻判定统一读取该选项
- [x] 3.1.7 加 CLI `--ron-winning-pung-concealed`，映射为 `false`
- [x] 3.1.8 跑日麻 `parity_*` 与 `riichi` 测试，确认默认数值不变

## 4. 构建：日麻真实役满查询

- [x] 4.1.1 先写失败测试：13 番真实役满 + `counted_limit=false` 仍按役满计
- [x] 4.1.2 先写失败测试：`has_limit=true` 且 `fan < 13` 返回 `InvalidHan`
- [x] 4.1.3 实现 `points_by_fan_minipoints_with_limit`
- [x] 4.1.4 旧 `points_by_fan_minipoints` / `_with` 委托 `has_limit=false`
- [x] 4.1.5 CLI `score` 增加 `--true-yakuman`，只影响该次查询
- [x] 4.1.6 加日麻点数查询回归，确认旧参数输出不变

## 5. 构建：国标 CLI 局面番

- [x] 5.1.1 先写失败测试：`--after-kan` 命中杠上开花，且要求自摸
- [x] 5.1.2 先写失败测试：`--robbing-kan` 命中抢杠和，且要求荣和
- [x] 5.1.3 先写失败测试：`--last-tile` 自摸为妙手回春、荣和为海底捞月
- [x] 5.1.4 先写失败测试：`--last-copy` 命中和绝张
- [x] 5.1.5 增加四个 CLI 参数并映射到 `McrContext`
- [x] 5.1.6 非 MCR 或非 `winning-hand` 给出这些参数时返回退出码 2
- [x] 5.1.7 加 JSON/文本输出测试，确认番种与总番变化

## 6. 构建：川麻高层入口

- [x] 6.1.1 先写失败测试：`winning_hand_with_variant(&Variant::sichuan(), ...)` 返回番型和总番
- [x] 6.1.2 先写失败测试：`winning_hand_with_config` 使用 `SichuanConfig` 覆盖番值
- [x] 6.1.3 给 `WinningHandArgs` 增加 `lack_suit` 和 `with_lack_suit`
- [x] 6.1.4 `validate_with` 在 `requires_lack_suit=true` 时强制要求定缺并调用 `validate_lack_suit`
- [x] 6.1.5 抽取通用分析函数，接受 `&dyn ScoringEngine` / `HandContext` / `ScoreContext`
- [x] 6.1.6 接入 `sichuan` 分支，返回 `minipoints=None`、`points=None`
- [x] 6.1.7 川麻下拒绝 `bonus_tiles` 和日麻额外役
- [x] 6.1.8 与 `SichuanEngine` 直接结果逐项对拍

## 7. 构建：川麻 CLI

- [x] 7.1.1 先写失败测试：`winning-hand --variant sichuan --lack-suit s` 成功
- [x] 7.1.2 先写失败测试：缺少 `--lack-suit` 且 `requires_lack_suit=true` 时退出码 2
- [x] 7.1.3 先写失败测试：`requires_lack_suit=false` 时不给 `--lack-suit` 也能分析
- [x] 7.1.4 拆分 `common::resolve` 和 `resolve_lack`，用最终 `RuleConfig` 决定是否必填
- [x] 7.1.5 `winning-hand` 接受 `--lack-suit`，解析后传入 `WinningHandArgs`
- [x] 7.1.6 川麻下拒绝 `--bonus-tiles` 和日麻额外役
- [x] 7.1.7 文本与 JSON 输出番型、总番；`minipoints/points` 为 null
- [x] 7.1.8 旧日麻/国标命令与退出码回归

## 8. 构建：川麻 11 番型规格与测试

- [x] 8.1.1 新增 `sichuan-scoring` 主规格：11 个番型、根、自摸、封顶、互斥
- [x] 8.1.2 先写失败测试：平胡、对对胡、清一色、七对、龙七对
- [x] 8.1.3 先写失败测试：清对、将对、幺九、带幺九
- [x] 8.1.4 先写失败测试：金钩钓、十八罗汉
- [x] 8.1.5 先写失败测试：根、自摸、封顶、清对互斥、龙七对互斥
- [x] 8.1.6 修正实现与测试不一致处，不改 11 个番型的默认番值
- [x] 8.1.7 加高层入口与 CLI 的数值对拍

## 9. 规格同步与文档

- [x] 9.1 更新 `riichi-config` delta：新 key、默认值、可用性
- [x] 9.2 更新 `hora-scoring` delta：荣和刻子配置、真实役满查询
- [x] 9.3 删除 `mcr-config` 过期“未实现选项”requirement
- [x] 9.4 更新 `cli` delta：MCR 四个参数、川麻支持矩阵、`rules` 可用性
- [x] 9.5 更新 `sichuan-config` delta：高层入口、定缺配置
- [x] 9.6 更新 `README.md` / `README-zh.md` / `rust/README.md`
- [x] 9.7 更新 `DOMAIN_GLOSSARY.md`：荣和完成刻子、真实役满查询、川麻高层入口

## 10. 审查、测试与归档

- [x] 10.1 规则复核：日麻明暗刻口径、真实役满、川麻 11 番型互斥
- [x] 10.2 工程复核：公共 API、CLI 参数、错误路径、配置优先级
- [x] 10.3 契约复核：旧 JSON、退出码、默认 preset 行为
- [x] 10.4 最终 diff 复核：规格、词表、README、测试与代码一致
- [x] 10.5 `cargo test --workspace`
- [x] 10.6 `cargo fmt --all --check`
- [x] 10.7 `cargo clippy --all-targets -- -D warnings`
- [x] 10.8 `openspec validate --all --strict`
- [x] 10.9 `openspec doctor`
- [x] 10.10 `git diff --check`
- [x] 10.11 记录 `HEAD`、命令、结果、时间、残余风险
- [x] 10.12 全部任务完成后 `openspec archive hand-analysis-completion --yes`
- [x] 10.13 归档后提交并推送

## 11. QA 证据

- 执行时间：2026-12-22T13:14:40Z（UTC），工作树 `HEAD = 4ace59d`，基线 `d3f3029`（374 passed）。
- `cd rust && ~/.cargo/bin/cargo test --workspace`：420 passed / 0 failed，33 个测试套件全部 `ok`。
- `~/.cargo/bin/cargo fmt --all --check`：通过（无输出）。
- `~/.cargo/bin/cargo clippy --all-targets -- -D warnings`：退出 0，`Finished dev profile`。
- `openspec validate --all --strict`：11 passed / 0 failed（含 change 与 delta 目标规格）。
- `openspec doctor`：`OpenSpec root: ok`，无 error/warning。
- `git diff --check`：干净。
- 默认对拍：日麻 `parity_hora` / `parity_points` / `parity_yaku` / `riichi` 与国标 `mcr_*` / `mcr_fan_corpus` 全绿；
  川麻 11 番型默认番值由 `tests/sichuan_fans.rs` 固定（1/1/4/4/8/8/8/8/4/4/16）。
- 新增覆盖：荣和刻子明暗（含幺九符档）、真实役满、国标四参数、川麻高层入口与 CLI、11 番型互斥/根/自摸/封顶、
  0 番关闭、错误优先级、`rules` schema。
- 未运行项：仅 `aarch64-apple-darwin` 目标；其他 target 需 `rustup target add` 后补跑 `cargo test --workspace`。
- 残余风险：川麻复合总番口径（M-1）、`structural.min_fan` 对川麻不参与计分（M-2）、
  青天井下 `--true-yakuman` 不改变结果（L-2）、「定缺未清空」沿用既有 `Unsupported` 文案（L-6），
  均已在 `design.md` §11.1 记录；更严格川麻口径另开 change。
- 工作树中 `docs/` 与 README 的 docs 链接属于并行文档工作流，未纳入本 change 的提交与归档。
