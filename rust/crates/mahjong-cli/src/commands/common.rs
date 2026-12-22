use mahjong_core::{parse_tiles, Catalog, Meld, Suit, Tile, Variant};
use mahjong_variants::{ConfigError, ConfigValue, RuleConfig, RuleConfigPatch};

use crate::args::{Cli, SuitArg, VariantName};
use crate::error::CliError;

/// 配置回显：随成功 JSON 以 additive 的 `rule_config` 字段输出。
#[derive(Clone, Debug)]
pub struct RuleConfigEcho {
    /// 实际使用的 preset 规范名。
    pub preset: String,
    /// 配置 id（应用过覆盖后为 `custom`）。
    pub id: String,
    /// 实际覆盖的 key 列表，按 key 排序。
    pub overrides: Vec<String>,
}

impl RuleConfigEcho {
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "preset": self.preset,
            "id": self.id,
            "overrides": self.overrides,
        })
    }
}

/// 解析全局规则配置参数：`--rule-preset` 与 `--rules`。
///
/// 优先级：默认 preset → `--rule-preset` → 文件中的 preset → 文件 overrides。
/// preset 与 `--variant` 不匹配时以 usage 错误拒绝；未给出任一参数时返回
/// 变种默认 preset 且不产生回显。
pub fn resolve_rule_config(cli: &Cli) -> Result<(RuleConfig, Option<RuleConfigEcho>), CliError> {
    let variant = cli.variant.variant();
    let mut config = RuleConfig::for_variant(variant);
    let mut preset = config.id.clone();
    let mut overrides: Vec<String> = Vec::new();

    if let Some(name) = &cli.rule_preset {
        let preset_config = RuleConfig::by_preset(name).map_err(config_error)?;
        if preset_config.variant().name != cli.variant.name() {
            return Err(CliError::usage(format!(
                "规则预设 `{name}` 属于变种 `{}`，与 --variant {} 不匹配",
                preset_config.variant().name,
                cli.variant.name()
            )));
        }
        preset = preset_config.id.clone();
        config = preset_config;
    }

    if let Some(path) = &cli.rules {
        let text = std::fs::read_to_string(path)
            .map_err(|error| CliError::usage(format!("无法读取规则配置文件 `{path}`：{error}")))?;
        let patch = parse_rules_file(&text, path)?;
        if let Some(file_preset) = &patch.preset {
            let preset_config = RuleConfig::by_preset(file_preset).map_err(config_error)?;
            if preset_config.variant().name != cli.variant.name() {
                return Err(CliError::usage(format!(
                    "规则配置文件中的预设 `{file_preset}` 属于变种 `{}`，与 --variant {} 不匹配",
                    preset_config.variant().name,
                    cli.variant.name()
                )));
            }
            preset = preset_config.id.clone();
        }
        overrides.extend(patch.overrides.keys().cloned());
        config.apply(&patch).map_err(config_error)?;
    }

    let echo = if cli.rule_preset.is_some() || cli.rules.is_some() {
        overrides.sort();
        overrides.dedup();
        Some(RuleConfigEcho {
            preset,
            id: config.id.clone(),
            overrides,
        })
    } else {
        None
    };
    Ok((config, echo))
}

/// 把库层配置错误映射为 usage 错误（退出码 2）。
pub fn config_error(error: ConfigError) -> CliError {
    CliError::usage(format!(
        "规则配置错误 [{}]：{}",
        config_kind_text(error.kind),
        error.message
    ))
}

fn config_kind_text(kind: mahjong_variants::ConfigErrorKind) -> &'static str {
    match kind {
        mahjong_variants::ConfigErrorKind::UnknownPreset => "UnknownPreset",
        mahjong_variants::ConfigErrorKind::UnknownKey => "UnknownKey",
        mahjong_variants::ConfigErrorKind::TypeMismatch => "TypeMismatch",
        mahjong_variants::ConfigErrorKind::OutOfRange => "OutOfRange",
        mahjong_variants::ConfigErrorKind::InvalidEnum => "InvalidEnum",
        mahjong_variants::ConfigErrorKind::IncompatibleVariant => "IncompatibleVariant",
        mahjong_variants::ConfigErrorKind::UnsupportedOption => "UnsupportedOption",
    }
}

/// 解析版本化规则配置 JSON：`{"version": 1, "preset": ..., "overrides": {...}}`。
fn parse_rules_file(text: &str, source: &str) -> Result<RuleConfigPatch, CliError> {
    let value: serde_json::Value = serde_json::from_str(text).map_err(|error| {
        CliError::usage(format!("规则配置文件 `{source}` 不是合法 JSON：{error}"))
    })?;
    let object = value
        .as_object()
        .ok_or_else(|| CliError::usage(format!("规则配置文件 `{source}` 必须是单个 JSON 对象")))?;
    for key in object.keys() {
        if !matches!(key.as_str(), "version" | "preset" | "overrides") {
            return Err(CliError::usage(format!(
                "规则配置文件 `{source}` 含未知字段 `{key}`，只支持 version / preset / overrides"
            )));
        }
    }
    let version = object.get("version").ok_or_else(|| {
        CliError::usage(format!(
            "规则配置文件 `{source}` 缺少必填字段 `version`（当前只支持 1）"
        ))
    })?;
    let version_number = version
        .as_u64()
        .filter(|v| *v <= u64::from(u32::MAX))
        .ok_or_else(|| {
            CliError::usage(format!(
                "规则配置文件 `{source}` 的 `version` 必须是整数，当前只支持 1"
            ))
        })?;
    if version_number != 1 {
        return Err(CliError::usage(format!(
            "规则配置文件 `{source}` 的 version 为 {version_number}，只支持版本 1"
        )));
    }
    let preset = match object.get("preset") {
        None => None,
        Some(serde_json::Value::String(text)) => Some(text.clone()),
        Some(_) => {
            return Err(CliError::usage(format!(
                "规则配置文件 `{source}` 的 `preset` 必须是字符串"
            )))
        }
    };
    let mut overrides = std::collections::BTreeMap::new();
    if let Some(overrides_value) = object.get("overrides") {
        let overrides_object = overrides_value.as_object().ok_or_else(|| {
            CliError::usage(format!("规则配置文件 `{source}` 的 `overrides` 必须是对象"))
        })?;
        for (key, value) in overrides_object {
            let config_value = match value {
                serde_json::Value::Bool(b) => ConfigValue::Bool(*b),
                serde_json::Value::Number(n) => {
                    n.as_i64().map(ConfigValue::Int).ok_or_else(|| {
                        CliError::usage(format!(
                            "规则配置文件 `{source}` 中 `{key}` 必须是整数、布尔或字符串"
                        ))
                    })?
                }
                serde_json::Value::String(s) => ConfigValue::Text(s.clone()),
                _ => {
                    return Err(CliError::usage(format!(
                        "规则配置文件 `{source}` 中 `{key}` 必须是整数、布尔或字符串"
                    )))
                }
            };
            overrides.insert(key.clone(), config_value);
        }
    }
    Ok(RuleConfigPatch { preset, overrides })
}

/// 第一步：命令与规则模式的合法性检查。
///
/// `score` 只支持日麻；其余分析命令支持 `riichi`、`sichuan`、`mcr`。
/// 不支持的组合以 usage 错误拒绝（退出码 2），不静默回退到日麻。
pub fn resolve_command(cli: &Cli, command: &'static str) -> Result<Variant, CliError> {
    if command == "score" {
        if cli.variant != VariantName::Riichi {
            return Err(CliError::usage(format!(
                "命令 `score` 不支持规则模式 `{}`：MCR 无番符点数查询，目前只支持 `riichi`",
                cli.variant.name()
            )));
        }
        return Ok(Variant::riichi());
    }
    Ok(cli.variant.variant())
}

/// 第二步：按最终生效的 `RuleConfig` 解析定缺。
///
/// 是否必填由 `config.variant().requires_lack_suit` 决定，而不是基础
/// `Variant::sichuan()`，因此 `structural.requires_lack_suit = false` 时
/// 允许省略 `--lack-suit`。非川麻模式给出 `--lack-suit` 一律拒绝。
pub fn resolve_lack(
    cli: &Cli,
    config: &RuleConfig,
    lack: Option<SuitArg>,
    command: &'static str,
) -> Result<Option<Suit>, CliError> {
    if command == "score" {
        if lack.is_some() {
            return Err(CliError::usage("--lack-suit 只在 --variant sichuan 下可用"));
        }
        return Ok(None);
    }

    match cli.variant {
        VariantName::Sichuan => {
            let Some(suit) = lack else {
                if config.variant().requires_lack_suit {
                    return Err(CliError::usage(
                        "川麻模式必须用 --lack-suit m|p|s 指定定缺花色（当前配置要求定缺；可用 structural.requires_lack_suit = false 关闭）",
                    ));
                }
                return Ok(None);
            };
            config.variant().validate_lack_suit(Some(suit.suit()))?;
            Ok(Some(suit.suit()))
        }
        _ => {
            if lack.is_some() {
                return Err(CliError::usage("--lack-suit 只在 --variant sichuan 下可用"));
            }
            Ok(None)
        }
    }
}

/// 解析逗号分隔的副露文本；空串视为无副露。
pub fn parse_melds(text: Option<&str>) -> Result<Vec<Meld>, CliError> {
    let Some(text) = text else {
        return Ok(Vec::new());
    };
    if text.trim().is_empty() {
        return Ok(Vec::new());
    }
    text.split(',')
        .map(|part| Meld::parse_with_concealed_kong(part.trim(), false).map_err(CliError::from))
        .collect()
}

/// 解析一组牌张。
pub fn parse_tile_list(text: &str) -> Result<Vec<Tile>, CliError> {
    let tiles = parse_tiles(text).map_err(CliError::from)?;
    if tiles.is_empty() {
        return Err(CliError::usage("牌张不能为空"));
    }
    Ok(tiles)
}

/// 解析恰好一张牌，并确认它在当前牌集中。
pub fn parse_single_tile(text: &str, catalog: &Catalog) -> Result<Tile, CliError> {
    let tiles = parse_tiles(text).map_err(CliError::from)?;
    if tiles.len() != 1 {
        return Err(CliError::usage(format!(
            "`{text}` 必须是恰好一张牌，例如 `2z`"
        )));
    }
    let tile = tiles[0];
    if !catalog.contains(tile) {
        return Err(CliError::usage(format!("牌张 `{tile}` 不在当前规则牌集中")));
    }
    Ok(tile)
}
