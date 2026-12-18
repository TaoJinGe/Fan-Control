# 安全状态机（已实现）

实现：`src/safety/{mod.rs, engine.rs, actions.rs, curve.rs, tests/*}`。`Engine` 不是线程安全的，只由 `src/worker.rs` 的唯一控制线程持有并调用；`FanBackend` 在生产构建中只注入 `ClevoDchuBackend`，测试注入 `MockBackend`（仅 `#[cfg(test)]`）。

## 1. 状态与归属

- `Phase::{Auto, Manual, Curve, Protect, Fault}`；`Owner::{Firmware, Software, Unknown}`。
- `Phase` 表示当前控制姿态；`Protect` 为锁存状态（不一定写 100%，取决于 `Owner` 与 `full_blast_confirmed`），`Fault` 写保护。
- `snapshot()` 输出 `SafetySnapshot`：phase/owner/telemetry_ok/write_eligible/read_only_reason/fan_count/channels/targets/floor_percent/protection_latched/full_blast_confirmed/read_failures/notice/error/curve_points/updated_at/can_takeover/can_adjust/can_curve/can_return_auto/can_recover。

### 下限档位（带 3°C 滞回）

| 档位 | 进入（初始/升档） | 退出（≤） | 手动/曲线下限 |
| --- | --- | --- | --- |
| High | ≥75°C | ≤72°C 降到 Mid；≤62°C 降到 Low | 80% |
| Mid | ≥65°C | ≤62°C 降到 Low；≥75°C 升 High | 60% |
| Low | <65°C | ≥65°C 升 Mid | 40% |

保护锁存期间 `floor_percent = 100`。`clamp_to_floor(requested, floor)` 将请求限制在 `floor..=100`，手动永不为 0%。

### 高温保护

- 最高通道温度 ≥85°C（`PROTECT_ENTER_C`）进入锁存；仅当 ≤80°C（`PROTECT_RELEASE_C`）才解除。
- 从软件控制（Manual/Curve）触发：立即向全部通道写 100% 并逐通道读回；失败则尝试恢复固件自动并确认；两者均失败 → `Fault/Unknown`、`telemetry_ok=false`，不再写。
- 从固件自动触发：仅锁存，不写目标占空比（自动模式不抢写）；手动/曲线模式在保护期间被拒绝。
- 保护期间手动来源（owner=Software）持续核对读回 100%；偏离即视为固件/FnKey 接管：只恢复自动一次，不抢写。

## 2. 启动姿态

`Engine::initialize`：
1. 若 `FanBackend::is_write_eligible()==false` → 只读：读遥测、更新档位/锁存、按温度进入 `Protect` 或 `Auto`，不调用任何写函数。
2. 可写会话：首次读遥测并检查通道数必须等于 `expected_channels()`（Clevo=2）。不匹配 → 关闭写会话、转只读并记录原因；**不做盲写**。
3. 读得有效遥测后：`restore_auto_and_confirm`（0x69 → 读回遥测校验通道数、解析有效）→ 成功则 `Auto`（高温时 `Protect`）；失败则一次性回退：两路 100% 写入并读回 → 成功为 `Fault/Software/targets=100`，失败为 `Fault/Unknown` 且停止写。
4. 首次读遥测失败：设置 `fan_count=expected_channels()`，先尝试恢复自动并读回；失败按同样一次性回退。
5. 初始化**从不恢复上次手动目标**；设置中也不保存活动目标。

## 3. 用户动作（均传入 `at: Instant`，先做写入门禁与长度检查）

| 方法 | 允许状态 | 行为 | 失败回退 |
| --- | --- | --- | --- |
| `takeover(&[u8])` | Auto/Curve，可写、无锁存、遥测正常 | 新鲜读遥测；若 max≥85°C → 进入保护并拒绝；否则按 floor 钳制每通道目标，逐通道写→读回比对 raw；成功 `Manual` | 读回不一致（Mismatch）→ `auto_fallback(try_full=false)`；其它错误 → `try_full=true` |
| `set_targets(&[u8])` | Manual | 新鲜读遥测；检查温度/状态；目标不变时核对读回；变化时写全部通道并读回；下限升高会自动提升低于下限的通道；成功保持 Manual | 同上 |
| `enable_curve(points)` | Auto/Manual/Curve，可写、无锁存 | 校验曲线（2..=12 节点、严格递增、0..100%）；新鲜读遥测；max≥85 → 保护；`evaluate_curve(max_temp)` 后按 floor 钳制并写全部通道，读回确认；成功 `Curve` | 同上 |
| `set_curve_points(points)` | 任意 | 仅校验并存储；不触碰硬件；Curve 模式下由下一次 tick 按新曲线调整 | 非法曲线返回错误 |
| `return_auto()` | Manual/Curve/Protect(software) | 0x69 + 读回确认；`was_protect` 时重新评估锁存；成功 `Auto` 或 `Protect/Firmware`；自动/固件保护下为幂等空操作 | 恢复失败 → 尝试一次 100% 写读回 → 成功则 `Fault/Software`，否则 `Fault/Unknown` |
| `recover()` | Fault | 0x69 + 读回确认；成功按锁存进入 `Protect` 或 `Auto` | 恢复失败 → 尝试一次 100% 写读回 → 保持 `Fault` 并返回错误 |
| `shutdown()` | 任意 | 未初始化/只读会话 → `ok=true`；可写会话 0x69+读回 → 成功 `ok=true/auto_restored=true`；失败尝试一次 100% 读回确认 → `ok=false`（full_blast_confirmed 真/假如实） | 失败时 UI 阻止退出 |

`write_all_and_verify`：逐通道调用 `write_channel(i, duty_to_raw(target))`（无批量命令、无重试）；写入后立即 `read_telemetry`；通道数、协议有效性、每通道 `duty_raw == duty_to_raw(target)` 全部一致才算成功；比较使用 raw 字节避免百分比舍入误差。读回不一致归类 `Mismatch`，其它错误归类 `Other`。

## 4. 周期刷新

`tick(now)`：未初始化 → `initialize`；若距上次 tick 超过 `4 × poll_interval`（默认 4s）→ `handle_resume`（重新恢复固件自动并读回确认，丢弃软件目标）；否则按阶段刷新。

- `refresh_auto`：仅读；≥85°C → 锁存（不写）；≤80°C 且处于 Protect → `Auto`；读失败计数并保留旧读数。
- `refresh_software`（Manual/Curve）：读遥测；失败累计 3 次 → `handle_software_read_failure`；max≥85 → `enter_protection(from_software=true)`；Manual 下限上升 → 提升低于下限的通道（写+读回）；Curve 重新求值，目标变化才写；目标不变时核对读回，外部偏离（Mismatch）→ 恢复自动一次（不回写 100%）；写入错误 → `auto_fallback(try_full=true)`。
- `refresh_protect`：owner=Software 时持续核对 100%，温度 ≤80 → 0x69+读回（释放后仍须按新读数评估），读回偏离 100% → 恢复自动一次；owner=Firmware 时仅监测，≤80°C 释锁存回 Auto；软件保护下连续 3 次读失败走读失败回退。
- `refresh_fault`：只读显示并更新锁存/档位，绝不写。
- `handle_resume`：可写会话 0x69+读回；失败尝试 100%；只读会话仅重读。
- `handle_software_read_failure`：0x69+读回 → 成功 `Auto/Protect`；失败尝试 100% 写读回 → `Fault/Software` 或 `Fault/Unknown`，并设置 `last_error`。
- `auto_fallback(reason, try_full)`：一次 0x69+读回；成功回 `Auto`（高温则 `Protect/Firmware`）；失败且 `try_full` 才尝试一次 100%；Mismatch 永不带 `try_full=true`，避免与固件抢写。

## 5. 曲线

`src/safety/curve.rs`：`CurvePoint { temperature_c: f32, percent: f32 }`，`default_curve()` 为 40°C→40% 起、85°C→100% 的 6 节点折线；`validate_curve` 要求 2..=12 点、温度严格递增、范围 0..100；`normalize_curve` 排序、去重、截断后重新校验；`evaluate_curve` 分段线性插值、四舍五入、边界钳制。启用时按全局最高通道温度求值（保守、同时对两路使用同一目标），再套用下限与读回/保护。

## 6. 测试覆盖（`src/safety/tests/*`，确定性 `MockBackend` + 传入时刻）

`state_machine.rs`（18 tests）覆盖：档位滞回与钳制、启动恢复与高温、80°C 释放、只读永不写、独立目标接管与钳制、下限升高只提升低于下限的通道、外部接管只恢复一次、手动高温 100%+释放、曲线模式重算/保护/下限钳制/保护期拒绝/外部接管/更新/非法曲线、通道数不匹配只读、Auto 下拒绝调目标、`return_auto`、读取瞬间温度已达 85 拒绝接管、写入读回失败（Mismatch 回 Auto、Other 回 Fault）。

`recovery.rs`（12 tests）覆盖：手动/曲线连续 3 次读失败回 Auto、回退失败时 100%+Fault、持续读失败无法确认→Fault Unknown 后停止写、shutdown 成功/恢复失败/确认失败、`resume` 恢复自动与只读重读、`recover` 成功、高温下 recover 保持锁存、软件保护 return_auto 后锁存到 ≤80°C。

共 30 个安全/曲线测试；全库 69 个单元测试全部通过（2026-12-18）。真实 FnKey 抢写、真实睡眠恢复、真实恢复失败等硬件异常路径未被真机复现，仅由上述确定性测试覆盖；界面层在 87–90°C 高温保护下的真实表现已由截图验证（未进行手动降速）。
