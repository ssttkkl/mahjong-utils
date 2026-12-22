## 1. 思考

- [x] 1.1 盘点根目录旧栈：Kotlin/KMP 四工程、Gradle 构建、Python/JS 绑定、Dokka 文档、Docker、发布脚本与 CI。
- [x] 1.2 确认 Rust 工作区、Rust CLI 与 OpenSpec 不引用上述目录；`rust.yml` 只按 `rust/**` 触发。
- [x] 1.3 确认 `binding-contract` 的 6 条 requirement 均只描述已删除的 Kotlin/entry/绑定/旧 CLI。

## 2. 计划

- [x] 2.1 确定保留清单：`rust/`、`openspec/`、`AGENTS.md`、`DOMAIN_GLOSSARY.md`、`LICENSE`、Agent 配置与 `rust.yml`。
- [x] 2.2 确定删除清单与文档替换方案，写入 `design.md`。
- [x] 2.3 在仓库外保留一次性备份，避免误删后无法恢复。

## 3. 任务拆分与一致性

- [x] 3.1 新建 `retire-kotlin-stack` change，覆盖 proposal、design、tasks 与 `binding-contract` 退役 delta。
- [x] 3.2 先更新根 README、RELEASING、AGENTS、project-context 的目标文本，再执行删除。

## 4. 构建

- [x] 4.1 删除 Kotlin/KMP 工程：`mahjong-utils/`、`mahjong-utils-cli/`、`mahjong-utils-entry/`、`mahjong-utils-webapi/`、`build-logic/`。
- [x] 4.2 删除 Gradle/KMP 资产：`build.gradle.kts`、`settings.gradle.kts`、`gradle/`、`gradle.properties`、`gradlew`、`gradlew.bat`、`kotlin-js-store/`、`.gradle/`。
- [x] 4.3 删除旧绑定与分发：`python-lib/`、`js-lib/`、`docs/`、`Dockerfile`、`.dockerignore`、`update-version.py`、`skills/mahjong-utils-cli/`。
- [x] 4.4 删除旧 CI/发布资产：除 `rust.yml` 外的工作流、`.github/scripts/`、`.github/release-drafter.yml`。
- [x] 4.5 重写根 `README.md` / `README-zh.md` / `RELEASING.md`，清理 `.gitignore` 的 Gradle/Kotlin 条目。
- [x] 4.6 清理 `AGENTS.md` 与 `openspec/project-context.md` 中的 Kotlin 多平台、跨绑定与多渠发布门禁。
- [x] 4.7 退役 `binding-contract` 主规格，`openspec/specs` 只保留 5 个能力。

## 5. 审查

- [x] 5.1 删除后全仓搜索 `kotlin`、`gradle`、`mahjong-utils-entry`、`python-lib`、`js-lib`、`Maven`、`npm`、`PyPI`，确认当前实现与说明不再引用旧栈。
- [x] 5.2 确认归档 change 保留历史记录，未被误删或改写。
- [x] 5.3 确认根目录不再存在 Gradle wrapper、Kotlin 源集、旧绑定或旧 Dockerfile。

## 6. 测试与 QA

- [x] 6.1 `cargo test` 223/223 通过。
- [x] 6.2 `cargo fmt --all -- --check` 与 `cargo clippy --all-targets --all-features -- -D warnings` 通过。
- [x] 6.3 `openspec validate --all --strict`、`openspec doctor`、`git diff --check` 通过。

## 7. 发布

- [x] 7.1 当前不新增 crates.io、容器或其他发布渠道；`RELEASING.md` 只描述 Rust 工作区版本与 CI。
- [x] 7.2 本地提交在删除前完成，删除后不 push、不触发任何发布工作流。

## 8. 反思

- [x] 8.1 旧栈退役必须先改规格与入口文档，再删代码；否则读者会先看到失效路径。
- [x] 8.2 `binding-contract` 这类跨绑定能力在绑定删除后必须同步退役，不能只删代码留下主规格。

## 验证证据

- 删除前基线：本地 commit `a1e8b33`；旧栈备份 `/tmp/mahjong-kotlin-stack-backup.tar.gz`。
- `cd rust && ~/.cargo/bin/cargo test`：223/223 通过。
- `cargo fmt --all -- --check`：通过。
- `cargo clippy --all-targets --all-features -- -D warnings`：通过。
- `openspec validate --all --strict`：5/5 通过；`openspec doctor`：通过。
- `git diff --check`：通过。
- `openspec archive retire-kotlin-stack -y --skip-specs`：归档为 `2026-12-22-retire-kotlin-stack`；主规格已先手工同步。
