# Design: sichuan-lack-suit-inference

## 1. Decision: infer at analysis entry

川麻定缺只有三门可选，属于「可枚举」而不是「必须由牌局状态提供」。分析入口在缺省时直接推断：

- 显式定缺优先，来源 `explicit`。
- 未给出且变体支持定缺时，按手牌推断，来源 `inferred`。
- 变体不支持定缺时保持 `None`，来源也是 `None`。

不在 CLI 单独实现推断逻辑：库与 CLI 共用同一函数，避免两个入口给出不同花色。

## 2. 推断算法

```rust
impl Hand {
    /// 按三门花色中张数最少的一门推断定缺；并列按 m < p < s 取第一个。
    pub fn infer_lack_suit(&self) -> Result<Option<Suit>, Error> {
        let mut counts = [0u32; 3];
        for tile in self.all_tiles()? {
            let suit = tile.kind().suit();
            if suit.is_suited() {
                counts[suit.index() as usize] += 1;
            }
        }
        // 全为 0（空手牌）时没有可推断的花色。
        counts.iter().any(|count| *count > 0)
            .then(|| /* 取最小，严格小于才替换，因此 m 优先 */)
    }
}
```

- 统计范围是手牌加副露；杠按 `all_tiles()` 的实际张数（4 张）计入。
- 花牌与字牌不参与计数；川麻牌集本就没有这些牌。
- 并列只取第一个，按 `m`、`p`、`s` 的固定顺序，不枚举并列项。

**已知取舍**：并列时不返回候选列表。定缺影响死牌与和牌校验，展示多个候选会让调用方再次选择；
本项目选择「稳定取第一个 + 回显来源」，需要其它并列口径时另开 change。

## 3. 结果模型

```rust
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LackSuitSource {
    Explicit,
    Inferred,
}

impl LackSuitSource {
    pub fn as_str(self) -> &'static str {
        match self {
            LackSuitSource::Explicit => "explicit",
            LackSuitSource::Inferred => "inferred",
        }
    }
}

pub struct WinningHandInputs {
    // 旧字段
    pub lack_suit: Option<Suit>,          // 本次生效的定缺（可能是推断值）
    pub lack_suit_source: Option<LackSuitSource>,
}
```

`WinningHandArgs` 不新增输入字段；`lack_suit: None` + 支持定缺的变体 = 推断。
`WinningHandArgs::effective_lack_suit(&variant)` 返回生效花色与来源，供 `analyze_inner` 使用。

## 4. 哪些变体推断

用 `Variant::supports_lack_suit` 判断，不读 `requires_lack_suit`：

- 川麻：`supports_lack_suit = true`，缺省时推断。
- 日麻/国标：`supports_lack_suit = false`，缺省保持 `None`；显式给出仍按旧错误拒绝。

`structural.requires_lack_suit` 保留为 `Variant` 字段与配置键，只表达「牌局层开局是否必须声明」。
分析侧 MUST NOT 读取它；不为推断新增 `structural.infer_lack_suit`。

## 5. 校验与错误

- `WinningHandArgs::validate_with` 删除「`requires_lack_suit` 且缺省 → `LackSuitRequired`」。
- 显式定缺仍通过 `Variant::validate_lack_suit` 校验「被规则支持且在牌集中」。
- `Error::LackSuitRequired` 保留在公共枚举中，但分析路径不再产生；避免破坏下游 `match`。
- 和牌形校验（`winning_shapes`）仍拒绝「手牌含定缺花色」，错误信息改为
  `定缺未清空（s），不能和牌`，点明生效花色。

## 6. CLI 行为

- `common::resolve_lack` 只做「显式值的合法性」与「非川麻给出 `--lack-suit` 拒绝」，
  不再因缺省报错。
- `hand-efficiency` / `meld-efficiency`：解析手牌后调用库的推断，得到 `LackSuitChoice`；
  `HandContext.lack_suit` 用推断值，文本与 JSON 回显来源。
- `winning-hand`：把原始 `--lack-suit`（可能是 `None`）交给库，库推断并在
  `WinningHand.inputs` 回显；CLI 直接渲染该结果，避免重复推断。
- JSON：
  - `winning-hand`：`data.inputs.lack_suit`、`data.inputs.lack_suit_source`。
  - `hand-efficiency` / `meld-efficiency`：顶层 `data.lack_suit`、`data.lack_suit_source`。
  - 非川麻：两个字段均为 `null`。
- 文本：`定缺: s（按最少的一门推断）`；显式时 `定缺: s`。非川麻不输出该行。

## 7. 规格同步

- `sichuan-config`：`requires_lack_suit` 改为牌局层元数据，分析侧不读取。
- `sichuan-scoring`：定缺省略时按最少花色推断，和牌错误点明花色。
- `cli`：支持矩阵、退出码与回显字段；删除「必须给 `--lack-suit`」的 MUST。
- `shanten-analysis` 不新增 requirement：死牌口径仍由现有「定缺约束下的向听与进张」覆盖，
  本 change 只改变定缺的来源。

## 8. 兼容与风险

| 风险 | 缓解 |
| --- | --- |
| 缺省从退出码 2 变为成功，脚本可能依赖旧错误 | 属于 docs 明确的口径修正；proposal 声明，README 写明 |
| 并列取第一个可能不是用户想要的花色 | 输出回显 `inferred` 与花色；显式参数优先；不枚举并列 |
| 推断影响死牌数，改变向听结果 | 只影响原先被拒绝的输入；显式牌例数值不变，回归覆盖 |
| `requires_lack_suit = false` 的旧语义消失 | 该字段不再影响分析；配置键与 schema 保留，避免破坏配置解析 |
| `LackSuitRequired` 变成死变体 | 保留枚举变体，文档标注分析路径不再产生 |

## 9. 实施顺序

1. `Hand::infer_lack_suit` 与核心测试。
2. `LackSuitSource`、`WinningHandInputs` 字段、`effective_lack_suit`。
3. 和牌路径与错误文案。
4. CLI 三入口、文本与 JSON 回显。
5. `requires_lack_suit` 去功能化与既有测试迁移。
6. 规格、README、回归、归档。
