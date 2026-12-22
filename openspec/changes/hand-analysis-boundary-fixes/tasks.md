# Tasks: hand-analysis-boundary-fixes

## 1. 思考

- [ ] 1.1 阅读 `docs/README.md` 的「分析边界」、`AGENTS.md`、`hora-scoring`、`mcr-scoring`、`sichuan-scoring`、`cli`、`shanten-analysis`
- [ ] 1.2 复现 P0-1 日麻缺风 `NoYaku`
- [ ] 1.3 复现 P0-2 国标缺风 7 番未起和
- [ ] 1.4 记录 `WinningHand`、`WinningHandArgs`、`WinPayment`、`EfficiencyInfo` 现有字段和结构体字面量数量
- [ ] 1.5 确认采用 additive assumptions，不新增 4×4 风枚举入口

## 2. 计划

- [ ] 2.1 写 `AnalysisAssumptions`、`UnresolvedInput`、`WinningHandInputs`
- [ ] 2.2 定义 `conditional`、`unresolved_inputs`、`notes` 的 JSON 字段名
- [ ] 2.3 定义缺风时 `NoYaku` / `BelowMinimumFan` 的替代行为
- [ ] 2.4 定义低层引擎拒绝输入的错误文案
- [ ] 2.5 定义 `WinPayment` 新字段和旧 `total` 语义
- [ ] 2.6 定义 `advance_count_scope` 与 `MAX_BONUS_TILES`

## 3. 构建：结果与输入回显

- [ ] 3.1.1 先写失败测试：日麻缺自风/场风时不返回 `NoYaku`
- [ ] 3.1.2 先写失败测试：国标缺风时保留 7 番、`minimum_fan_met=false`、`conditional=true`
- [ ] 3.1.3 给 `WinningHand` 增加 `assumptions` 与 `inputs`
- [ ] 3.1.4 在日麻/国标/川麻分析路径填充 `inputs`
- [ ] 3.1.5 扫描风牌并填充 `unresolved_inputs`
- [ ] 3.1.6 日麻缺风时跳过 `NoYaku` 硬失败
- [ ] 3.1.7 国标缺风时跳过 `BelowMinimumFan` 硬失败
- [ ] 3.1.8 风齐全时旧牌例回归不变

## 4. 构建：CLI 输出

- [ ] 4.1.1 先写失败测试：`data.inputs` 与 `data.assumptions` 存在
- [ ] 4.1.2 JSON 增加 `inputs` / `assumptions`，旧字段不改名
- [ ] 4.1.3 文本追加条件提示
- [ ] 4.1.4 `WinningHand.engine` 注释补 `sichuan`
- [ ] 4.1.5 旧 JSON 字段与退出码回归

## 5. 构建：低层引擎校验

- [ ] 5.1.1 先写失败测试：`SichuanEngine::score` 拒绝 `bonus_tiles > 0`
- [ ] 5.1.2 先写失败测试：`SichuanEngine::score` 拒绝自风/场风
- [ ] 5.1.3 先写失败测试：`McrEngine::score` 拒绝 `bonus_tiles > 0`
- [ ] 5.1.4 实现拒绝逻辑与稳定错误文案
- [ ] 5.1.5 高层入口默认路径不受影响

## 6. 构建：川麻支付字段

- [ ] 6.1.1 先写失败测试：荣和 `payer_count=1`、`total_received=total`
- [ ] 6.1.2 先写失败测试：自摸 `payer_count=3`、`total_received=total×3`
- [ ] 6.1.3 给 `WinPayment` 增加 `payer_count` / `total_received`
- [ ] 6.1.4 更新 `payment()` 与文档注释
- [ ] 6.1.5 旧 `total` / `from_discarder` / `from_each` 数值不变

## 7. 构建：进张与宝牌

- [ ] 7.1.1 给 `advance_count` 补自家视角注释
- [ ] 7.1.2 CLI JSON 增加 `advance_count_scope: "self_view"`
- [ ] 7.1.3 新增 `MAX_BONUS_TILES = 64`
- [ ] 7.1.4 `WinningHandArgs::validate_with` 拒绝超上限
- [ ] 7.1.5 补赤五不自动换算的文档说明
- [ ] 7.1.6 加边界测试：0、64、65

## 8. 规格与文档

- [ ] 8.1 更新 `hora-scoring` delta：conditional、inputs、NoYaku 门禁
- [ ] 8.2 更新 `mcr-scoring` delta：conditional、BelowMinimumFan 门禁、低层拒绝宝牌
- [ ] 8.3 更新 `sichuan-scoring` delta：低层拒绝风/宝牌、支付字段
- [ ] 8.4 更新 `cli` delta：`inputs` / `assumptions` / `advance_count_scope`
- [ ] 8.5 更新 `shanten-analysis` delta：进张张数口径
- [ ] 8.6 更新 `rust/README.md`、根 README、`docs/README.md` 的边界说明
- [ ] 8.7 不修改 `docs/riichi.md`、`docs/sichuan.md`、`docs/mcr.md`；需要同步时告知文档维护方

## 9. 审查、测试与归档

- [ ] 9.1 规则复核：缺风条件、风牌扫描、NoYaku / BelowMinimumFan 门禁
- [ ] 9.2 工程复核：公共 API、JSON additive、低层错误、支付字段
- [ ] 9.3 契约复核：旧字段、旧退出码、旧牌例
- [ ] 9.4 `cargo test --workspace`
- [ ] 9.5 `cargo fmt --all --check`
- [ ] 9.6 `cargo clippy --all-targets -- -D warnings`
- [ ] 9.7 `openspec validate --all --strict`
- [ ] 9.8 `openspec doctor`
- [ ] 9.9 `git diff --check`
- [ ] 9.10 记录 `HEAD`、命令、结果、残余风险
- [ ] 9.11 全部完成后 `openspec archive hand-analysis-boundary-fixes --yes`
- [ ] 9.12 归档后提交并推送
