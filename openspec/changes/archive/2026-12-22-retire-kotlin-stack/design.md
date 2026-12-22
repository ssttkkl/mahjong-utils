# Design: retire-kotlin-stack

## Context

仓库从 Kotlin/KMP 多平台库迁移到 Rust 工作区后，旧工程仍留在根目录。它们不再被 Rust 构建、
测试或 CLI 引用，但保留了完整的 Gradle、entry、webapi、Python/JS 绑定和发布脚本。继续保留会：

- 让 `binding-contract` 主规格与当前 Rust-only 事实冲突；
- 让 CI 继续维护无法交付的发布链路；
- 让 README、技能和发布文档把使用者引向已退役入口。

## Goals / Non-Goals

**Goals:**

- 根目录只保留 Rust、OpenSpec、许可证、Agent 约定与面向当前实现的说明。
- 删除所有 Kotlin/KMP、entry/webapi、Python/JS 绑定、Dokka 生成物和旧发布资产。
- 用新的 change 记录 `binding-contract` 的退役，再归档。

**Non-Goals:**

- 不改变 Rust crate 的公开 API、CLI 参数或规则语义。
- 不改写 `openspec/changes/archive/` 的历史记录。
- 不为 Rust 新增 crates.io、Docker 或其他发布渠道。

## 删除清单

| 路径 | 理由 |
| --- | --- |
| `mahjong-utils/` | Kotlin/KMP 核心库 |
| `mahjong-utils-cli/` | Kotlin CLI |
| `mahjong-utils-entry/` | Kotlin JSON entry |
| `mahjong-utils-webapi/` | Kotlin Web API |
| `build-logic/` | Gradle convention plugins |
| `build.gradle.kts`、`settings.gradle.kts`、`gradle/`、`gradle.properties`、`gradlew`、`gradlew.bat` | Gradle/KMP 构建 |
| `kotlin-js-store/`、`.gradle/` | Kotlin/JS 与 Gradle 缓存 |
| `python-lib/`、`js-lib/` | 绑定到 Kotlin entry 的旧绑定 |
| `docs/` | Dokka 生成的 Kotlin API 文档 |
| `Dockerfile`、`.dockerignore` | 构建 Kotlin webapi 镜像 |
| `update-version.py` | 同步 Gradle/Python/JS 版本 |
| `skills/mahjong-utils-cli/` | 旧 Kotlin CLI 使用说明 |
| `.github/workflows/*`（除 `rust.yml`） | Gradle、Maven、npm、PyPI、Dokka、Kover 工作流 |
| `.github/scripts/`、`.github/release-drafter.yml` | 旧发布与恢复脚本 |

## 保留清单

- `rust/`：库、变体实现、CLI 与测试。
- `openspec/`：当前主规格、项目上下文与历史归档。
- `AGENTS.md`、`CLAUDE.md`、`DOMAIN_GLOSSARY.md`、`LICENSE`。
- `.agents/`、`.claude/`、`.codex/`、`.opencode/`、`.vibe/`：Agent/技能配置。
- `.github/workflows/rust.yml`：Rust CI。

## 文档替换

- 根 `README.md` / `README-zh.md`：只说明 Rust 库、变体、CLI 与验证入口，详细状态指向 `rust/README.md`。
- `RELEASING.md`：Rust 工作区版本、测试门禁与 CI 产物；不再提 Maven/npm/PyPI/容器。
- `AGENTS.md`：删除 Kotlin 多平台、跨绑定、Dokka 与多渠版本同步门禁；保留 Rust 规则正确性、
  序列化/API 兼容、OpenSpec 与外部写授权。
- `openspec/project-context.md`：删除 Kotlin 冻结基线、entry/Web API、Python/JS 绑定与旧发布渠道；
  明确 Rust 是唯一公共 API。

## Spec 退役

`binding-contract` 的 6 条 requirement 全部以 `REMOVED Requirements` 记录，原因统一为：

- Kotlin entry/Web API、Python/JS 绑定和旧 CLI 已删除；
- Rust CLI 由 `cli` 能力覆盖，Rust 库契约由 `shanten-analysis`、`hora-scoring`、`tile-model`、
  `rules-variant` 覆盖；
- 版本同步脚本已删除，Rust 工作区版本以 `rust/Cargo.toml` 为准。

## Risks / Trade-offs

- **误删仍在使用的文件**：删除前用 `rg` 检查 Rust/OpenSpec 引用，并在 `/tmp` 保留一次性备份。
- **文档失去旧用户迁移线索**：根 README 只保留 Rust 入口；历史迁移细节留在归档 change。
- **CI 路径过滤**：`rust.yml` 已按 `rust/**` 过滤，删除旧工作流不影响 Rust 检查。
- **OpenSpec 能力减少**：`binding-contract` 退役后只剩 5 个能力，符合 Rust-only 现实。

## Migration

1. 备份旧目录到仓库外。
2. 创建本 change 与 `binding-contract` 退役 delta。
3. 删除清单中的路径。
4. 重写根 README、RELEASING、AGENTS 与 project-context。
5. 同步主规格，跑 Rust 测试、fmt、clippy、OpenSpec 校验与 doctor。
6. 归档本 change。
