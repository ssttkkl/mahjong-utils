# Design: cli

## Context

Kotlin CLI 已定义四个命令、牌张/副露文本记法与三语输出；Rust 侧的能力矩阵并不相同：
`shanten` 与 `furo_chance_shanten` 接受任意 `Variant`，而 `hora()` 与 `points_by_han_fu` 目前固定日麻。
本 change 只交付 CLI，绑定层另立 change。

## Goals / Non-Goals

**Goals:**

- 一个纯 Rust 可执行文件覆盖 Kotlin CLI 的四个命令。
- 日麻文本输出与 Kotlin CLI 字段等价，`--lang` 行为一致。
- `shanten` / `furo-chance` 可选川麻与国标。

**Non-Goals:**

- 不改 `hora()` 的日麻语义，不为国标/川麻新增和牌入口。
- 不做 FFI、语言绑定、Web API 与发布渠道切换。

## Decisions

### D1 单 crate + 薄命令层

`rust/crates/mahjong-cli` 内含 `main.rs`、`args.rs`、`commands/`、`render/`。
`main` 只负责解析、分发与退出码；每个命令一个函数，返回统一的 `CommandOutput`。
不把 CLI 逻辑塞进 `mahjong-core` 或 `mahjong-variants`。

### D2 参数语法沿用 Kotlin CLI

| 命令 | 位置参数 | 选项 |
| --- | --- | --- |
| `shanten` | `<tiles>` | `--furo` |
| `furo-chance` | `<tiles> <chance-tile>` | `--no-chi` |
| `hora` | `<tiles>` | `--agari`、`--tsumo`、`--dora`、`--self-wind`、`--round-wind`、`--furo` |
| `point` | `<han> <hu>` | `--tsumo`、`--parent` |

全局选项：`--variant`、`--lang`、`--json`、`--help`、`--version`。
`shanten` / `furo-chance` 在川麻模式下另需 `--lack-suit m|p|s`；未给出即拒绝，
因为川麻开局必须定缺。牌张与副露解析复用 `mahjong_core`，不在 CLI 重写记法。

### D3 规则模式支持矩阵

| 命令 | `riichi` | `sichuan` | `mcr` |
| --- | --- | --- | --- |
| `shanten` | 是 | 是 | 是 |
| `furo-chance` | 是 | 是 | 是 |
| `hora` | 是 | 否 | 否 |
| `point` | 是 | 否 | 否 |

不支持的组合在参数解析后立即报错，退出码 `2`，不得回退到日麻。
川麻下 `--lack-suit` 为必填；其他模式给出该选项同样以退出码 `2` 拒绝。
理由：`hora()` 与番符表是日麻契约；国标/川麻计分引擎虽已落地，但缺通用入口与统一选项模型，
应由独立 change 定义后再接入 CLI。

### D4 输出分两层

- 人类可读：`render::text`，按 `Language` 选文案。
- 机器可读：`--json` 输出 `{"command","variant","ok","data"}`；
  失败输出 `{"command","variant","ok":false,"error":{"kind","message"}}`。
- stdout 只放结果；用法与诊断走 stderr。JSON 模式下 stderr 仍为纯文本。

### D5 错误分类与退出码

| 类别 | 退出码 |
| --- | --- |
| 成功 | `0` |
| 用法、参数、规则校验失败 | `2` |
| 运行期失败 | `1` |

`clap` 的用法错误映射为 `2`；库错误按 `Error` 分类映射，保留原始 message。

### D6 三语文案静态表

`Language::{Zh, En, Ja}`；`Messages` 结构体持有 `&'static str` 与少量格式化函数。
`--lang` 覆盖，未给出时读 `LANG` / `LC_ALL`：`zh*` → 中文、`ja*` → 日文、其余英文。
不引入 i18n 框架。

## Risks / Trade-offs

- **与 Kotlin 文本输出漂移**：以牌例快照锁定四个命令的关键行；允许空白与排序差异，
  但字段、牌张记法和数值必须一致。
- **variant 矩阵不对称**：`hora` / `point` 只支持日麻，用户可能误以为 `--variant` 全局生效。
  `--help` 与错误信息必须写明矩阵。
- **JSON schema 早期冻结**：字段一旦发布难改；本 change 只定最小字段，后续只增不改。
- **依赖面**：`clap` 与 `serde_json` 只进入 CLI crate，不影响库的下游依赖。

## Alternatives

| 方案 | 结论 |
| --- | --- |
| 手写参数解析，零依赖 | 省依赖，但帮助、用法和错误要自己维护，收益不抵成本 |
| 把 CLI 放进 `mahjong-variants` 的 example | 无法 `cargo install`，也不便做二进制集成测试 |
| 现在补齐国标/川麻 `hora` 入口 | 超出 CLI 范围，先由独立 change 定义通用计分入口 |
