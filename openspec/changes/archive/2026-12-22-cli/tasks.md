## 1. 思考

- [x] 1.1 确认 Kotlin CLI 现有四个命令、选项与三语输出（`mahjong-utils-cli/.../Main.kt`、`Formatter.kt`、`Messages.kt`）。
- [x] 1.2 确认 Rust 能力矩阵：`shanten` / `furo_chance_shanten` 接受任意 `Variant`；`hora()` 与 `points_by_han_fu` 固定日麻。
- [x] 1.3 用户决议：本 change 改为只产出 CLI，绑定层与发布切换移出。

## 2. 计划

- [x] 2.1 proposal / design / delta spec 重写为 CLI-only。
- [x] 2.2 确定 crate `mahjong-cli`、二进制 `mahjong`、参数语法与 `--variant` / `--json`。
- [x] 2.3 确定 variant 支持矩阵、川麻 `--lack-suit` 必填与不支持组合的退出码。

## 3. 任务拆分与一致性

- [x] 3.1 契约测试覆盖参数解析、退出码、JSON 与三语；实现后补齐 18 个集成用例（`crates/mahjong-cli/tests/cli.rs`）。
- [x] 3.2 四个命令的验收用例逐条对应 `specs/cli/spec.md` 的 scenario，含川麻定缺与不支持模式。

## 4. 构建

### S7 CLI

- [x] 4.33 新建 `rust/crates/mahjong-cli`，注册 workspace，二进制名 `mahjong`，引入 `clap` 与 `serde_json`。
- [x] 4.34 全局参数：`--variant`、`--lang`、`--json`；川麻 `--lack-suit` 校验；未知值、未知命令、缺参数按 D5 退出。
- [x] 4.35 `shanten`：门清/副露、13/14 张、`riichi|sichuan|mcr`，文本与 JSON 输出。
- [x] 4.36 `furo-chance`：机会牌、`--no-chi`、`riichi|sichuan|mcr`。
- [x] 4.37 `hora`：日麻入口复用 `hora()`，支持 `--agari/--tsumo/--dora/--furo/--self-wind/--round-wind`；13 张必须显式给 `--agari`。
- [x] 4.38 `point`：日麻番符查询，支持 `--tsumo/--parent`；非日麻模式拒绝。
- [x] 4.39 三语文案表与语言检测（`LANG` / `LC_ALL`），牌张/副露输出与 Kotlin 一致。
- [x] 4.40 集成测试：用 `CARGO_BIN_EXE_mahjong` 跑四个命令、三模式与错误路径，18 个用例通过。
- [x] 4.41 `rust/README.md` 增补 CLI 用法、variant 矩阵与 `hora` / `point` 限制。
- [x] 4.42 新增 `.github/workflows/rust.yml`，运行 `cargo test`、`fmt --check` 与 `clippy -D warnings`。

## 5. 审查

- [x] 5.1 契约复核：日麻文本字段与 Kotlin `Formatter.kt` 对齐（向听、进张、弃牌表、改良、副露机会、役种、番符、点数）；`--variant`、`--lang`、`--json` 与规格一致。
- [x] 5.2 工程复核：错误全部走 `Result`，无 panic 路径；stdout 只放结果，用法与诊断走 stderr；退出码 0/2/1 分类正确。
- [x] 5.3 最终 diff 复核：未改 `mahjong-core` / `mahjong-variants` 语义；牌张、副露与牌集全部复用库入口。

## 6. 测试与 QA

- [x] 6.1 命令级用例：四命令 × 支持的模式；非法牌张、缺定缺、未知模式、未知命令、13 张缺 `--agari`。
- [x] 6.2 JSON 输出用例：成功与失败各一组，字段名与类型稳定。
- [x] 6.3 `cargo fmt --all --check`、`cargo clippy --all-targets --all-features -D warnings`、`git diff --check`、`openspec validate --all --strict` 全部通过。

## 7. 发布

- [x] 7.1 本 change 只保证 `cargo build -p mahjong-cli`；二进制发布渠道（`cargo install --path` / GitHub Release）留到发布 change。
- [x] 7.2 `rust/README.md` 给出四个命令的用法与参数说明；Kotlin CLI 保持冻结。

## 8. 反思

- [x] 8.1 记录 CLI 与库的边界（CLI 只做解析、渲染与退出码）、variant 矩阵维护方式（矩阵变更必须同步 spec 与 `--help`）与 JSON schema 只增不改策略。
