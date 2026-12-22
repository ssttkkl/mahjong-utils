# 跨绑定契约

## Purpose

定义 Kotlin 核心与 entry JSON 协议、Python 绑定、JavaScript 绑定、CLI 和 Web API 之间的等价性要求，
确保同一能力在所有对外入口上具有一致的语义、字段和错误行为。

## Requirements

### Requirement: entry 提供统一 JSON 调用协议

`mahjong-utils-entry` MUST 暴露 `call(method, paramsJson)`，返回包含 `code`、`msg`、`data` 的 JSON 对象。
成功时 `code` MUST 为 `200` 且 `data` MUST 为对应方法的结果对象；失败时 `code` MUST 为非 200、`msg` MUST 非空。

#### Scenario: 成功调用

- **WHEN** 调用 `call("shanten", "{\"tiles\":[\"1s\",\"1s\",\"1s\",...]}")`
- **THEN** 返回 MUST 为 `{"code":200,"msg":"","data":{...}}`，`data` MUST 包含 `hand` 与 `shantenInfo`

#### Scenario: 未知方法

- **WHEN** 调用未注册的方法名
- **THEN** MUST 返回非 200 的 `code`，且不得返回部分结果

### Requirement: 方法注册表是唯一入口来源

entry MUST 通过单一方法注册表暴露能力：`shanten`、`regularShanten`、`chitoiShanten`、`kokushiShanten`、
`furoChanceShanten`、`hora`、`getParentPointByHanHu`、`getChildPointByHanHu`。
Web API MUST 复用同一注册表，`POST /{method}` 的请求体 MUST 为该方法参数的 JSON 表示。

#### Scenario: Web API 与方法注册表一致

- **WHEN** 向 `POST /hora` 提交合法参数
- **THEN** 响应 MUST 与同参数下 entry `hora` 的 `data` 等价

#### Scenario: Web API 错误

- **WHEN** 提交非法参数
- **THEN** HTTP 状态码 MUST 与 entry 返回的 `code` 一致，响应体 MUST 含 `msg`

### Requirement: 语言绑定是核心语义的投影

`python-lib` 与 `js-lib` MUST 通过 entry 调用核心能力，不得自行实现或修补领域规则。
其模型层 MUST 与核心模型保持同名概念、同等字段和同等编码，包括牌张文本、副露文本和结果判别字段。

#### Scenario: 同一输入的等价结果

- **WHEN** 同一组牌张分别通过 Kotlin 核心、Python 绑定和 JavaScript 绑定调用向听分析
- **THEN** 向听数、进张集合和弃牌映射 MUST 等价

#### Scenario: 赤宝牌跨绑定

- **WHEN** 通过任一绑定传入 `0p`
- **THEN** 结果中的牌张编码 MUST 仍为 `0p`，不得归一化为 `5p`

### Requirement: CLI 命令与输出稳定

CLI MUST 支持 `shanten`、`furo-chance`、`hora`、`point` 四个命令，并支持 `--furo`、`--lang` 以及各命令专有选项。
`--lang` MUST 支持 `zh`、`en`、`ja`，缺省时按运行环境检测。
未识别命令 MUST 输出用法说明而不是抛异常退出。

#### Scenario: 带副露的和牌分析

- **WHEN** 执行 `hora 123m456p789s1122z --agari 2z --tsumo --dora 2 --lang en`
- **THEN** MUST 输出和牌分析结果，且文本语言为英文

#### Scenario: 未知命令

- **WHEN** 执行未识别的命令
- **THEN** MUST 输出用法说明，且不产生部分计算结果

### Requirement: 序列化判别字段保持稳定

以带判别字段的 JSON 表示多态结果时，判别值 MUST 保持稳定，例如 `RegularHoraHandPattern`、
`ChitoiHoraHandPattern`、`KokushiHoraHandPattern`、`ShantenWithoutGot`、`ShantenWithGot`、`UnionShantenResult`。
新增子类型 MUST NOT 改变既有判别值。

#### Scenario: 结果反序列化

- **WHEN** 用既有样本 JSON 反序列化向听结果
- **THEN** MUST 还原为对应子类型，字段 MUST 与序列化前一致

### Requirement: 版本在多渠道间同步

Gradle、Python 与 JavaScript 的版本 MUST 由 `update-version.py` 同步，任一渠道 MUST NOT 单独变更版本号。
已发布版本 MUST NOT 被复用。

#### Scenario: 版本同步

- **WHEN** 执行 `python3 update-version.py X.Y.Z`
- **THEN** Gradle、`python-lib` 与 `js-lib` 的版本声明 MUST 全部更新为 `X.Y.Z`
