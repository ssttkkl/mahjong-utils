---
name: grill-me
description: 需求澄清入口：启动逐轮访谈，把目标、范围、非目标、验收与风险问到无歧义。依赖 grilling 技能。
---

调用技能机制加载 `grilling`，按它的轮次规则执行访谈。本技能只是入口，不改变 `grilling` 的流程。

调用方式按运行时区分：Vibe 使用 `skill` 工具，Codex / Claude / OpenCode 使用各自的技能入口，例如 `$grill-me` 或 `$grilling`。技能名不是 shell 子命令，不得用 `command -v` 判断可用性。

澄清结束后按本仓约定回写 `openspec/changes/<name>/proposal.md`、`design.md` 与 `tasks.md`；纯文档改动写入目标文档。
