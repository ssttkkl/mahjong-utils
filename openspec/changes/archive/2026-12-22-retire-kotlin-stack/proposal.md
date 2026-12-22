# Proposal: retire-kotlin-stack

## Why

Rust 工作区已是唯一公共 API 与语义事实源，但仓库仍保留完整 Kotlin/KMP 工程、entry/webapi、
Python/JS 绑定、Dokka 生成文档、Gradle 发布链路与旧 CLI 技能。这些目录不再参与交付，却持续
制造过期契约、失效 CI 和误导性文档；`binding-contract` 主规格也仍在描述已删除的 Kotlin 入口。

本次变更移除整套 Kotlin 时代的代码与发布资产，只保留 Rust 库、Rust CLI、OpenSpec 与必要的
仓库说明。

## What Changes

- 删除 Kotlin 核心与外围工程：`mahjong-utils/`、`mahjong-utils-cli/`、`mahjong-utils-entry/`、
  `mahjong-utils-webapi/`、`build-logic/`。
- 删除 Gradle/KMP 构建资产：`build.gradle.kts`、`settings.gradle.kts`、`gradle/`、`gradle.properties`、
  `gradlew`、`gradlew.bat`、`kotlin-js-store/`、`.gradle/`。
- 删除旧绑定与分发：`python-lib/`、`js-lib/`、`docs/`、`Dockerfile`、`.dockerignore`、
  `update-version.py`、`skills/mahjong-utils-cli/`。
- 删除旧 CI/发布资产：`.github/workflows/` 下除 `rust.yml` 外的工作流、`.github/scripts/`、
  `.github/release-drafter.yml`。
- 重写根 `README.md` / `README-zh.md` 为 Rust 项目入口，重写 `RELEASING.md` 为 Rust 版本流程。
- 移除 `binding-contract` 能力：Kotlin entry JSON 协议、Python/JS 绑定、旧 CLI 与多渠道版本同步
  不再属于当前行为。
- 清理 `AGENTS.md`、`openspec/project-context.md` 中 Kotlin 多平台、跨绑定与多渠发布门禁。

## Capabilities

### Removed Capabilities

- `binding-contract`：Kotlin entry、Web API、Python/JS 绑定、旧 CLI 与多渠道版本同步整体退役。

## Impact

- 仅删除不再参与交付的旧栈与文档；Rust crate、CLI 行为和 223 个测试不变。
- OpenSpec 主规格由 6 个降为 5 个；`cli`、`shanten-analysis`、`hora-scoring`、`tile-model`、
  `rules-variant` 保持。
- 仓库根目录不再提供 Gradle、Maven、npm、PyPI、Docker 或 Web API 入口。
- 归档历史保留，不修改 `openspec/changes/archive/` 中的既有审计记录。

## 非目标

- 不删除或改写 Rust 工作区、Rust CLI 与现有 OpenSpec 主规格。
- 不新增 crates.io 发布、容器或包管理器渠道。
- 不清理历史归档中的 Kotlin 记录；归档是审计材料，不是当前实现。
