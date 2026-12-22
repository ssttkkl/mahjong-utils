# Proposal: cli

## Why

Rust 库（`mahjong-core` / `mahjong-variants`）已承接日麻的向听、和牌计分与副露机会分析，
但对外只剩冻结的 Kotlin CLI 可用。原 `binding-contract` 把 CLI 与 FFI、Python、Node/Wasm、
Web API、发布渠道切换捆在同一个 change 里，导致 CLI 迟迟不能交付。

用户决议：先不做绑定层，本 change 只产出 Rust CLI；FFI 与各语言绑定以后另立 change。

## What Changes

### 行为

- 新增二进制 `mahjong`，提供 `shanten`、`furo-chance`、`hora`、`point` 四个命令。
- 牌张与副露记法沿用 Kotlin CLI：`123m456p789s1122z`、`123m,111z`、赤五 `0m`。
- 新增全局 `--variant riichi|sichuan|mcr`，缺省 `riichi`；结果回显实际使用的模式。
- 命令选项与 Kotlin CLI 对齐：`--furo`、`--lang zh|en|ja`、`furo-chance --no-chi`、
  `hora --agari/--tsumo/--dora/--self-wind/--round-wind`、`point --tsumo/--parent`；
  川麻另加 `--lack-suit m|p|s`，未给出时拒绝。
- 新增 `--json`：stdout 输出单个 JSON 对象；默认输出人类可读文本。
- 退出码：`0` 成功，`2` 参数或规则校验失败，`1` 运行时失败。

### 实现

- 新增 crate `mahjong-cli`，只依赖 `clap`、`serde_json` 与两个内部 crate。
- 参数解析、命令处理、输出渲染分层；牌张/副露解析与规则调用全部复用现有库入口。
- `--lang` 文案表从 Kotlin `Messages.kt` 迁移，保留中/英/日三语。
- CI 与 README 增补 CLI 构建与用例。

## Capabilities

### Added Capabilities

- `cli`：命令语法、规则模式选择、输出格式与退出码。

## Impact

- 新增可执行文件与一个 workspace 成员；不改变库 API 与计分语义。
- 已完成：四个命令、`--variant` / `--lang` / `--json`、川麻定缺、18 个集成用例与 Rust CI。
- 验收：四个命令在日麻下与 Kotlin CLI 输出字段等价；`shanten` / `furo-chance` 额外支持川麻与国标。

## 非目标

- FFI、Python、Node/Wasm、Web API、Maven 停更与发布渠道切换。
- `hora` 的国标/川麻入口；`point` 的川麻支付与国标番数。
- 番种权威校正、川麻血战结算、性能门禁。
