# Releasing

当前只有 Rust 工作区，版本号在 `rust/Cargo.toml` 的 `[workspace.package]` 中。

## 发布前

```shell
cd rust
~/.cargo/bin/cargo test
~/.cargo/bin/cargo fmt --all -- --check
~/.cargo/bin/cargo clippy --all-targets --all-features -- -D warnings
```

同步更新 `rust/Cargo.lock`，并记录实际命令与结果。版本号一旦发布不得复用。

## 产物

`.github/workflows/rust.yml` 在 `rust/**` 变更时运行测试、格式与 Clippy。
当前没有 crates.io、容器或其他包管理器发布配置；如需新增渠道，另开 change 记录版本策略、
产物、凭据与回滚方式。

## 禁止

未获明确授权时，不得创建 tag、GitHub Release、推送发布分支或触发任何外部发布工作流。
