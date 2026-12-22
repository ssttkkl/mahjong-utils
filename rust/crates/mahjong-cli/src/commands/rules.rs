use mahjong_variants::{engine_available_for_analysis, ConfigValue, OptionKind, RuleConfig};
use serde_json::{json, Value};

use super::common::RuleConfigEcho;
use super::Output;
use crate::args::Cli;
use crate::error::CliError;
use crate::render::messages::Messages;

/// `rules` 命令：列出内置 preset 与当前变种的选项 schema，不执行任何分析。
pub fn run(cli: &Cli, messages: &Messages) -> Result<Output, CliError> {
    let variant = cli.variant.variant();
    let config = RuleConfig::for_variant(variant.clone());
    let engine_available = engine_available_for_analysis(variant.name);

    let options: Vec<Value> = config
        .specs()
        .iter()
        .map(|spec| {
            let mut entry = json!({
                "key": spec.key,
                "kind": kind_name(&spec.kind),
                "default": value_json(&spec.default),
                "description": spec.description,
                "available": spec.available,
            });
            if let OptionKind::Int { min, max } = spec.kind {
                entry["min"] = json!(min);
                entry["max"] = json!(max);
            }
            if let OptionKind::Enum(values) = spec.kind {
                entry["values"] = json!(values);
            }
            entry
        })
        .collect();

    let data = json!({
        "presets": RuleConfig::preset_names(),
        "variant": variant.name,
        "engine_available": engine_available,
        "options": options,
    });

    Ok(Output {
        text: text(&config, engine_available, messages),
        data,
        rule_config: cli
            .rule_preset
            .is_some()
            .then(|| RuleConfigEcho {
                preset: config.id.clone(),
                id: config.id.clone(),
                overrides: Vec::new(),
            })
            .map(|echo| echo.to_json()),
    })
}

fn text(config: &RuleConfig, engine_available: bool, msg: &Messages) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "{}: {}\n",
        msg.presets,
        RuleConfig::preset_names().join(", ")
    ));
    let engine_state = if engine_available {
        msg.engine_available
    } else {
        msg.engine_unavailable
    };
    out.push_str(&format!(
        "{}: {} ({})\n",
        msg.variant,
        config.variant().name,
        engine_state
    ));
    out.push_str(&format!("{}:\n", msg.options));
    for spec in config.specs() {
        let kind = match spec.kind {
            OptionKind::Bool => "bool".to_owned(),
            OptionKind::Int { min, max } => format!("int {min}..={max}"),
            OptionKind::Enum(values) => format!("enum {}", values.join("|")),
        };
        let available = if spec.available {
            msg.available
        } else {
            msg.unavailable
        };
        out.push_str(&format!(
            "  {} [{}] {}: {} ({}) — {}\n",
            spec.key,
            kind,
            msg.default,
            default_text(&spec.default),
            available,
            spec.description
        ));
    }
    out
}

fn kind_name(kind: &OptionKind) -> &'static str {
    match kind {
        OptionKind::Bool => "bool",
        OptionKind::Int { .. } => "int",
        OptionKind::Enum(_) => "enum",
    }
}

fn value_json(value: &ConfigValue) -> Value {
    match value {
        ConfigValue::Bool(b) => Value::Bool(*b),
        ConfigValue::Int(v) => json!(v),
        ConfigValue::Text(s) => Value::String(s.clone()),
    }
}

fn default_text(value: &ConfigValue) -> String {
    match value {
        ConfigValue::Bool(b) => b.to_string(),
        ConfigValue::Int(v) => v.to_string(),
        ConfigValue::Text(s) => s.clone(),
    }
}
