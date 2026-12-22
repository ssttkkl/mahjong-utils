//! 统一规则配置：`RuleConfig` 组合 `Variant`（结构）与变种计分配置（`EngineConfig`）。
//!
//! 配置只改变声明字段，通用算法不按变种名分支：`structural.*` 覆盖克隆后的
//! [`Variant`] 字段，`riichi.*` / `sichuan.*` / `mcr.*` 覆盖对应引擎配置。
//! 库层不引入 serde；CLI 负责 JSON 解析与错误映射。

use std::collections::BTreeMap;
use std::fmt;

use mahjong_core::{
    hand_efficiency, meld_efficiency, EfficiencyInfo, Error, Hand, HandContext, MeldEfficiency,
    MeldEfficiencyOptions, Tile, Variant,
};

use crate::mcr::{McrConfig, McrEngine};
use crate::riichi::RiichiConfig;
use crate::sichuan::SichuanConfig;

/// 结构选项：起和番。
pub const KEY_MIN_FAN: &str = "structural.min_fan";
/// 结构选项：是否允许吃。
pub const KEY_ALLOWS_CHI: &str = "structural.allows_chi";
/// 结构选项：开局是否必须声明定缺。
pub const KEY_REQUIRES_LACK_SUIT: &str = "structural.requires_lack_suit";
/// 结构选项：七对是否允许四张同种牌计为两个对子。
pub const KEY_SEVEN_PAIRS_ALLOWS_QUAD: &str = "structural.seven_pairs_allows_quad";

/// 配置值。`Text` 只用于枚举型选项，取值必须在 `OptionKind::Enum` 列表中。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfigValue {
    /// 布尔开关。
    Bool(bool),
    /// 整数（番值、底分、封顶、倍率、起和番）。
    Int(i64),
    /// 枚举型选项的文本取值。
    Text(String),
}

/// 可配置项的值类型与取值范围。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionKind {
    /// 布尔开关。
    Bool,
    /// 整数，闭区间 `[min, max]`。
    Int { min: i64, max: i64 },
    /// 枚举，合法取值为列表中的字符串。
    Enum(&'static [&'static str]),
}

/// 一个可配置项的 schema：稳定点分 key、类型、默认值、说明与当前可用性。
#[derive(Clone, Debug)]
pub struct RuleOptionSpec {
    /// 稳定点分 key，前缀为 `structural.*`、`riichi.*`、`sichuan.*`、`mcr.*`。
    pub key: &'static str,
    /// 值类型与范围。
    pub kind: OptionKind,
    /// 默认值。
    pub default: ConfigValue,
    /// 说明。
    pub description: &'static str,
    /// 当前是否可用；不可用选项被覆盖时返回 `UnsupportedOption`。
    pub available: bool,
}

/// 配置错误分类。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfigErrorKind {
    /// 未知 preset 名。
    UnknownPreset,
    /// 未知配置 key。
    UnknownKey,
    /// 值类型与 schema 不匹配。
    TypeMismatch,
    /// 整数越出声明范围。
    OutOfRange,
    /// 枚举取值不在列表中。
    InvalidEnum,
    /// `variant` 与计分配置族不匹配，或结构组合非法。
    IncompatibleVariant,
    /// 选项已声明但尚未接线，覆盖必须拒绝而不是静默忽略。
    UnsupportedOption,
}

/// 配置错误。`key` 指明出错的 preset 或配置 key，`message` 中同样包含该信息。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigError {
    /// 出错的 preset 名或配置 key。
    pub key: String,
    /// 错误分类。
    pub kind: ConfigErrorKind,
    /// 错误信息（包含 key）。
    pub message: String,
}

impl ConfigError {
    fn new(
        key: impl Into<String>,
        kind: ConfigErrorKind,
        message: impl Into<String>,
    ) -> ConfigError {
        ConfigError {
            key: key.into(),
            kind,
            message: message.into(),
        }
    }

    /// 未知 preset。
    pub fn unknown_preset(name: &str) -> ConfigError {
        ConfigError::new(
            name.to_owned(),
            ConfigErrorKind::UnknownPreset,
            format!(
                "未知规则预设 `{name}`，可用预设：{}",
                PRESET_NAMES.join(", ")
            ),
        )
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ConfigError {}

/// 配置补丁：可选 preset 加按 key 的覆盖集合。
///
/// 应用时先加载 preset，再逐项覆盖；未给出的 key 保持 preset 值；任一 key 非法时
/// 整个补丁原子失败，配置不被部分应用。
#[derive(Clone, Debug, Default)]
pub struct RuleConfigPatch {
    /// 基线 preset 名，大小写不敏感。
    pub preset: Option<String>,
    /// 按稳定 key 的覆盖，按 key 排序存储。
    pub overrides: BTreeMap<String, ConfigValue>,
}

impl RuleConfigPatch {
    /// 构造只含覆盖的补丁。
    pub fn overrides(overrides: &[(&str, ConfigValue)]) -> RuleConfigPatch {
        RuleConfigPatch {
            preset: None,
            overrides: overrides
                .iter()
                .map(|(key, value)| (key.to_string(), value.clone()))
                .collect(),
        }
    }
}

/// 变种计分配置。与 `Variant` 的结构字段分离：番值、支付、杠分和计分开关都在这里。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EngineConfig {
    /// 日麻。
    Riichi(RiichiConfig),
    /// 川麻。
    Sichuan(SichuanConfig),
    /// 国标。
    Mcr(McrConfig),
}

/// 统一规则配置：一个 [`Variant`] 加一个与之匹配的 [`EngineConfig`]。
#[derive(Clone, Debug)]
pub struct RuleConfig {
    /// preset 规范名；应用过覆盖后为 `custom`。
    pub id: String,
    /// 结构描述（牌集、手牌张数、和牌形态、结构选项）。
    pub variant: Variant,
    /// 变种计分配置。
    pub engine: EngineConfig,
}

/// 内置 preset 规范名，按字典序排列。
pub const PRESET_NAMES: [&str; 3] = ["mcr-official", "riichi-standard", "sichuan-chengdu"];

/// preset 名 → 所属变种。
const PRESET_VARIANTS: [(&str, &str); 3] = [
    ("mcr-official", "mcr"),
    ("riichi-standard", "riichi"),
    ("sichuan-chengdu", "sichuan"),
];

fn canonical_preset(name: &str) -> Option<&'static str> {
    let lowered = name.to_ascii_lowercase();
    PRESET_VARIANTS
        .iter()
        .find(|(preset, _)| *preset == lowered)
        .map(|(preset, _)| *preset)
}

fn build_preset(canonical: &str) -> RuleConfig {
    let id = canonical.to_owned();
    match canonical {
        "riichi-standard" => RuleConfig {
            id,
            variant: Variant::riichi(),
            engine: EngineConfig::Riichi(RiichiConfig::default()),
        },
        "sichuan-chengdu" => RuleConfig {
            id,
            variant: Variant::sichuan(),
            engine: EngineConfig::Sichuan(SichuanConfig::default()),
        },
        "mcr-official" => RuleConfig {
            id,
            variant: Variant::mcr(),
            engine: EngineConfig::Mcr(McrConfig::default()),
        },
        other => unreachable!("canonical preset 必须已登记：{other}"),
    }
}

impl RuleConfig {
    /// 按 preset 名构造配置，大小写不敏感；未知名称返回 `UnknownPreset`。
    pub fn by_preset(name: &str) -> Result<RuleConfig, ConfigError> {
        canonical_preset(name)
            .map(build_preset)
            .ok_or_else(|| ConfigError::unknown_preset(name))
    }

    /// 取某个变种的默认 preset；`variant` 保持传入的结构描述。
    pub fn for_variant(variant: Variant) -> RuleConfig {
        let canonical = match variant.name {
            "sichuan" => "sichuan-chengdu",
            "mcr" => "mcr-official",
            _ => "riichi-standard",
        };
        let mut config = build_preset(canonical);
        config.variant = variant;
        config
    }

    /// 全部内置 preset 的规范名。
    pub fn preset_names() -> &'static [&'static str] {
        &PRESET_NAMES
    }

    /// 当前结构描述。
    pub fn variant(&self) -> &Variant {
        &self.variant
    }

    /// 当前变种适用的选项 schema，顺序稳定。
    pub fn specs(&self) -> &'static [RuleOptionSpec] {
        match self.variant.name {
            "sichuan" => SICHUAN_SPECS,
            "mcr" => MCR_SPECS,
            _ => RIICHI_SPECS,
        }
    }

    /// 校验配置内部一致：计分配置族必须与变种匹配，结构组合必须合法。
    pub fn validate(&self) -> Result<(), ConfigError> {
        let engine_matches = matches!(
            (self.variant.name, &self.engine),
            ("riichi", EngineConfig::Riichi(_))
                | ("sichuan", EngineConfig::Sichuan(_))
                | ("mcr", EngineConfig::Mcr(_))
        );
        if !engine_matches {
            return Err(ConfigError::new(
                self.variant.name.to_owned(),
                ConfigErrorKind::IncompatibleVariant,
                format!("规则模式 `{}` 不能搭配当前计分配置族", self.variant.name),
            ));
        }
        if self.variant.requires_lack_suit && !self.variant.supports_lack_suit {
            return Err(ConfigError::new(
                KEY_REQUIRES_LACK_SUIT.to_owned(),
                ConfigErrorKind::IncompatibleVariant,
                "structural.requires_lack_suit = true 要求该变种支持定缺（supports_lack_suit）"
                    .to_owned(),
            ));
        }
        Ok(())
    }

    /// 应用补丁：先加载 preset（必须与当前变种同族），再逐项覆盖。
    /// 任一 key 非法时原子失败，配置保持不变。
    pub fn apply(&mut self, patch: &RuleConfigPatch) -> Result<(), ConfigError> {
        let mut next = self.clone();
        if let Some(preset) = &patch.preset {
            let canonical =
                canonical_preset(preset).ok_or_else(|| ConfigError::unknown_preset(preset))?;
            let built = build_preset(canonical);
            if built.variant.name != next.variant.name {
                return Err(ConfigError::new(
                    preset.clone(),
                    ConfigErrorKind::IncompatibleVariant,
                    format!(
                        "规则预设 `{preset}` 属于变种 `{}`，与当前变种 `{}` 不匹配",
                        built.variant.name, next.variant.name
                    ),
                ));
            }
            next = built;
        }
        if !patch.overrides.is_empty() {
            next.id = "custom".to_owned();
        }
        for (key, value) in &patch.overrides {
            next.apply_one(key, value)?;
        }
        next.validate()?;
        *self = next;
        Ok(())
    }

    /// 校验并设置单个 key；未知 key、不可用选项、类型/范围/枚举非法都会拒绝。
    fn apply_one(&mut self, key: &str, value: &ConfigValue) -> Result<(), ConfigError> {
        let spec = self
            .specs()
            .iter()
            .find(|spec| spec.key == key)
            .ok_or_else(|| {
                ConfigError::new(
                    key.to_owned(),
                    ConfigErrorKind::UnknownKey,
                    format!("未知配置项 `{key}`"),
                )
            })?;
        if !spec.available {
            return Err(ConfigError::new(
                key.to_owned(),
                ConfigErrorKind::UnsupportedOption,
                format!("配置项 `{key}` 已声明但尚未接线，暂不支持覆盖"),
            ));
        }
        match (&spec.kind, value) {
            (OptionKind::Bool, ConfigValue::Bool(_)) => {}
            (OptionKind::Int { min, max }, ConfigValue::Int(v)) => {
                if *v < *min || *v > *max {
                    return Err(ConfigError::new(
                        key.to_owned(),
                        ConfigErrorKind::OutOfRange,
                        format!("配置项 `{key}` 的值 {v} 超出范围 [{min}, {max}]"),
                    ));
                }
            }
            (OptionKind::Enum(list), ConfigValue::Text(text)) => {
                if !list.contains(&text.as_str()) {
                    return Err(ConfigError::new(
                        key.to_owned(),
                        ConfigErrorKind::InvalidEnum,
                        format!("配置项 `{key}` 的值 `{text}` 不在枚举 {list:?} 中"),
                    ));
                }
            }
            _ => {
                return Err(ConfigError::new(
                    key.to_owned(),
                    ConfigErrorKind::TypeMismatch,
                    format!("配置项 `{key}` 的类型与 schema 不匹配：{value:?}"),
                ));
            }
        }
        self.set(key, value);
        Ok(())
    }

    /// 设置单个已校验的 key。只修改声明字段，不触碰牌集、手牌张数、和牌形态与副露上限。
    fn set(&mut self, key: &str, value: &ConfigValue) {
        match key {
            KEY_MIN_FAN => {
                if let ConfigValue::Int(v) = value {
                    self.variant.min_fan = *v as u16;
                }
            }
            KEY_ALLOWS_CHI => {
                if let ConfigValue::Bool(b) = value {
                    self.variant.allows_chi = *b;
                }
            }
            KEY_REQUIRES_LACK_SUIT => {
                if let ConfigValue::Bool(b) = value {
                    self.variant.requires_lack_suit = *b;
                }
            }
            KEY_SEVEN_PAIRS_ALLOWS_QUAD => {
                if let ConfigValue::Bool(b) = value {
                    self.variant.seven_pairs_allows_quad = *b;
                }
            }
            _ => match &mut self.engine {
                EngineConfig::Riichi(config) => match key {
                    "riichi.unlimited_points" => config.unlimited_points = bool_value(value),
                    "riichi.allow_open_all_simples" => {
                        config.allow_open_all_simples = bool_value(value)
                    }
                    "riichi.double_wind_pair_four_fu" => {
                        config.double_wind_pair_four_fu = bool_value(value)
                    }
                    "riichi.round_up_mangan" => config.round_up_mangan = bool_value(value),
                    "riichi.counted_limit" => config.counted_limit = bool_value(value),
                    "riichi.multiple_limits" => config.multiple_limits = bool_value(value),
                    "riichi.compound_limits" => config.compound_limits = bool_value(value),
                    "riichi.allow_no_yaku" => config.allow_no_yaku = bool_value(value),
                    "riichi.ron_winning_pung_open" => {
                        config.ron_winning_pung_open = bool_value(value)
                    }
                    _ => {}
                },
                EngineConfig::Sichuan(config) => match key {
                    "sichuan.base" => config.base = int_value(value) as u32,
                    "sichuan.cap" => config.cap = int_value(value) as u8,
                    "sichuan.self_draw_fan" => config.self_draw_fan = int_value(value) as u8,
                    "sichuan.gen_fan" => config.gen_fan = int_value(value) as u8,
                    "sichuan.fans.ping_hu" => config.fans.ping_hu = int_value(value) as u8,
                    "sichuan.fans.dui_dui_hu" => config.fans.dui_dui_hu = int_value(value) as u8,
                    "sichuan.fans.qing_yi_se" => config.fans.qing_yi_se = int_value(value) as u8,
                    "sichuan.fans.qi_dui" => config.fans.qi_dui = int_value(value) as u8,
                    "sichuan.fans.long_qi_dui" => config.fans.long_qi_dui = int_value(value) as u8,
                    "sichuan.fans.qing_dui" => config.fans.qing_dui = int_value(value) as u8,
                    "sichuan.fans.jiang_dui" => config.fans.jiang_dui = int_value(value) as u8,
                    "sichuan.fans.yao_jiu" => config.fans.yao_jiu = int_value(value) as u8,
                    "sichuan.fans.dai_yao_jiu" => config.fans.dai_yao_jiu = int_value(value) as u8,
                    "sichuan.fans.jin_gou_diao" => {
                        config.fans.jin_gou_diao = int_value(value) as u8
                    }
                    "sichuan.fans.shi_ba_luo_han" => {
                        config.fans.shi_ba_luo_han = int_value(value) as u8
                    }
                    "sichuan.kong.direct" => config.kong.direct = int_value(value) as u32,
                    "sichuan.kong.added" => config.kong.added = int_value(value) as u32,
                    "sichuan.kong.concealed" => config.kong.concealed = int_value(value) as u32,
                    "sichuan.kong.enabled" => config.kong.enabled = bool_value(value),
                    _ => {}
                },
                EngineConfig::Mcr(config) => match key {
                    "mcr.flower_value" => config.flower_value = int_value(value) as u16,
                    "mcr.no_fan_hand_value" => config.no_fan_hand_value = int_value(value) as u16,
                    "mcr.one_open_one_concealed_kong_five_fan" => {
                        config.one_open_one_concealed_kong_five_fan = bool_value(value)
                    }
                    _ => {}
                },
            },
        }
    }

    /// 当前有效配置，按 key 排序。值可以完整重建计分配置，无隐式默认。
    pub fn effective(&self) -> BTreeMap<String, ConfigValue> {
        let mut map = BTreeMap::new();
        map.insert(
            KEY_MIN_FAN.to_owned(),
            ConfigValue::Int(i64::from(self.variant.min_fan)),
        );
        map.insert(
            KEY_ALLOWS_CHI.to_owned(),
            ConfigValue::Bool(self.variant.allows_chi),
        );
        map.insert(
            KEY_REQUIRES_LACK_SUIT.to_owned(),
            ConfigValue::Bool(self.variant.requires_lack_suit),
        );
        map.insert(
            KEY_SEVEN_PAIRS_ALLOWS_QUAD.to_owned(),
            ConfigValue::Bool(self.variant.seven_pairs_allows_quad),
        );
        match &self.engine {
            EngineConfig::Riichi(config) => {
                map.insert(
                    "riichi.unlimited_points".to_owned(),
                    ConfigValue::Bool(config.unlimited_points),
                );
                map.insert(
                    "riichi.allow_open_all_simples".to_owned(),
                    ConfigValue::Bool(config.allow_open_all_simples),
                );
                map.insert(
                    "riichi.double_wind_pair_four_fu".to_owned(),
                    ConfigValue::Bool(config.double_wind_pair_four_fu),
                );
                map.insert(
                    "riichi.round_up_mangan".to_owned(),
                    ConfigValue::Bool(config.round_up_mangan),
                );
                map.insert(
                    "riichi.counted_limit".to_owned(),
                    ConfigValue::Bool(config.counted_limit),
                );
                map.insert(
                    "riichi.multiple_limits".to_owned(),
                    ConfigValue::Bool(config.multiple_limits),
                );
                map.insert(
                    "riichi.compound_limits".to_owned(),
                    ConfigValue::Bool(config.compound_limits),
                );
                map.insert(
                    "riichi.allow_no_yaku".to_owned(),
                    ConfigValue::Bool(config.allow_no_yaku),
                );
                map.insert(
                    "riichi.ron_winning_pung_open".to_owned(),
                    ConfigValue::Bool(config.ron_winning_pung_open),
                );
            }
            EngineConfig::Sichuan(config) => {
                map.insert(
                    "sichuan.base".to_owned(),
                    ConfigValue::Int(i64::from(config.base)),
                );
                map.insert(
                    "sichuan.cap".to_owned(),
                    ConfigValue::Int(i64::from(config.cap)),
                );
                map.insert(
                    "sichuan.self_draw_fan".to_owned(),
                    ConfigValue::Int(i64::from(config.self_draw_fan)),
                );
                map.insert(
                    "sichuan.gen_fan".to_owned(),
                    ConfigValue::Int(i64::from(config.gen_fan)),
                );
                let fans = &config.fans;
                let fan_keys: [(&str, u8); 11] = [
                    ("sichuan.fans.ping_hu", fans.ping_hu),
                    ("sichuan.fans.dui_dui_hu", fans.dui_dui_hu),
                    ("sichuan.fans.qing_yi_se", fans.qing_yi_se),
                    ("sichuan.fans.qi_dui", fans.qi_dui),
                    ("sichuan.fans.long_qi_dui", fans.long_qi_dui),
                    ("sichuan.fans.qing_dui", fans.qing_dui),
                    ("sichuan.fans.jiang_dui", fans.jiang_dui),
                    ("sichuan.fans.yao_jiu", fans.yao_jiu),
                    ("sichuan.fans.dai_yao_jiu", fans.dai_yao_jiu),
                    ("sichuan.fans.jin_gou_diao", fans.jin_gou_diao),
                    ("sichuan.fans.shi_ba_luo_han", fans.shi_ba_luo_han),
                ];
                for (key, value) in fan_keys {
                    map.insert(key.to_owned(), ConfigValue::Int(i64::from(value)));
                }
                map.insert(
                    "sichuan.kong.direct".to_owned(),
                    ConfigValue::Int(i64::from(config.kong.direct)),
                );
                map.insert(
                    "sichuan.kong.added".to_owned(),
                    ConfigValue::Int(i64::from(config.kong.added)),
                );
                map.insert(
                    "sichuan.kong.concealed".to_owned(),
                    ConfigValue::Int(i64::from(config.kong.concealed)),
                );
                map.insert(
                    "sichuan.kong.enabled".to_owned(),
                    ConfigValue::Bool(config.kong.enabled),
                );
            }
            EngineConfig::Mcr(config) => {
                map.insert(
                    "mcr.flower_value".to_owned(),
                    ConfigValue::Int(i64::from(config.flower_value)),
                );
                map.insert(
                    "mcr.no_fan_hand_value".to_owned(),
                    ConfigValue::Int(i64::from(config.no_fan_hand_value)),
                );
                map.insert(
                    "mcr.one_open_one_concealed_kong_five_fan".to_owned(),
                    ConfigValue::Bool(config.one_open_one_concealed_kong_five_fan),
                );
            }
        }
        map
    }

    /// 日麻配置；变种不匹配时返回 `IncompatibleVariant`。
    pub fn riichi_config(&self) -> Result<&RiichiConfig, ConfigError> {
        match &self.engine {
            EngineConfig::Riichi(config) => Ok(config),
            _ => Err(self.incompatible()),
        }
    }

    /// 川麻配置；变种不匹配时返回 `IncompatibleVariant`。
    pub fn sichuan_config(&self) -> Result<&SichuanConfig, ConfigError> {
        match &self.engine {
            EngineConfig::Sichuan(config) => Ok(config),
            _ => Err(self.incompatible()),
        }
    }

    /// 国标配置；变种不匹配时返回 `IncompatibleVariant`。
    pub fn mcr_config(&self) -> Result<&McrConfig, ConfigError> {
        match &self.engine {
            EngineConfig::Mcr(config) => Ok(config),
            _ => Err(self.incompatible()),
        }
    }

    /// 以 `structural.min_fan` 构造现有国标引擎；两者使用同一来源。
    pub fn mcr_engine(&self) -> Result<McrEngine, ConfigError> {
        let config = self.mcr_config()?;
        Ok(config.engine(self.variant.min_fan))
    }

    fn incompatible(&self) -> ConfigError {
        ConfigError::new(
            self.variant.name.to_owned(),
            ConfigErrorKind::IncompatibleVariant,
            format!("规则模式 `{}` 不搭配当前计分配置族", self.variant.name),
        )
    }
}

fn bool_value(value: &ConfigValue) -> bool {
    match value {
        ConfigValue::Bool(b) => *b,
        _ => unreachable!("写入前已按 schema 校验类型"),
    }
}

fn int_value(value: &ConfigValue) -> i64 {
    match value {
        ConfigValue::Int(v) => *v,
        _ => unreachable!("写入前已按 schema 校验类型"),
    }
}

/// CLI 分析入口是否支持该变种的计分引擎（riichi / sichuan / mcr 均可用）。
pub fn engine_available_for_analysis(_variant_name: &str) -> bool {
    true
}

/// 按规则配置的向听分析：结构字段（七对四张同牌等）取 `config.variant`。
pub fn hand_efficiency_with_config(
    hand: &Hand,
    config: &RuleConfig,
    ctx: &HandContext,
) -> Result<EfficiencyInfo, Error> {
    hand_efficiency(hand, config.variant(), ctx)
}

/// 按规则配置的副露机会分析：是否允许吃由 `config.variant.allows_chi` 与
/// `options.allow_chow` 共同决定，牌集仍取 `config.variant`。
pub fn meld_efficiency_with_config(
    hand: &Hand,
    chance: Tile,
    config: &RuleConfig,
    ctx: &HandContext,
    options: &MeldEfficiencyOptions,
) -> Result<MeldEfficiency, Error> {
    meld_efficiency(hand, chance, config.variant(), ctx, options)
}

const INT_FAN_RANGE: OptionKind = OptionKind::Int { min: 0, max: 255 };
const INT_U16_RANGE: OptionKind = OptionKind::Int {
    min: 0,
    max: u16::MAX as i64,
};
const INT_U32_RANGE: OptionKind = OptionKind::Int {
    min: 0,
    max: u32::MAX as i64,
};

/// 日麻选项 schema（含 `structural.*`）。
pub const RIICHI_SPECS: &[RuleOptionSpec] = &[
    RuleOptionSpec {
        key: KEY_MIN_FAN,
        kind: INT_U16_RANGE,
        default: ConfigValue::Int(0),
        description: "起和番；0 表示无起和限制（日麻默认）",
        available: true,
    },
    RuleOptionSpec {
        key: KEY_ALLOWS_CHI,
        kind: OptionKind::Bool,
        default: ConfigValue::Bool(true),
        description: "是否允许吃",
        available: true,
    },
    RuleOptionSpec {
        key: KEY_REQUIRES_LACK_SUIT,
        kind: OptionKind::Bool,
        default: ConfigValue::Bool(false),
        description: "开局是否必须声明定缺",
        available: true,
    },
    RuleOptionSpec {
        key: KEY_SEVEN_PAIRS_ALLOWS_QUAD,
        kind: OptionKind::Bool,
        default: ConfigValue::Bool(false),
        description: "七对是否允许四张同种牌计为两个对子",
        available: true,
    },
    RuleOptionSpec {
        key: "riichi.unlimited_points",
        kind: OptionKind::Bool,
        default: ConfigValue::Bool(false),
        description: "青天井：点数不封顶，役满与普通役种复合",
        available: true,
    },
    RuleOptionSpec {
        key: "riichi.allow_open_all_simples",
        kind: OptionKind::Bool,
        default: ConfigValue::Bool(true),
        description: "是否允许食断（副露断幺）",
        available: true,
    },
    RuleOptionSpec {
        key: "riichi.double_wind_pair_four_fu",
        kind: OptionKind::Bool,
        default: ConfigValue::Bool(true),
        description: "连风雀头是否记 4 符",
        available: true,
    },
    RuleOptionSpec {
        key: "riichi.round_up_mangan",
        kind: OptionKind::Bool,
        default: ConfigValue::Bool(false),
        description: "是否有切上满贯",
        available: true,
    },
    RuleOptionSpec {
        key: "riichi.counted_limit",
        kind: OptionKind::Bool,
        default: ConfigValue::Bool(true),
        description: "是否有累计役满",
        available: true,
    },
    RuleOptionSpec {
        key: "riichi.multiple_limits",
        kind: OptionKind::Bool,
        default: ConfigValue::Bool(true),
        description: "是否有多倍役满",
        available: true,
    },
    RuleOptionSpec {
        key: "riichi.compound_limits",
        kind: OptionKind::Bool,
        default: ConfigValue::Bool(true),
        description: "是否有复合役满",
        available: true,
    },
    RuleOptionSpec {
        key: "riichi.allow_no_yaku",
        kind: OptionKind::Bool,
        default: ConfigValue::Bool(false),
        description: "是否允许无役和牌",
        available: true,
    },
    RuleOptionSpec {
        key: "riichi.ron_winning_pung_open",
        kind: OptionKind::Bool,
        default: ConfigValue::Bool(true),
        description:
            "荣和双碰时，和牌张完成的刻子是否按明刻计符且不计入暗刻；false 时按暗刻计符并计入暗刻",
        available: true,
    },
];

/// 川麻选项 schema（含 `structural.*`）。
pub const SICHUAN_SPECS: &[RuleOptionSpec] = &[
    RuleOptionSpec {
        key: KEY_MIN_FAN,
        kind: INT_U16_RANGE,
        default: ConfigValue::Int(0),
        description: "起和番；0 表示无起和限制（川麻默认）",
        available: true,
    },
    RuleOptionSpec {
        key: KEY_ALLOWS_CHI,
        kind: OptionKind::Bool,
        default: ConfigValue::Bool(false),
        description: "是否允许吃",
        available: true,
    },
    RuleOptionSpec {
        key: KEY_REQUIRES_LACK_SUIT,
        kind: OptionKind::Bool,
        default: ConfigValue::Bool(true),
        description: "开局是否必须声明定缺",
        available: true,
    },
    RuleOptionSpec {
        key: KEY_SEVEN_PAIRS_ALLOWS_QUAD,
        kind: OptionKind::Bool,
        default: ConfigValue::Bool(true),
        description: "七对是否允许四张同种牌计为两个对子",
        available: true,
    },
    RuleOptionSpec {
        key: "sichuan.base",
        kind: OptionKind::Int {
            min: 1,
            max: u32::MAX as i64,
        },
        default: ConfigValue::Int(1),
        description: "底分",
        available: true,
    },
    RuleOptionSpec {
        key: "sichuan.cap",
        kind: INT_FAN_RANGE,
        default: ConfigValue::Int(0),
        description: "封顶番数；0 表示不封顶",
        available: true,
    },
    RuleOptionSpec {
        key: "sichuan.self_draw_fan",
        kind: INT_FAN_RANGE,
        default: ConfigValue::Int(1),
        description: "自摸加番",
        available: true,
    },
    RuleOptionSpec {
        key: "sichuan.gen_fan",
        kind: INT_FAN_RANGE,
        default: ConfigValue::Int(1),
        description: "每根加番",
        available: true,
    },
    RuleOptionSpec {
        key: "sichuan.fans.ping_hu",
        kind: INT_FAN_RANGE,
        default: ConfigValue::Int(1),
        description: "平胡番值；0 表示关闭该番型",
        available: true,
    },
    RuleOptionSpec {
        key: "sichuan.fans.dui_dui_hu",
        kind: INT_FAN_RANGE,
        default: ConfigValue::Int(1),
        description: "对对胡番值",
        available: true,
    },
    RuleOptionSpec {
        key: "sichuan.fans.qing_yi_se",
        kind: INT_FAN_RANGE,
        default: ConfigValue::Int(4),
        description: "清一色番值",
        available: true,
    },
    RuleOptionSpec {
        key: "sichuan.fans.qi_dui",
        kind: INT_FAN_RANGE,
        default: ConfigValue::Int(4),
        description: "七对番值",
        available: true,
    },
    RuleOptionSpec {
        key: "sichuan.fans.long_qi_dui",
        kind: INT_FAN_RANGE,
        default: ConfigValue::Int(8),
        description: "龙七对番值",
        available: true,
    },
    RuleOptionSpec {
        key: "sichuan.fans.qing_dui",
        kind: INT_FAN_RANGE,
        default: ConfigValue::Int(8),
        description: "清对番值",
        available: true,
    },
    RuleOptionSpec {
        key: "sichuan.fans.jiang_dui",
        kind: INT_FAN_RANGE,
        default: ConfigValue::Int(8),
        description: "将对番值",
        available: true,
    },
    RuleOptionSpec {
        key: "sichuan.fans.yao_jiu",
        kind: INT_FAN_RANGE,
        default: ConfigValue::Int(8),
        description: "幺九番值",
        available: true,
    },
    RuleOptionSpec {
        key: "sichuan.fans.dai_yao_jiu",
        kind: INT_FAN_RANGE,
        default: ConfigValue::Int(4),
        description: "带幺九番值",
        available: true,
    },
    RuleOptionSpec {
        key: "sichuan.fans.jin_gou_diao",
        kind: INT_FAN_RANGE,
        default: ConfigValue::Int(4),
        description: "金钩钓番值",
        available: true,
    },
    RuleOptionSpec {
        key: "sichuan.fans.shi_ba_luo_han",
        kind: INT_FAN_RANGE,
        default: ConfigValue::Int(16),
        description: "十八罗汉番值",
        available: true,
    },
    RuleOptionSpec {
        key: "sichuan.kong.direct",
        kind: INT_U32_RANGE,
        default: ConfigValue::Int(3),
        description: "直杠倍率（由放杠者支付）",
        available: true,
    },
    RuleOptionSpec {
        key: "sichuan.kong.added",
        kind: INT_U32_RANGE,
        default: ConfigValue::Int(2),
        description: "补杠每家倍率",
        available: true,
    },
    RuleOptionSpec {
        key: "sichuan.kong.concealed",
        kind: INT_U32_RANGE,
        default: ConfigValue::Int(2),
        description: "暗杠每家倍率",
        available: true,
    },
    RuleOptionSpec {
        key: "sichuan.kong.enabled",
        kind: OptionKind::Bool,
        default: ConfigValue::Bool(true),
        description: "是否计杠分",
        available: true,
    },
];

/// 国标选项 schema（含 `structural.*`）。`mcr.*` 三项均已接线。
pub const MCR_SPECS: &[RuleOptionSpec] = &[
    RuleOptionSpec {
        key: KEY_MIN_FAN,
        kind: INT_U16_RANGE,
        default: ConfigValue::Int(8),
        description: "起和番；已接入现有 McrEngine::minimum_fan",
        available: true,
    },
    RuleOptionSpec {
        key: KEY_ALLOWS_CHI,
        kind: OptionKind::Bool,
        default: ConfigValue::Bool(true),
        description: "是否允许吃",
        available: true,
    },
    RuleOptionSpec {
        key: KEY_REQUIRES_LACK_SUIT,
        kind: OptionKind::Bool,
        default: ConfigValue::Bool(false),
        description: "开局是否必须声明定缺",
        available: true,
    },
    RuleOptionSpec {
        key: KEY_SEVEN_PAIRS_ALLOWS_QUAD,
        kind: OptionKind::Bool,
        default: ConfigValue::Bool(true),
        description: "七对是否允许四张同种牌计为两个对子",
        available: true,
    },
    RuleOptionSpec {
        key: "mcr.flower_value",
        kind: INT_U16_RANGE,
        default: ConfigValue::Int(1),
        description: "每张花牌番值；只影响花牌计分，不进入和牌形与向听",
        available: true,
    },
    RuleOptionSpec {
        key: "mcr.no_fan_hand_value",
        kind: INT_U16_RANGE,
        default: ConfigValue::Int(8),
        description: "无番和兜底番值；只在除花牌外没有任何番种时计入",
        available: true,
    },
    RuleOptionSpec {
        key: "mcr.one_open_one_concealed_kong_five_fan",
        kind: OptionKind::Bool,
        default: ConfigValue::Bool(false),
        description: "一明杠一暗杠计 5 番的可选口径；默认关闭，按 98 规则计明杠 1 + 暗杠 2",
        available: true,
    },
];
