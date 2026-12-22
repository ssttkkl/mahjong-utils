# Design: mcr-complete-support

## 1. Context

本 change 把国标从“部分番种可算”推进到“81 番种、全部合法和牌形、8 番起和、
花牌、CLI 和向听都完整”。它不是一次番表补丁，而是分解模型与选番模型的重构。

当前基线（`HEAD 5e2e6d7`，工作树干净）：

| 项目 | 现状 |
| --- | --- |
| `mcr.rs` | 899 行，77 个 `fan(...)`（含无番和），缺花牌、全不靠、组合龙、七星不靠 |
| MCR 测试 | 5 个，仅覆盖大三元、清一色+清龙、碰碰和+混一色、8 番门槛、无番和回退 |
| 分解形态 | `Standard` / `SevenPairs` / `ThirteenOrphans`，无无将 |
| 面子种类 | `MeldKind::{Chow,Pung,Kong,ConcealedKong}`，无组合龙顺子 |
| 选番 | 按 `id` 去重后 DFS；>20 个候选退化为贪心 |
| 互斥表 | 66 条；至少 18 条错误，缺大量“不计”与按副露来源的幺九刻关系 |
| 起和 | `minimum_fan = 8` 存在但未参与 `ScoreResult` |
| 花牌 | `Hand::flowers` 已建模，`ScoreContext` 无花牌，MCR 不计花牌 |
| 高层入口 | `winning_hand()` 硬编码 `RiichiEngine` |
| CLI | `winning-hand` / `score` 明确拒绝 `mcr` |
| 无将向听 | 未实现；`hand-efficiency --variant mcr` 会把全不靠听牌按普通形误算 |
| 前置依赖 | `riichi-standard-support` 新增 `Variant::seven_pairs_allows_quad`；`Variant::mcr()` 必须保持 `true`，七对 + 四归一不得按严格日麻口径拒绝四张同牌；`configurable-rule-differences` 先提供 `McrConfig` schema 和 `structural.min_fan`，本 change 再接花牌、无番和、可选杠番 |

## 2. Goals / Non-Goals

**Goals**

- 81 番种完整、单一来源、可复计、可按副露来源排除。
- 标准形、七对、十三幺、无将（全不靠/七星不靠）四类和牌形。
- 组合龙同时支持“全不靠附加”和“标准形三副特殊顺子”。
- 8 番起和、花牌 1 番/张、无番和、低于起和的诊断结果。
- 库与 CLI 共用同一套数值；CLI MCR 文本/JSON 可读且可解析。
- 无将向听、进张、弃牌表与标准形/七对/国士并列取最小。

**Non-Goals**

- 牌局流程、补花摸牌、轮转、包牌、一炮多响、罚符、比赛编排。
- 川麻 `winning-hand`、血战到底、定缺番型。
- 日麻/川麻数值调整。
- 发布、tag、GitHub Release、crates.io。
- 2006 世标或地方规则；默认 98 国标 + 明确记录的通行修正。
- “一明一暗杠 = 5 番”的赛事惯例（见 §3.3）。

## 3. 规则基线

### 3.1 采用来源

- 主来源：`geekdaxue` 国标麻将规则（已缓存到本地），81 番种、番值、定义与注释。
- 交叉核对：维基百科“国标麻将番种列表”、萌娘百科“麻将/番种/国标”、
  `mahjong-utils` 既有日麻引擎的结构约定。
- 争议处以“98 规则原文 + 主来源注释中的通行做法”为准，逐条写入 §3.3。

### 3.2 81 番种分组

| 番值 | 数量 | 番种 |
| --- | --- | --- |
| 88 | 7 | 大四喜、大三元、绿一色、九莲宝灯、四杠、连七对、十三幺 |
| 64 | 6 | 清幺九、小四喜、小三元、字一色、四暗刻、一色双龙会 |
| 48 | 2 | 一色四同顺、一色四节高 |
| 32 | 3 | 一色四步高、三杠、混幺九 |
| 24 | 9 | 七对、七星不靠、全双刻、清一色、一色三同顺、一色三节高、全大、全中、全小 |
| 16 | 6 | 清龙、三色双龙会、一色三步高、全带五、三同刻、三暗刻 |
| 12 | 5 | 全不靠、组合龙、大于五、小于五、三风刻 |
| 8 | 9 | 花龙、推不倒、三色三同顺、三色三节高、无番和、妙手回春、海底捞月、杠上开花、抢杠和 |
| 6 | 7 | 碰碰和、混一色、三色三步高、五门齐、全求人、双暗杠、双箭刻 |
| 4 | 4 | 全带幺、不求人、双明杠、和绝张 |
| 2 | 10 | 箭刻、圈风刻、门风刻、门前清、平和、四归一、双同刻、双暗刻、暗杠、断幺 |
| 1 | 13 | 一般高、喜相逢、连六、老少副、幺九刻、明杠、缺一门、无字、边张、坎张、单钓将、自摸、花牌 |

合计 81。当前代码 77 项含无番和，恰好缺花牌、全不靠、组合龙、七星不靠；
README 的“78/81 形状番种”计数口径错误，实施后改为“81/81 番种（含无番和、花牌）”。

### 3.3 明确口径

| 议题 | 决定 | 依据 |
| --- | --- | --- |
| 全不靠 | 16 张候选（三花色 147/258/369 共 9 张 + 7 字牌）中取 14 张互不重复；不计五门齐、不求人、门前清 | 主来源定义 |
| 七星不靠 | 7 种字牌齐全的全不靠；计 24，不再计全不靠 12 | 主来源定义 |
| 组合龙 | 三花色 147/258/369 不错位；可作全不靠附加，也可作标准形三副顺子；标准形可加计平和、不求人、门前清 | 主来源注释、维基 |
| 组合龙听牌 | 和牌张在组合龙 9 张内时不计边张/坎张/单钓将；在其余面子/将牌上照常计 | 主来源注释 |
| 平和 | 四副顺子 + 序数牌将；不要求两面，可带边张/坎张/单钓 | 主来源注释、入门文 |
| 推不倒 | 筒 1234589、索 245689、白板；不含 6p/7p | 主来源定义 |
| 三色三步高 | 只允许三花色递增 1；递增 2 不算 | 主来源、维基、多篇入门文 |
| 一色三步高 | 递增 1 或 2 | 主来源定义 |
| 全双刻 | 只接受序数牌 2/4/6/8 的刻子/杠和将；字牌不算 | 主来源定义 |
| 全带五 | 每组与将都必须有序数牌 5；字牌 5z 不算 | 主来源定义 |
| 全求人 | 必须 4 组副露全部为吃/碰/明杠，且荣和单钓；有暗杠或自摸不成立 | 主来源定义 |
| 诸刻 | 四暗刻、三暗刻、双暗刻最多同时计 1 项 | 维基/萌娘通行规则 |
| 诸杠 | 有对应组合番种（四杠、三杠、双暗杠、双明杠）时取最高一项，不再叠加单杠番种；一明一暗无组合番种，按明杠 1 + 暗杠 2 计 3；双暗杠不计双暗刻 | 维基/萌娘通行规则、98 规则 |
| 一明一暗杠 | 按 98 规则计明杠 1 + 暗杠 2 = 3；不设“明暗杠 5 番” | 98 规则；赛事惯例另案 |
| 四杠/三杠与暗刻 | 按 98 规则不与四暗刻/三暗刻/双暗刻复合 | 维基 98 规则说明 |
| 九莲宝灯 | 不计清一色、不求人、门前清、无字；固定不计幺九刻 ×1；和 2/5/8 时可加计另一副幺九刻 | 主来源、维基 |
| 必然门清的番种 | 七对、连七对、十三幺、全不靠、七星不靠、九莲宝灯、四暗刻：自摸只计自摸，不计不求人；荣和不计门前清 | 主来源注释 |
| 花牌 | 每张 1 番；不计入 8 番起和；只影响计分，不进入形状 | 主来源定义 |

## 4. 核心数据模型

### 4.1 面子视图

新增：

```rust
pub enum MeldSlotKind {
    Chow,
    KnittedChow,
    Pung,
    Kong,
    ConcealedKong,
}

pub struct MeldSlot {
    pub kind: MeldSlotKind,
    pub tile: Tile,
    pub source: MeldSource,
}
```

- `MeldKind` 保持四类“可声明副露”，`Meld::parse` / `Meld::from_tiles` 不变。
- `MeldSlotKind::KnittedChow` 只能由分解器产生，不能通过 `Meld` 声明；
  `tile` 表示该组起始牌（`1m` 表示 `147m`，`2p` 表示 `258p`，`3s` 表示 `369s`）。
- `MeldSlot::tiles()` 对 `KnittedChow` 返回 `tile`、`tile+3`、`tile+6`。
- `MeldSlot::is_chow()` 只对普通顺子返回 true；新增 `is_knitted_chow()` 和
  `is_sequence()`（普通或组合龙顺子）。
- `MeldSlot::is_pung()` / `is_kong()` 对 `KnittedChow` 返回 false。
- `MeldSlot::tile_count()` 对 `KnittedChow` 返回 3。

这样 `chow_starts()` 只返回普通顺子，不会把 `147m` 误当成 `123m` 参与清龙、
三色同顺、连六、老少副等判定；平和改用 `is_sequence()`。

### 4.2 分解形态

```rust
pub enum Decomposition {
    Standard { melds: Vec<MeldSlot>, pair: Tile },
    SevenPairs { pairs: Vec<Tile> },
    ThirteenOrphans { pair: Tile },
    NoPair { tiles: Vec<Tile> }, // 14 张互不重复，含字牌
}
```

- `pair() -> Option<Tile>`：前三类返回 `Some`，`NoPair` 返回 `None`。
  `melds()` 对 `NoPair` 返回空切片。
- 新增 `is_no_pair()`；`is_standard()` 不变。
- `WinningShape::pair()` / `pair_kind()` 改为 `Option`；
  日麻/川麻路径在本地用 `expect("日麻/川麻和牌形必有雀头")`，MCR 用 `if let`。
- `WinningShape::all_tiles()`：
  - `Standard`：将牌 + 各面子展开（`KnittedChow` 展开 3 张）；
  - `SevenPairs` / `ThirteenOrphans`：现有逻辑；
  - `NoPair`：直接返回 `tiles`。
- `WinningShape::is_concealed()` 对 `NoPair` 返回 true（无副露），
  但全不靠/七星不靠的番种互斥表会排除门前清/不求人。

### 4.3 听牌形

```rust
pub enum Wait {
    Pair,
    DoublePair,
    TwoSided,
    Inside,
    Edge,
    NoWait,
}
```

- 无将形态固定 `Wait::NoWait`，`winning_meld = None`。
- 标准组合龙中，若和牌张落在任一 `KnittedChow` 内，该形状只产出
  `Wait::NoWait`，并跳过将牌/普通顺子/刻子的其它解释；这是“听牌在组合龙 9 张内
  不计边张/坎张/单钓将”的实现点。
- 若和牌张落在第 4 副普通面子或将牌上，照常产出 `TwoSided` / `Inside` / `Edge` /
  `Pair` / `DoublePair`。

### 4.4 组合龙检测

新增：

```rust
pub struct KnittedStraight {
    /// 三花色到起始数字（1/2/3）的映射，按 Suit 索引稳定存储。
    pub starts: [Option<u8>; 3],
}
```

- `KnittedStraight::detect(tiles: &[Tile]) -> Option<KnittedStraight>`：
  枚举 6 种花色排列；每张序数牌必须落在 `start / start+3 / start+6`，
  且三个花色都出现；字牌忽略。14 张互不重复时映射唯一。
- `KnittedStraight::is_complete(tiles) -> bool`：在 `detect` 成功的基础上，
  三组九张必须全部出现；只有它为真时无将形态才计组合龙。
- 标准形组合龙由 3 个 `KnittedChow` 槽直接判定，不需要 `detect`。
- 标准形分解用 `MeldSlotKind::KnittedChow` 表示三组，不需要额外的
  `KnittedStraight` 字段；`is_combination_dragon(shape)` 检查是否存在
  `KnittedChow`，并校验三组起始数字为 1/2/3 且花色互异。
- 无将分解用 `KnittedStraight::detect` 校验映射，用 `is_complete` 判断是否同时满足组合龙；
  只有 9 张齐全时才计组合龙。

## 5. 和牌分解算法

### 5.1 标准形 + 组合龙

`enumerate_standard` 增加组合龙分支：

1. 先选将牌，扣掉 2 张。
2. 若规则 `supports_knitted_straight` 且还需要至少 3 组门清面子：
   - 枚举 6 种花色 → 起始数字排列；
   - 检查 9 张 `(suit, start + 3k)` 计数均 ≥ 1；
   - 扣掉这 9 张，压入 3 个 `KnittedChow` 槽；
   - 对剩余计数用现有 `collect_melds` 补 `melds_needed - 3` 组普通面子；
   - 还原计数，继续下一个排列。
3. 普通面子路径保持现有递归。
4. 最后追加 `hand.melds()` 的显式副露（`MeldKind` → `MeldSlotKind`）。
5. 每个 `(melds, pair)` 去重，按稳定顺序排序：组合龙槽在前，普通门清面子次之，
   显式副露最后。

复杂度：组合龙最多 6 个分支，每个分支只做一次 9 张扣减和普通面子搜索；
不会把标准形搜索扩大一个数量级。候选数在最坏情况下仍由 4 组面子上限约束。

### 5.2 无将

`Form::NoPair` 且 `hand.melds().is_empty()` 时：

1. 统计 14 张非花牌；任一种计数 ≠ 1 直接失败。
2. `KnittedStraight::detect(&tiles)` 必须成功；否则不产出。
3. 产出 `Decomposition::NoPair { tiles }`，`Wait::NoWait`。
4. 七星不靠不是独立形态：它是无将形态上的番种，要求 7 种字牌齐全。

无将只有一种分解（给定 14 张牌），不需要枚举；花色映射由检测器唯一确定。

### 5.3 分解完备性

必须新增测试：

- 同一手牌同时存在“普通标准形”和“组合龙标准形”，两者番种不同；
- 组合龙三组与第 4 副面子/将牌可交换时，全部合法分解都出现；
- 无将 14 张牌的唯一分解；
- 13 张无将 + 和牌张后成和；
- 14 张有重复牌不产出无将；
- 组合龙夺走将牌/第 4 面子的牌时，普通分解仍保留。

## 6. 计分模型

### 6.1 番表单一来源

```rust
pub struct FanSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub value: u16,
}

pub const FAN_TABLE: &[FanSpec] = &[ /* 81 项 */ ];
```

- 探测函数只产生 `FanUnit { id, count, affected: Vec<Claim> }`，
  番值统一从 `FAN_TABLE` 查，禁止在探测函数里写数字。
- 测试断言：`len == 81`、id 唯一、按番值分组数量为
  `7/6/2/3/9/6/5/9/7/4/10/13`、总和 81。

### 6.2 形适用性

`FanSpec` 必须声明适用的和牌形。`collect_fans` 先按形态分派，再跑该形态的判定；
不得用“空面子集合上的 `all()` 为真”让标准形专用番种在七对/无将上真空成立。

- 标准形专用：所有面子/顺子/刻子组合番种、平和、全带幺、全带五、全求人、
  三风刻、大/小四喜、大/小三元、箭刻/双箭刻、杠/双杠/三杠/四杠、四暗刻/三暗刻/双暗刻、
  清龙/花龙/双龙会、一色三步高/四步高、三色三步高/三色三节高/三色三同顺、
  一色三同顺/一色四同顺/一色三节高/一色四节高、一般高/喜相逢/连六/老少副、
  双同刻/三同刻、边张/坎张/单钓将等。
- 七对兼容：清一色、混一色、字一色、清幺九、混幺九、全大/全中/全小、
  大于五/小于五、推不倒、五门齐、四归一、断幺、无字、缺一门、自摸、花牌、
  妙手回春、海底捞月。
- 无将兼容：全不靠、七星不靠、组合龙、自摸、花牌、妙手回春、海底捞月、和绝张、
  无番和；不得计五门齐、不求人、门前清、碰碰和、平和、全带幺、全带五等标准形番种。
- 十三幺兼容：十三幺 88、自摸、花牌、妙手回春、海底捞月、和绝张；
  不得计五门齐、不求人、门前清、碰碰和、全带幺、混幺九等标准形番种。

标准形专用判定 MUST 同时检查 `decomposition.is_standard()` 与 `melds.len() == 4`；
七对/无将的 `melds()` 为空，量词不得真空成立。

### 6.3 可复计

`PatternHit` 增加：

```rust
pub struct PatternHit {
    pub id: &'static str,
    pub name: &'static str,
    /// 该条目的总番值 = 单位番值 × count。
    pub fan: u16,
    /// 命中次数；日麻/川麻恒为 1。
    pub count: u16,
}
```

可复计/按副露计数的番种至少包括：

| 番种 | 计数单位 |
| --- | --- |
| 一般高 | 每一对同花色同起始顺子 |
| 喜相逢 | 每一对跨花色同起始顺子 |
| 连六 | 每一对同花色相差 3 的顺子 |
| 老少副 | 每一对同花色 123+789 |
| 幺九刻 | 每一副幺九/字牌刻子或杠 |
| 明杠 | 每一个明杠 |
| 暗杠 | 每一个暗杠 |
| 四归一 | 每一组四张同种未开杠 |
| 双同刻 | 每一对跨花色同数字刻子 |
| 箭刻 | 每一副箭牌刻子/杠 |
| 双暗刻 | 每一对暗刻；与三暗刻/四暗刻互斥 |

“诸刻最多同时计 1 项”用互斥边实现，不把四暗刻拆成两个双暗刻再相加。
“诸杠”在存在四杠/三杠/双暗杠/双明杠时取最高一项，并排除单杠番种；
一明一暗杠没有组合番种，保留明杠 1 + 暗杠 2 的 3 番例外。

### 6.4 互斥与最大权和

候选 `FanUnit` 是图节点，边表示不能共存：

- 全局“A 不计 B”：A 的所有单位与 B 的所有单位连边；
- 按副露来源：“A 的这几副刻子不计幺九刻”：只与 `affected` 指向的
  `TerminalPung` 单位连边，不影响第 4 副幺九刻；
- 系列约束：诸刻、诸杠的组合番种内部两两连边；一明一暗杠例外不与单杠番种互斥；
- 同一番种的多个单位默认可共存，除非规则明确只计一次。

低番对子家族（一般高、喜相逢、连六、老少副）不能只靠“两两连边”：

- 每个牌组在低番选择中最多使用一次；
- 高番使用不消耗低番预算，所以一个低番可以“套算”一个已计入高番的牌组；
- 但两个低番不得争用同一个尚未计入高番的牌组。花龙例中，剩余 `123p` 只能选择
  与 `123m` 组成喜相逢，或与 `456p` 组成连六，二者只能取一；
- “不循环组合”用按牌组顺序的链式 DP 选择，不以简单最大匹配代替。
  canonical 牌例 `234567p + 234567s` 必须得到喜相逢 ×2、连六 ×1；
- 低番对子值小、候选少，可先枚举每个家族的合法配对集合，再与高番候选一起做
  分支定界；低番集合作为整体参与总番比较。

选择算法：最大权和独立集。

- 节点数 = 候选单位数，通常 < 40；
- 权重 = 单位番值；
- 分支定界：按权重降序分支，用剩余权重和作上界；
- 并列时依次比较：总番、降序番值列表、稳定 id 列表；
- 禁止“候选 > N 就贪心”的兜底；若极端输入超过预算，记录并返回
  `Error::Unsupported`，不得返回可能错误的低番结果。
- 复杂度写入 design 与基准记录；不设性能门禁。

### 6.5 互斥表校正

当前 66 条至少有以下错误，必须删除：

- `BiggerThanFive` × `AllSimples`（大于五可只含 6/7/8，不必然有 9）
- `SmallerThanFive` × `AllSimples`（小于五可只含 2/3/4，不必然有 1）
- `UpperTiles` × `AllSimples`（全大含 9，断幺本就 false，边无意义）
- `LowerTiles` × `AllSimples`（全小含 1，断幺本就 false，边无意义）

- `FullFlush` × `AllChows`（清一色平和合法）
- `FullFlush` × `AllPungs`（清一色碰碰和合法）
- `FullFlush` × `BiggerThanFive`（清一色大于五合法）
- `FullFlush` × `SmallerThanFive`（清一色小于五合法）
- `FullFlush` × `UpperTiles`（清一色全大合法）
- `FullFlush` × `MiddleTiles`（清一色全中合法）
- `FullFlush` × `LowerTiles`（清一色全小合法）
- `FullFlush` × `AllFives`（清一色全带五合法）
- `FullFlush` × `TileHog`（清一色四归一合法）
- `ConcealedHand` × `AllChows`（门前清平和合法）
- `AllPungs` × `ConcealedHand`（门前清碰碰和合法）
- `KnittedStraight` × `AllChows`（组合龙基本形可加平和）
- `PureShiftedPungs` × `PureDoubleChow`（刻子/顺子不可比）
- `AllChows` × `TerminalPung`（全顺子不可能有刻子）

必须新增的代表性关系：

- 平和、断幺、大于五、小于五、全大、全中、全小、全带五、全双刻 → 不计无字；
- 清一色 → 不计无字、缺一门；清一色不再排斥平和/碰碰和；
- 七对、连七对、十三幺、全不靠、七星不靠、九莲宝灯、四暗刻 →
  不计不求人/门前清；
- 一色四同顺 → 不计一色三同顺、四归一、一般高；
- 一色四节高 → 不计一色三节高、碰碰和；
- 一色四步高 → 不计一色三步高、连六、老少副；
- 清龙 → 不计连六、老少副；
- 三色双龙会 → 不计平和、老少副、喜相逢；
- 一色双龙会 → 不计清一色、平和、一般高、老少副、无字；
- 四杠/三杠 → 不计碰碰和，且不与暗刻系列复合；
- 四杠 → 不计单钓将；全求人 → 不计单钓将；
- 抢杠和 → 不计和绝张；
- 不求人/妙手回春/杠上开花 → 不计自摸；
- 大四喜 → 不计三风刻、碰碰和、圈风刻、门风刻、幺九刻；
- 大三元/小三元/双箭刻/箭刻 → 对应箭刻与幺九刻按副露来源排除；
- 三风刻/小四喜/大四喜 → 对应风刻与幺九刻按副露来源排除；
- 字一色/清幺九/混幺九 → 不计碰碰和、全带幺、幺九刻；
- 诸刻系列互斥；诸杠的组合番种互斥，选中组合番种时排除单杠番种；
- 推不倒 → 不计缺一门。

完整表以 §3.1 来源为准，代码中用 `CONFLICTS`（全局）+
`FanUnit.affected`（按副露）+ `LowFanSelection`（低番套算/不循环组合）三张数据表表达；
测试逐条覆盖新增关系。

### 6.6 已知判定修正

| 判定 | 现状 | 目标 |
| --- | --- | --- |
| `is_pinfu_mcr` | 要求 `Wait::TwoSided` | 只要求 4 组顺子 + 序数将；不要求两面 |
| `is_reversible_tile` | 筒子全部 true，含 6p/7p | 筒 1/2/3/4/5/8/9；索 2/4/5/6/8/9；白 |
| `is_mixed_shifted_chows` | 允许递增 1 或 2 | 只允许递增 1 |
| `AllEvenPungs` | 字牌偶数序号可通过 | 只允许序数 2/4/6/8 |
| `AllFives` | 字牌 5z 可通过 | 只允许序数牌 5 |
| `AllClaims` | 只检查现有副露均明 | 必须 4 组副露全明、无暗杠、荣和单钓 |
| `NineGates` | 不排除幺九刻 | 固定排除 1 副幺九刻；2/5/8 和牌保留另一副 |
| `FourConcealedPungs` | 未与三暗刻/双暗刻互斥 | 诸刻最多 1 项 |
| `FourKongs`/`ThreeKongs` | 互斥表不完整 | 组合杠番种最多 1 项，选中时排除单杠番种；不与暗刻系列复合 |
| 空面子集合 | 七对/无将可因 `all(...)` 真空成立误计全带幺、全带五、全求人、碰碰和 | 每个番种声明适用形态；标准形专用检查 `is_standard()` 且 4 组面子 |

## 7. 起和、花牌与结果

### 7.1 字段

```rust
pub struct ScoreContext {
    pub bonus_tiles: u32,
    pub seat_wind: Option<TileKind>,
    pub round_wind: Option<TileKind>,
    pub flower_count: u8,
}

pub struct ScoreResult {
    pub engine: &'static str,
    pub patterns: Vec<PatternHit>,
    /// 总番，含花牌。
    pub fan: u16,
    /// 计入起和的番，不含花牌。
    pub counted_fan: u16,
    /// 规则起和线；0 表示无限制，存 None。
    pub minimum_fan: Option<u16>,
    /// counted_fan >= minimum_fan；无起和线时为 true。
    pub minimum_fan_met: bool,
    pub minipoints: Option<u8>,
    pub points: Option<Points>,
}
```

- 日麻/川麻：`counted_fan = fan`，`minimum_fan = None`，`minimum_fan_met = true`。
- MCR：`counted_fan = fan - 花牌番`，`minimum_fan = Some(engine.minimum_fan)`。
- `sort_key` 改为 `(fan, counted_fan, minipoints)`；并列再按稳定顺序。

### 7.2 花牌

- `McrEngine.score` 从 `ScoreContext.flower_count` 生成一个
  `Flower` 单位，`value = 1`，`count = flower_count`，`fan = count`。
- 花牌只在 `WinningShape` 之外参与计分；`all_tiles()`、分解、向听均不含花牌。
- `NoFan` 判定看“除花牌外的番种集合”是否为空：
  - 空 → 加无番和 8；
  - 只有花牌 → 无番和 8 + 花牌 n；
  - 有其它番种 → 不加无番和。
- `counted_fan` 不含花牌；2 张花牌 + 2 番手牌 → `fan = 4`、`counted_fan = 2`、
  `minimum_fan_met = false`。
- `RiichiEngine` / `SichuanEngine` 在 `flower_count > 0` 时返回
  `Error::FlowersNotAllowed`；MCR 接受。

### 7.3 低于起和

- `McrEngine.score` 不因低于 8 番报错；返回 `minimum_fan_met = false` 的结果，
  供“错和”诊断。
- `winning_hand_with_variant` 的便捷入口在最优结果 `minimum_fan_met = false` 时
  返回 `Error::BelowMinimumFan { counted_fan, minimum }`。
- 分析接口（`analyze` / `winning_shapes`）保留全部候选与明细。
- CLI 使用分析接口，成功退出码 0，JSON `ok: true`、`minimum_fan_met: false`；
  文本明确“未达到 8 番起和，不能和牌”。

## 8. 高层入口

```rust
pub fn winning_hand(args: &WinningHandArgs) -> Result<WinningHand, Error>;
pub fn winning_hand_with_variant(
    variant: &Variant,
    args: &WinningHandArgs,
) -> Result<WinningHand, Error>;
```

- `winning_hand(args)` 等价于 `winning_hand_with_variant(&Variant::riichi(), args)`。
- `WinningHandArgs::hand()` 用 `Hand::new`，自动把 `tiles` 中的 `1f`–`8f`
  归入花牌通道；`validate()` 的张数按非花牌计算，和牌张不得为花牌。
- `WinningHand`：

```rust
pub struct WinningHand {
    pub engine: &'static str,
    pub shape: WinningShape,
    pub patterns: Vec<PatternHit>,
    pub has_limit: bool,          // 仅日麻有意义
    pub fan: u16,
    pub counted_fan: u16,
    pub minimum_fan: Option<u16>,
    pub minimum_fan_met: bool,
    pub minipoints: Option<u8>,
    pub points: Option<Points>,
    pub flowers: Vec<Tile>,
}
```

- `WinningHandArgs` 增加 `mcr_context: McrContext`（默认值），承载杠上开花、抢杠和、
  海底/妙手、和绝张等局面信息；日麻/川麻 MUST 忽略或拒绝非默认值。
- `winning_hand_with_variant` 对 MCR：
  - `engine = "mcr"`；
  - `bonus_tiles > 0`、非默认 `extra_patterns` 或非默认 `WinningHandOptions` MUST 返回
    `Unsupported`，不得静默忽略；
  - `minipoints = None`、`points = None`、`has_limit = false`；
  - `flowers` 来自 `args.hand().flowers()`；
  - `ScoreContext.flower_count = flowers.len()`；
  - 低于起和按 §7.3 返回错误。
- `McrContext.self_draw` 删除；自摸只由 `WinningShape.self_draw` 决定，避免
  调用方设置后被覆盖的误导字段。

## 9. CLI

### 9.1 支持矩阵

| 命令 | `riichi` | `sichuan` | `mcr` |
| --- | --- | --- | --- |
| `hand-efficiency` | 是 | 是 | 是（含无将） |
| `meld-efficiency` | 是 | 是 | 是（无将不适用） |
| `winning-hand` | 是 | 否 | 是 |
| `score` | 是 | 否 | 否 |

- `winning-hand --variant mcr` 允许 `--self-draw` / `--discard-win`、
  `--seat-wind` / `--round-wind`、`--melds`；
- `--bonus-tiles > 0` 在 MCR 下以退出码 2 拒绝，提示花牌写在 `<tiles>`；
- `--lack-suit` 在 MCR 下以退出码 2 拒绝；
- `score --variant mcr` 仍以退出码 2 拒绝，错误信息说明 MCR 无番符点数查询。

### 9.2 输入

- `<tiles>` 可含 `1f`–`8f`；CLI 解析后分离花牌与门清牌，
  `--winning-tile` 缺省取最后一张非花牌。
- `--winning-tile` 为花牌时退出码 2。
- 文本手牌行只显示门清牌与副露；花牌单独一行。

### 9.3 文本

MCR 示例：

```text
variant: mcr
hand: 123m456p789s11z 55z
winning tile: 5z
self draw
flowers: 1f 2f (2 fan)
patterns:
  - 大三元 88 x1
  - 混一色 6 x1
  - 自摸 1 x1
fan: 97
counted fan: 95
minimum fan: 8 (met)
```

- 不输出 `minipoints` 与庄闲点数。
- 低于起和时最后一行：
  `minimum fan: 8 (not met: counted fan 2)`，并追加“不能和牌”。

### 9.4 JSON

成功对象仍为 `{"command","variant","ok":true,"data"}`。`data` 新增/调整：

```json
{
  "engine": "mcr",
  "winning_tile": "5z",
  "self_draw": true,
  "wait": "double_pair",
  "patterns": [
    {"id": "BigThreeDragons", "name": "大三元", "fan": 88, "count": 1}
  ],
  "fan": 97,
  "counted_fan": 95,
  "minimum_fan": 8,
  "minimum_fan_met": true,
  "minipoints": null,
  "points": null,
  "flowers": ["1f", "2f"]
}
```

- 日麻对象新增 `engine`、`counted_fan`、`minimum_fan`、`minimum_fan_met`、
  `flowers`、`patterns[].count`；`minipoints`/`points` 保持原值（非 null）。
- 旧字段全部保留；新增字段为 additive，旧 JSON 消费方可忽略。

## 10. 无将向听

### 10.1 距离

对 13/14 张门清、无副露、`forms` 含 `NoPair` 的手牌：

1. 枚举 6 种花色 → 起始数字排列，构造 16 种候选池
   （9 张组合龙序数牌 + 7 字牌）。
2. `matched` = 手牌中落在池内且计数 ≥ 1 的牌种数（重复只算 1）。
3. `distance = 13 - matched`；`-1` 表示已和，`0` 表示听牌。
4. 所有排列取 `matched` 最大者；`structural_distance = distance`。
5. 若 `distance == 0`，进张 = 池内尚未出现的牌种，按剩余张数计。
6. 14 张形态：对每种可弃牌重算 13 张距离，生成 `discard_to_distance`；
   子结果包含该弃牌后的进张。
7. 无将不计算“好型进张/改良”（语义是两面/改良，不适用于单张池），
   字段为 `None`；`EfficiencyInfo` 的其它字段按现有契约填。
8. 新增公开分项入口 `no_pair_distance` / `no_pair_distance_with_options`，
   结果 MUST 与 `hand_efficiency` 中无将子结果一致；日麻/川麻调用 MUST 返回
   规则不支持错误或不产出无将结果。

### 10.3 规格勘误：重复牌

delta spec 原文「任一种牌重复 MUST NOT 产出无将结果」与同 spec 的「重复牌」场景
（13 张含一对重复 → 距离 1）及 tasks 4.9.2 相互矛盾。按 98 规则原文口径（全不靠/七星不靠
只要求 14 张互不相同成和；向听途中允许重复），采用场景与任务书的口径：重复牌不使无将
失效，`matched` 按不同牌种计（重复只计 1 种），delta spec 已同步修正。

### 10.2 合并

`hand_efficiency` 在 `four_groups && forms.contains(&Form::NoPair)` 时加入
`no_pair_info`，与标准形/七对/国士一起取最小距离与结构距离；
`advance`、`discard_to_distance` 按现有并集逻辑合并。
日麻/川麻 `forms` 不含 `NoPair`，行为不变。

## 11. 兼容与迁移

| 变更 | 迁移 |
| --- | --- |
| `MeldSlot.kind: MeldKind` → `MeldSlotKind` | 用 `MeldSlot::from_meld` 或显式映射；`Meld` 不变 |
| `Decomposition` 新增 `NoPair` | 所有 match 增加分支；`pair()` 改 `Option` |
| `Wait` 新增 `NoWait` | CLI `wait_name`、MCR wait 判定增加分支 |
| `WinningShape::pair()` 返回 `Option` | 日麻/川麻路径 `expect`；MCR 用 `if let` |
| `PatternHit.count` | 日麻/川麻填 1；JSON 新增字段 |
| `ScoreResult` 新字段 | 三个引擎统一填；日麻/川麻 `counted_fan = fan` |
| `WinningHand.minipoints/points` → `Option` | 日麻测试改 `Some(...)`；CLI 判空 |
| `McrContext.self_draw` 删除 | 删除赋值；自摸由 `WinningShape` 提供 |
| CLI MCR 从拒绝到支持 | 更新支持矩阵、帮助、测试；`score` 仍拒绝 |

crate 仍为未发布的 `0.1.0`；本 change 不 bump 版本、不发布。归档时同步主规格，
历史 archive 不改写。

## 11.5 审查 finding（5.1/5.6）

- **F-01（已修复）**：`step_chows` 原实现要求手牌全部顺子同花色，导致「一色三步高/一色四步高」
  在第四组顺子为其他花色时漏判（如 `123m234m345m456p55s`）。已改为按花色分组检测，
  回归由 `mcr_fan_corpus` 的 PureShiftedChows 牌例覆盖。
- delta spec 勘误见 §10.3（重复牌口径）。

## 12. 风险

| 风险 | 处理 |
| --- | --- |
| 番种选择是 NP 难，候选多时爆炸 | 候选单位通常 < 40；分支定界 + 权重上界；记录最坏候选数；不设性能门禁 |
| 互斥规则存在地方差异 | §3.3 固定口径；测试牌例注明依据；争议另开选项 |
| 低番套算一次/不循环组合易误算 | 独立链式 DP + 低番牌组预算；花龙与 `234567×2` canonical 牌例回归 |
| 组合龙与普通分解并存导致重复/漏算 | 分解去重 + 多分解测试；候选按稳定顺序保留 |
| 全不靠/七星与五门齐、不求人、门前清的冲突 | 显式互斥；正反例各 3 个 |
| 花牌被误算进起和 | `fan` 与 `counted_fan` 分离；专项测试 |
| `WinningHand` 字段破坏日麻测试 | 机械迁移；数值断言不变；完整回归 |
| 无将向听与普通形合并错误 | 独立 `no_pair_info`；与标准形/七对/国士并集测试 |
| CLI 旧 JSON 消费方 | 只增字段，不删字段；字段映射测试 |

## 13. 测试与实施顺序

1. 核心类型与编译迁移（先写失败测试）。
2. 组合龙标准形、无将分解、wait 语义。
3. 81 项番表与 ID/番值测试。
4. `FanUnit` / `PatternHit.count` / 互斥图 / 最大权和。
5. 4 个缺失番种与判定修正。
6. 起和、花牌、`ScoreResult`。
7. MCR 高层入口与 CLI。
8. 无将向听。
9. 花牌、无番和、可选杠番接入 `McrConfig`，与配置层默认值对拍。
10. 规格、词表、README 回写。
11. 全量回归、审查、归档。

每个阶段先写会失败的牌例，再实现，再跑受影响 crate；最终证据写入 `tasks.md`。

## 14. 待 grill-me 复核的决策

以下已在 §3.3 给出默认选择，实施前由 `grill-me` 逐条确认；若用户改变任一选择，
先更新 proposal/design/spec，再改代码：

1. 一明一暗杠按 98 规则 3 番，还是按赛事惯例 5 番。
2. 四杠/三杠是否与暗刻系列完全互斥（本设计采用 98 规则：互斥）。
3. 全不靠/七星不靠自摸是否只计自摸（本设计：是）。
4. 是否把无将向听纳入本 change（本设计：纳入）。
5. 低于 8 番的 CLI 是否成功退出（本设计：成功，`minimum_fan_met = false`）。
6. 是否保留 `McrContext.self_draw` 兼容字段（本设计：删除）。

## 15. 实施中发现的规格张力与取舍（mcr-complete-support 实施记录）

- **低番套算 vs 不循环组合**：§6.4 的“花龙例只能选一项”与“234567p+234567s 得喜相逢×2、连六×1”在任何单一局部规则下不可同时满足。实施取：低番对子边构成的图必须无环（不循环组合，满足 canonical 牌例的精确计数），且两个低番单位争用同一个未被已选高番覆盖的面子、而双方另一面子都被高番覆盖（都在套算）时冲突（满足花龙例）。
- **无字与清一色/断幺**：§6.5 原拟“清一色/断幺等不计无字”，与 delta spec 场景“七对清一色断幺 MUST 同时计无字”矛盾。按 98 规则原文口径（无字只要求和牌无字牌，与清一色/断幺等复合），实施为仅九莲宝灯、字一色等含字牌要求的番种排斥无字，其余不排斥。
- **骨架测试修正**：遗留的 `mcr_forms.rs` 骨架中无将手牌写成 16 张（9 序数 + 7 字），按规则口径 14 张无将为 9 序数 + 5 字，已修正；`KnittedStraight::start_of` 取 `Suit` 而非 `&str`。
