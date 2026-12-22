# Tasks: sichuan-lack-suit-inference

## 1. 思考

- [x] 1.1 阅读 `8632006` 的 `docs/README.md`「分析边界 / 缺参处理」与 `docs/sichuan.md` 定缺段
- [x] 1.2 阅读 `sichuan-config`、`sichuan-scoring`、`cli` 主规格与 `variant.rs` / `config.rs` / `common.rs`
- [x] 1.3 复现现状：三个川麻入口缺 `--lack-suit` 均退出码 2；库 `winning_hand` 返回 `LackSuitRequired`
- [x] 1.4 记录 `requires_lack_suit` 的现有读取点：`validate_with`、CLI `resolve_lack`、`sichuan-config` 规格
- [x] 1.5 确认 `supports_lack_suit` 作为分析侧的推断开关，`requires_lack_suit` 不再读取

## 2. 计划

- [x] 2.1 定义 `Hand::infer_lack_suit`：含副露、最少一门、并列 `m` < `p` < `s`
- [x] 2.2 定义 `LackSuitSource`（`explicit` / `inferred`）与 `WinningHandInputs` 新字段
- [x] 2.3 定义 `WinningHandArgs::effective_lack_suit`：显式优先，支持定缺的变体才推断
- [x] 2.4 定义和牌错误文案：`定缺未清空（s），不能和牌`
- [x] 2.5 定义 CLI 文本与 JSON 字段：`lack_suit` / `lack_suit_source`
- [x] 2.6 确认 `requires_lack_suit` 保留为元数据、不新增推断开关
- [x] 2.7 检查每个 requirement 都有可执行场景与测试

## 3. 构建：推断核心

- [x] 3.1.1 先写失败测试：三门张数不同，取最少的一门
- [x] 3.1.2 先写失败测试：并列按 `m` < `p` < `s` 取第一个
- [x] 3.1.3 先写失败测试：副露计入张数，花牌与字牌不计
- [x] 3.1.4 先写失败测试：空手牌返回 `None`
- [x] 3.1.5 实现 `Hand::infer_lack_suit`
- [x] 3.1.6 跑 `mahjong-core` 受影响测试

## 4. 构建：库层和牌与来源

- [ ] 4.1.1 先写失败测试：川麻缺定缺时和牌成功，来源 `inferred`
- [ ] 4.1.2 先写失败测试：显式定缺优先，来源 `explicit`
- [ ] 4.1.3 先写失败测试：日麻/国标不推断，来源为 `None`
- [ ] 4.1.4 先写失败测试：推断定缺的牌未清空时错误信息含花色
- [ ] 4.1.5 增加 `LackSuitSource`、`WinningHandInputs.lack_suit_source`、`effective_lack_suit`
- [ ] 4.1.6 `validate_with` 不再因缺定缺返回 `LackSuitRequired`
- [ ] 4.1.7 和牌错误文案点明生效花色
- [ ] 4.1.8 跑 `mahjong-variants` 受影响测试

## 5. 构建：CLI 三入口

- [ ] 5.1.1 先写失败测试：`winning-hand` 省略 `--lack-suit` 退出码 0 并回显推断
- [ ] 5.1.2 先写失败测试：`hand-efficiency` 省略时与显式同一门结果一致
- [ ] 5.1.3 先写失败测试：`meld-efficiency` 省略时回显来源
- [ ] 5.1.4 先写失败测试：并列取 `m`；显式优先；非川麻拒绝 `--lack-suit`
- [ ] 5.1.5 `resolve_lack` 去掉必填错误，保留显式合法性校验
- [ ] 5.1.6 两个向听命令用推断定缺构造 `HandContext`，文本与 JSON 回显
- [ ] 5.1.7 `winning-hand` 把原始值交给库，渲染 `inputs` 来源
- [ ] 5.1.8 三语文案：`定缺` / 「按最少的一门推断」
- [ ] 5.1.9 旧显式牌例与退出码回归

## 6. 构建：元数据化与既有测试迁移

- [ ] 6.1.1 `Variant::requires_lack_suit` 文档改为牌局层元数据
- [ ] 6.1.2 既有「缺定缺报错」测试改为推断断言，记录旧值/新值
- [ ] 6.1.3 `requires_lack_suit = true/false` 不再影响分析，补对照测试
- [ ] 6.1.4 `Error::LackSuitRequired` 保留并标注分析路径不再产生
- [ ] 6.1.5 跑全工作区回归

## 7. 规格与文档

- [ ] 7.1 更新 `sichuan-config` delta：`requires_lack_suit` 元数据化
- [ ] 7.2 更新 `sichuan-scoring` delta：推断、来源、错误文案
- [ ] 7.3 更新 `cli` delta：`--lack-suit` 可选、来源回显、支持矩阵与退出码
- [ ] 7.4 更新 `rust/README.md` 状态与已知限制
- [ ] 7.5 更新根 `README.md` / `README-zh.md` 的川麻命令说明
- [ ] 7.6 不修改 `docs/README.md`、`docs/riichi.md`、`docs/sichuan.md`、`docs/mcr.md`

## 8. 审查、测试与归档

- [ ] 8.1 规则复核：推断规则、并列口径、死牌与和牌校验
- [ ] 8.2 工程复核：公共 API、JSON additive、错误信息、配置键
- [ ] 8.3 契约复核：显式牌例、旧退出码、非川麻 `--lack-suit` 拒绝
- [ ] 8.4 `cargo test --workspace`
- [ ] 8.5 `cargo fmt --all --check`
- [ ] 8.6 `cargo clippy --all-targets -- -D warnings`
- [ ] 8.7 `openspec validate --all --strict`
- [ ] 8.8 `openspec doctor`
- [ ] 8.9 `git diff --check`
- [ ] 8.10 记录 `HEAD`、命令、结果、残余风险
- [ ] 8.11 全部完成后 `openspec archive sichuan-lack-suit-inference --yes`
- [ ] 8.12 归档后提交并推送
