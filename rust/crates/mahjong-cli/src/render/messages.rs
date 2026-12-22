use crate::args::Lang;

/// 三语文案表，字段语义对齐旧 CLI 的三语文案。
pub struct Messages {
    pub code: &'static str,
    pub variant: &'static str,
    pub agari: &'static str,
    pub tenpai: &'static str,
    pub advance: &'static str,
    pub advance_tiles: &'static str,
    pub advance_discard_choice: &'static str,
    pub good_shape_advance: &'static str,
    pub improvement: &'static str,
    pub good_shape_improvement: &'static str,
    pub discard_choice: &'static str,
    pub discard: &'static str,
    pub draw: &'static str,
    pub patterns: &'static str,
    pub fan: &'static str,
    pub minipoints: &'static str,
    pub parent_tsumo: &'static str,
    pub child_tsumo: &'static str,
    pub parent_ron: &'static str,
    pub child_ron: &'static str,
    pub parent: &'static str,
    pub child: &'static str,
    pub types: &'static str,
    pub tiles: &'static str,
    pub points: &'static str,
    pub winning_tile: &'static str,
    pub tsumo: &'static str,
    pub ron: &'static str,
    pub bonus_tiles: &'static str,
    pub flowers: &'static str,
    pub counted_fan: &'static str,
    pub minimum_fan: &'static str,
    pub minimum_fan_met: &'static str,
    pub minimum_fan_not_met: &'static str,
    pub limitations: &'static str,
    pub limitation_note: &'static str,
    pub lack_suit: &'static str,
    pub lack_suit_enumerated: &'static str,
    pub lack_suit_candidates: &'static str,
    pub chance: &'static str,
    pub pass: &'static str,
    pub chow: &'static str,
    pub pung: &'static str,
    pub open_kong: &'static str,
    pub presets: &'static str,
    pub options: &'static str,
    pub engine_available: &'static str,
    pub engine_unavailable: &'static str,
    pub default: &'static str,
    pub available: &'static str,
    pub unavailable: &'static str,
}

impl Messages {
    pub fn get(lang: Lang) -> &'static Messages {
        match lang {
            Lang::Zh => &ZH,
            Lang::En => &EN,
            Lang::Ja => &JA,
        }
    }

    pub fn distance(&self, n: i8) -> String {
        match self.code {
            "zh" => format!("{n}向听"),
            "ja" => format!("{n}向聴"),
            _ => format!("{n}-shanten"),
        }
    }
}

/// 按 `LANG` / `LC_ALL` 检测语言，与既有语言检测规则一致。
pub fn detect_lang() -> Lang {
    let value = std::env::var("LANG")
        .or_else(|_| std::env::var("LC_ALL"))
        .unwrap_or_default();
    if value.to_ascii_lowercase().starts_with("zh") {
        Lang::Zh
    } else if value.to_ascii_lowercase().starts_with("ja") {
        Lang::Ja
    } else {
        Lang::En
    }
}

pub static ZH: Messages = Messages {
    code: "zh",
    variant: "规则",
    agari: "和牌",
    tenpai: "听牌",
    advance: "进张",
    advance_tiles: "进张牌",
    advance_discard_choice: "进张后弃牌",
    good_shape_advance: "好型进张",
    improvement: "改良张",
    good_shape_improvement: "好型改良张",
    discard_choice: "弃牌选择",
    discard: "打",
    draw: "摸",
    patterns: "番种",
    fan: "番数",
    minipoints: "符数",
    parent_tsumo: "亲家自摸",
    child_tsumo: "子家自摸",
    parent_ron: "亲家荣和",
    child_ron: "子家荣和",
    parent: "亲",
    child: "子",
    types: "种",
    tiles: "张",
    points: "点",
    winning_tile: "和牌张",
    tsumo: "自摸",
    ron: "荣和",
    bonus_tiles: "宝牌",
    flowers: "花牌",
    counted_fan: "计入起和番",
    minimum_fan: "起和线",
    minimum_fan_met: "已达起和",
    minimum_fan_not_met: "未达起和，不能和牌",
    limitations: "局限",
    limitation_note:
        "结论可能偏低；国标缺两侧风时最多少计圈风刻、门风刻共 4 番，起和判定可能翻转。",
    lack_suit: "定缺",
    lack_suit_enumerated: "枚举三门",
    lack_suit_candidates: "候选",
    chance: "机会牌",
    pass: "Pass",
    chow: "吃",
    pung: "碰",
    open_kong: "明杠",
    presets: "预设",
    options: "选项",
    engine_available: "计分引擎可用",
    engine_unavailable: "计分引擎暂不可用",
    default: "默认",
    available: "可用",
    unavailable: "不可用",
};

pub static EN: Messages = Messages {
    code: "en",
    variant: "Variant",
    agari: "Winning Hand",
    tenpai: "Tenpai",
    advance: "Advance",
    advance_tiles: "Advance tiles",
    advance_discard_choice: "After advance discard",
    good_shape_advance: "Good Shape Advance",
    improvement: "Improvement",
    good_shape_improvement: "Good Shape Improvement",
    discard_choice: "Discard Options",
    discard: "Discard",
    draw: "Draw",
    patterns: "Patterns",
    fan: "Fan",
    minipoints: "Minipoints",
    parent_tsumo: "Parent Tsumo",
    child_tsumo: "Child Tsumo",
    parent_ron: "Parent Ron",
    child_ron: "Child Ron",
    parent: "Parent",
    child: "Child",
    types: "types",
    tiles: "tiles",
    points: "points",
    winning_tile: "Winning tile",
    tsumo: "Tsumo",
    ron: "Ron",
    bonus_tiles: "Dora",
    flowers: "Flowers",
    counted_fan: "Counted fan",
    minimum_fan: "Minimum fan",
    minimum_fan_met: "minimum fan met",
    minimum_fan_not_met: "below minimum fan, cannot win",
    limitations: "Limitations",
    limitation_note: "The result may be understated; MCR can miss up to 4 fan from round and seat wind pungs, which may flip the minimum-fan verdict.",
    lack_suit: "Lack suit",
    lack_suit_enumerated: "enumerated",
    lack_suit_candidates: "candidates",
    chance: "Chance tile",
    pass: "Pass",
    chow: "Chow",
    pung: "Pung",
    open_kong: "Open Kong",
    presets: "Presets",
    options: "Options",
    engine_available: "scoring engine available",
    engine_unavailable: "scoring engine unavailable",
    default: "default",
    available: "available",
    unavailable: "unavailable",
};

pub static JA: Messages = Messages {
    code: "ja",
    variant: "ルール",
    agari: "和了",
    tenpai: "聴牌",
    advance: "有効牌",
    advance_tiles: "有効牌",
    advance_discard_choice: "有効牌後の打牌",
    good_shape_advance: "良形有効牌",
    improvement: "改良牌",
    good_shape_improvement: "良形改良牌",
    discard_choice: "打牌選択",
    discard: "打",
    draw: "摸",
    patterns: "役",
    fan: "翻数",
    minipoints: "符数",
    parent_tsumo: "親のツモ",
    child_tsumo: "子のツモ",
    parent_ron: "親のロン",
    child_ron: "子のロン",
    parent: "親",
    child: "子",
    types: "種",
    tiles: "枚",
    points: "点",
    winning_tile: "和了牌",
    tsumo: "ツモ",
    ron: "ロン",
    bonus_tiles: "ドラ",
    flowers: "花牌",
    counted_fan: "起和対象の翻",
    minimum_fan: "最低翻数",
    minimum_fan_met: "起和達成",
    minimum_fan_not_met: "最低翻数に届かず和了不可",
    limitations: "制限",
    limitation_note: "結果が低めに出る可能性があります。国標では場風刻・門風刻の最大 4 翻を落とし、起和判定が変わり得ます。",
    lack_suit: "欠け色",
    lack_suit_enumerated: "三種を列挙",
    lack_suit_candidates: "候補",
    chance: "鳴き牌",
    pass: "スルー",
    chow: "チー",
    pung: "ポン",
    open_kong: "明カン",
    presets: "プリセット",
    options: "オプション",
    engine_available: "計算エンジン利用可",
    engine_unavailable: "計算エンジン利用不可",
    default: "デフォルト",
    available: "利用可",
    unavailable: "利用不可",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_get_matches_language() {
        assert_eq!(Messages::get(Lang::Zh).code, "zh");
        assert_eq!(Messages::get(Lang::En).code, "en");
        assert_eq!(Messages::get(Lang::Ja).code, "ja");
    }

    #[test]
    fn message_tables_keep_key_labels() {
        assert_eq!(ZH.agari, "和牌");
        assert_eq!(ZH.patterns, "番种");
        assert_eq!(ZH.parent_ron, "亲家荣和");
        assert_eq!(EN.agari, "Winning Hand");
        assert_eq!(EN.patterns, "Patterns");
        assert_eq!(EN.parent_ron, "Parent Ron");
        assert_eq!(JA.agari, "和了");
        assert_eq!(JA.patterns, "役");
        assert_eq!(JA.parent_ron, "親のロン");
    }

    #[test]
    fn distance_uses_language_suffix() {
        assert_eq!(ZH.distance(3), "3向听");
        assert_eq!(EN.distance(2), "2-shanten");
        assert_eq!(JA.distance(1), "1向聴");
    }
}
