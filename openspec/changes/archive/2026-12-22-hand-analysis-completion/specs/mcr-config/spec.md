# MCR Config Delta

## REMOVED Requirements

### Requirement: 未实现选项不伪造结果

**Reason**: `mcr.flower_value`、`mcr.no_fan_hand_value` 与
`mcr.one_open_one_concealed_kong_five_fan` 已经在 `mcr-complete-support` 中接线，
`available` 全部为 `true`；旧 requirement 与主规格第一段自相矛盾。

**Migration**: 使用“国标配置契约与现有引擎对齐”中的四项全部可用语义；覆盖任一选项按覆盖值生效。
