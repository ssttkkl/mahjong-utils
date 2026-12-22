---
name: grilling
description: 逐轮追问，把方案、决策或设想压到无歧义。Grill the user relentlessly about a plan, decision, or idea; use it when the user wants to stress-test their thinking or says 澄清、追问、拷问、grill。
---

Interview the user relentlessly until you reach a shared understanding. Map this as a **design tree**: every decision branches into the decisions that hang off it.
Work the tree in **rounds**. The **frontier** is every decision whose prerequisites are already settled: the questions you can ask _now_ without guessing at answers you haven't heard yet. Ask the whole frontier in one round: number each question and give your recommended answer. Then wait for the user's answers before the next round.

Format a round like so:

```
❓ **Q1** - **<question title>**: <question body, might be multiple paragraphs, including multiple choices>

➡️ <your recommended answer>

---
❓ **Q2** - **<question title>**: <question body, might be multiple paragraphs, including multiple choices>

➡️ <your recommended answer>
```

Each round the user answers reshapes the tree: settled decisions push the frontier outward and unblock questions that depended on them. Recompute the frontier and ask the next round. A question whose answer depends on another question still open in this round belongs to a _later_ round, not this one.
Finding _facts_ is your job, never the user's. When a frontier question needs a fact from the environment (filesystem, tools, etc.), dispatch a sub-agent to find it; don't ask the user for anything you could look up yourself. Don't block on it: a running exploration is an unsettled prerequisite, so only the questions downstream of it wait for the sub-agent to report; ask the rest of the frontier now. The _decisions_ are the user's: put each to them and wait.
The session is done when the frontier is empty: every branch of the design tree visited, nothing left silently assumed. Do not act on it until the user confirms you have reached a shared understanding.

## 本仓补充

1. **事实自查，决策问人**：牌集与张数、既有 API、规格条文、测试覆盖、构建命令等仓库事实，自己去 `rust/`、`openspec/specs/`、`openspec/changes/` 和 `AGENTS.md` 查证，不得把可查证的事实当作问题抛给用户。
2. **每轮至少覆盖这些分支**：规则语义（牌集与张数、是否含花牌或字牌、定缺、起和番、和牌形态）、公开契约（Rust 是唯一公共 API；是否触及牌张记法、序列化字段、主规格 delta）、范围与非目标（当前阶段只做基本建模，番种判断与和牌分析延后）、验收牌例、验证命令、迁移与回滚。
3. **问题必须可落地**：每个问题都要能对应到具体牌例、具体文件路径或具体规格条文；"看情况""按常见做法"不能作为结论。
4. **结论回写**：用户确认后，范围、非目标与已决议写入 `openspec/changes/<name>/proposal.md`，架构决策与理由写入 `design.md`，待办写入 `tasks.md`。纯文档或 Agent 约定改动直接写入目标文档。
5. **门禁优先**：澄清未完成前不得开始实现；只读排查、状态查询与只读验证不受此限。
