# Design: sichuan-lack-suit-enumeration

## 1. Decision: enumerate three declarations

川麻定缺只有 `m`、`p`、`s` 三种，属于可枚举参数。分析入口在缺省时把三门都算一遍，
不选默认值、不按张数推断。显式给出的定缺永远优先，不参与枚举。

## 2. 花色计数

```rust
impl Hand {
    /// 手牌与副露里每门数牌的张数，顺序为 m、p、s。
    pub fn suit_counts(&self) -> Result<[u32; 3], Error> {
        let mut counts = [0u32; 3];
        for tile in self.all_tiles()? {
            let suit = tile.kind().suit();
            if suit.is_suited() {
                counts[suit.index() as usize] += 1;
            }
        }
        Ok(counts)
    }
}
```

- 花牌与字牌不参与；川麻牌集本就没有这些牌。
- 杠按 `all_tiles()` 的实际张数（4 张）计入。

## 3. 和牌：筛满足缺一门的枚举项

```rust
let counts = hand.suit_counts()?;
let candidates: Vec<Suit> = Suit::SUITED
    .into_iter()
    .filter(|suit| counts[suit.index() as usize] == 0)
    .collect();
```

- `candidates` 为空（三门都出现）→ `Error::NoLackSuitSolution { counts }`。
- 非空 → 取 `candidates[0]`（`m` < `p` < `s`）作为生效定缺。

**为什么只算一次**：候选花色都不在手牌里，`HandContext.lack_suit` 只影响死牌与缺门校验；
两个都不产生死牌的候选给出完全相同的和牌形与计分值。因此「同值去重」在构造上成立，
不需要真的跑三遍。结果回显 `candidates`，让调用方看到枚举范围。

若未来出现「定缺影响番型」的规则，必须改成逐候选计算并按值去重，届时另开 change。

## 4. 向听：三门各算一遍取最优

`hand-efficiency` / `meld-efficiency` 在缺省时对 `m`、`p`、`s` 各调用一次现有分析：

排序键（升序）：

1. `distance` 小；
2. `advance_count` 大：
   - `hand-efficiency` 用 `EfficiencyInfo.advance_count`；
   - `meld-efficiency` 用 `pass.advance_count`，没有 `pass` 时按 `0`。
3. `structural_distance` 小；
4. 花色顺序 `m` < `p` < `s`。

显式定缺只算一门，来源 `explicit`；缺省来源 `enumerated`。
枚举结果与显式同一门 MUST 逐字段一致：两者调用同一个分析函数，只是 `HandContext` 不同。

## 5. 结果模型

```rust
pub enum LackSuitSource {
    Explicit,
    Enumerated,
}

pub struct LackSuitChoice {
    pub suit: Option<Suit>,
    pub source: Option<LackSuitSource>,
    /// 和牌时列出满足缺一门的候选；向听时为空。
    pub candidates: Vec<Suit>,
}

pub struct WinningHandInputs {
    // 旧字段
    pub lack_suit: Option<Suit>,
    pub lack_suit_source: Option<LackSuitSource>,
    pub lack_suit_candidates: Vec<Suit>,
}
```

JSON：

```json
"inputs": {
  "lack_suit": "s",
  "lack_suit_source": "enumerated",
  "lack_suit_candidates": ["s"]
}
```

两个向听命令在 `data` 顶层输出 `lack_suit` 与 `lack_suit_source`；候选列表只用于和牌。
文本：`定缺: s（枚举三门）`；显式时 `定缺: s`。

## 6. 无解错误

新增：

```rust
Error::NoLackSuitSolution { counts: [u32; 3] }
```

Display：

```text
缺一门无解：m 5 张、p 5 张、s 4 张；定缺 m 不成立（仍有 5 张 m）、
定缺 p 不成立（仍有 5 张 p）、定缺 s 不成立（仍有 4 张 s）
```

这是规则结论，不是缺参错误；CLI 沿用现有校验错误映射（`error.kind = usage`、退出码 `2`）。
`Error` 未标记 `#[non_exhaustive]`，下游 `match` 需补分支，proposal 已声明。

## 7. `structural.requires_lack_suit` 的去向

保留为 `Variant` 字段与配置键，表示「牌局层开局是否必须声明定缺」。
分析侧 MUST NOT 读取；MUST NOT 新增 `structural.infer_lack_suit` / `structural.enumerate_lack_suit`。
`Variant::supports_lack_suit` 才是分析侧的判断依据。

既有读取点：

| 位置 | 现状 | 处理 |
| --- | --- | --- |
| `WinningHandArgs::validate_with` | 缺省返回 `LackSuitRequired` | 删除该分支 |
| CLI `common::resolve_lack` | 缺省退出 2 | 删除必填错误 |
| `Variant::validate_lack_suit` 文档 | 声称高层强制 | 改为「只校验显式值」 |
| `sichuan-config` 规格 | 用开关控制必填 | 改为元数据说明 |

## 8. 实现落点

| 功能 | 位置 |
| --- | --- |
| `Hand::suit_counts` | `mahjong-core/src/hand.rs` |
| `LackSuitSource` / `LackSuitChoice` / 枚举选择 | `mahjong-variants/src/lack_suit.rs` |
| 和牌候选与 `WinningHandInputs` | `mahjong-variants/src/winning_hand.rs` |
| 两个向听的枚举包装 | `mahjong-variants/src/lack_suit.rs`，CLI 只调用 |
| CLI 文本与 JSON 回显 | `mahjong-cli/src/render/{text,json,messages}.rs` |

## 9. 性能

- 向听省略定缺 = 3 次单门分析；显式定缺仍是 1 次。
- 和牌只做一次分析（见 §3），不因枚举增加计算量。
- `EfficiencyInfo` / `MeldEfficiency` 结构不变，避免影响序列化与既有调用方。

实测（release，`hand-efficiency 123m456m789p11s22p --variant sichuan`，库内 500 次/项，
三轮取中位数量级，`aarch64-apple-darwin`）：

| 定缺 | 单次耗时 |
| --- | --- |
| `--lack-suit m` | 0.002 ms |
| `--lack-suit p` | 0.005 ms |
| `--lack-suit s` | 0.038–0.039 ms |
| 省略（枚举三门） | 0.046–0.047 ms |

枚举耗时 ≈ 三次单门之和（比值 1.00–1.02），相对最重的 `s` 单门为 1.19–1.21 倍；
相对最轻的 `m` 单门高一个数量级以上。**不能概括为固定 3 倍**：三门各自的搜索空间随死牌数变化，
「三倍工作量」只在三门代价相近时成立。性能不作为门禁。

## 10. 风险

| 风险 | 缓解 |
| --- | --- |
| 缺省从退出码 2 变为成功，脚本可能依赖旧错误 | 口径修正，proposal 声明，README 写明 |
| 三门齐全的手牌从「缺定缺」变成「缺一门无解」 | 错误信息列出三门张数与逐门原因；两者都是退出码 2 |
| 枚举最多带来约三倍向听工作量 | 只在缺省时发生；显式路径不变；实测见 §9，耗时为三次单门之和，相对最重单门约 1.2 倍 |
| 和牌只算一次可能漏掉差异 | 候选花色都不在手牌里，结果在构造上同值；design 记录前提 |
| `requires_lack_suit = false` 的旧语义消失 | 字段与配置键保留，避免配置解析破坏；分析侧不再读取 |
| `LackSuitRequired` / `infer_lack_suit` 删除 | `LackSuitRequired` 保留枚举变体；`infer_lack_suit` 是本次新增的未发布 API，直接删除 |

## 11. 实施顺序

1. `Hand::suit_counts`，删除 `infer_lack_suit`。
2. `lack_suit` 模块：来源、候选、选择。
3. 和牌路径、无解错误、`WinningHandInputs` 字段。
4. 两个向听的枚举包装。
5. CLI 三入口、文本与 JSON 回显。
6. `requires_lack_suit` 去功能化与既有测试迁移。
7. 规格、README、性能实测、归档。
