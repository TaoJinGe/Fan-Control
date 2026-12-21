# 安全状态机（已实现）

实现：`src/safety/{mod.rs, engine.rs, actions.rs, curve.rs, tests/*}`。`Engine` 不是线程安全的，只由 `src/worker.rs` 的唯一控制线程持有并调用；`FanBackend` 在生产构建中只注入 `ClevoDchuBackend`，测试注入 `MockBackend`（仅 `#[cfg(test)]`）。

## 1. 状态与归属

- `Phase::{Auto, Manual, Curve, Protect, Fault}`；`Owner::{Firmware, Software, Unknown}`。
- `Manual`/`Curve` 表示用户软件控制；`Auto` 表示只读固件自动；`Protect` 表示**固件自动的高温提示态**（不写目标占空比）；`Fault` 为故障写保护。高温锁存也可以与 `Manual`/`Curve` 同时存在，仅用于提示。
- `snapshot()` 输出 `SafetySnapshot`：phase/owner/telemetry_ok/write_eligible/read_only_reason/fan_count/channels/targets/floor_percent/protection_latched/full_blast_confirmed/read_failures/notice/error/curve_points/updated_at/can_takeover/can_adjust/can_curve/can_return_auto/can_recover。
  - `full_blast_confirmed` 只是“锁存且当前实际读数两路均为 100%”的观测值；软件保护不再自动写 100%，该字段不作为控制动作依据。

### 下限档位（带 3°C 滞回）

| 档位 | 进入（初始/升档） | 退出（≤） | 手动/曲线下限 |
| --- | --- | --- | --- |
| High | ≥75°C | ≤72°C 降到 Mid；≤62°C 降到 Low | 80% |
| Mid | ≥65°C | ≤62°C 降到 Low；≥75°C 升 High | 60% |
| Low | <65°C | ≥65°C 升 Mid | 40% |

**高温锁存不再把 `floor_percent` 固定为 100%**；`floor_percent_now()` 始终按温度档位与滞回给出 40/60/80%。`clamp_to_floor(requested, floor)` 将请求限制在 `floor..=100`，手动永不为 0%。

### 高温保护（用户确认：只作提示，不阻止手动/曲线控制）

- 最高通道温度 ≥85°C（`PROTECT_ENTER_C`）锁存 `protection_latched`；只有读数 ≤80°C（`PROTECT_RELEASE_C`）才解除；读数无效/失败时保留锁存。启动初始化重置锁存；睡眠恢复、软件读失败回退与自动回退保留锁存并按新读数判断是否 ≤80°C 解除。
- 固件自动时 ≥85°C：进入 `Phase::Protect`（owner=Firmware）仅作 UI 提示，**不写占空比**；≤80°C 回到 `Auto`。`can_takeover`/`can_curve` 在 `Protect` 为真。
- 手动/曲线模式下 ≥85°C：只更新锁存并显示提示，**保持 `Manual`/`Curve` 与用户目标**，不强制写两路 100%，不转回 `Protect`，也不拒绝接管/调速/启用曲线。调速继续按温度档位下限（≥75°C 为 80%）、写入读回校验、外部接管与读失败回退执行；用户可主动降低目标做验证，但高温下降低散热能力有硬件过热风险，需自行确认。
- `Protect`（owner=Firmware）与 `Manual`/`Curve` 的发布快照仍如实给出 `protection_latched`、`floor_percent`、`can_*` 与 `notice`；UI 的高温横幅仅提示，不宣称“禁用”或“保持 100%”。

## 2. 启动姿态

`Engine::initialize`：
1. 若 `FanBackend::is_write_eligible()==false` → 只读：读遥测、更新档位/锁存、按温度进入 `Protect` 或 `Auto`，不调用任何写函数。
2. 可写会话：首次读遥测并检查通道数必须等于 `expected_channels()`（Clevo=2）。不匹配 → 关闭写会话、转只读并记录原因；**不做盲写**。
3. 读得有效遥测后：`restore_auto_and_confirm`（0x69 → 读回遥测校验通道数、解析有效）→ 成功则 `Auto`（高温时 `Protect` 仅提示）；失败则一次性回退：两路 100% 写入并读回 → 成功为 `Fault/Software/targets=100`，失败为 `Fault/Unknown` 且停止写。
4. 首次读遥测失败：设置 `fan_count=expected_channels()`，先尝试恢复自动并读回；失败按同样一次性回退。
5. 初始化**从不恢复上次手动目标**；设置中也不保存活动目标。UI 在非 Manual 阶段把手动滑块基准同步为当前实际占空比（按安全下限钳制），因此再进入手动不会重用上一次调低的目标。

## 3. 用户动作（均传入 `at: Instant`，先做写入门禁与长度检查）

| 方法 | 允许状态 | 行为 | 失败回退 |
| --- | --- | --- | --- |
| `takeover(&[u8])` | Auto/Curve/Protect，可写、遥测正常、非 Fault | 新鲜读遥测；`update_latch_from_readings` 更新提示锁存（高温不拒绝）；按当前档位下限钳制每通道目标，逐通道写→读回比对 raw；成功 `Manual/Software`，**保留锁存** | 读回不一致（Mismatch）→ `auto_fallback(try_full=false)`；其它错误 → `try_full=true` |
| `set_targets(&[u8])` | Manual | 新鲜读遥测；更新提示锁存；不因锁存拒绝；目标不变时核对读回；变化时按下限钳制写全部通道并读回；下限升高会自动提升低于下限的通道；成功保持 Manual | 同上 |
| `enable_curve(points)` | Auto/Manual/Curve/Protect，可写、遥测正常、非 Fault | 校验曲线（2..=12 节点、严格递增、0..100%）；新鲜读遥测；更新提示锁存（不因高温拒绝）；`evaluate_curve(max_temp)` 后按当前档位下限钳制并写全部通道，读回确认；成功 `Curve/Software`，**保留锁存** | 同上 |
| `set_curve_points(points)` | 任意 | 仅校验并存储；不触碰硬件；Curve 模式下由下一次 tick 按新曲线调整 | 非法曲线返回错误 |
| `return_auto()` | Manual/Curve/Protect(software) | 0x69 + 轮询读回确认；若此前软件目标 <100%，最多等待1.5秒观测占空比离开旧手动 raw（真机约0.3s开始变化）；保留进入前的锁存并用新读数判断；成功 `Auto` 或 `Protect/Firmware`；Auto 与 Protect(Firmware) 下为幂等空操作 | 恢复失败 → 尝试一次 100% 写读回 → 成功则 `Fault/Software`，否则 `Fault/Unknown` |
| `recover()` | Fault | 0x69 + 读回确认；成功用新读数决定 `Protect`/`Auto` 并保留/更新锁存 | 恢复失败 → 尝试一次 100% 写读回 → 保持 `Fault` 并返回错误 |
| `shutdown()` | 任意 | 未初始化/只读会话 → `ok=true`；可写会话 0x69+读回 → 成功 `ok=true/auto_restored=true`；失败尝试一次 100% 读回确认 → `ok=false`（full_blast_confirmed 真/假如实） | 失败时 UI 阻止退出 |

`write_all_and_verify`：逐通道调用一次 `write_channel(i, duty_to_raw(target))`（无批量命令、不重写目标）；随后每40ms `read_telemetry` 轮询，最多1.5秒（测试配置250ms），直到通道数有效、每通道 `duty_raw == duty_to_raw(target)` 才算成功；比较使用 raw 字节避免百分比舍入误差。真机 <100% 写入约0.2秒后才在遥测可见，因此原“立即读一次”会误判为外部接管；现超时仍不一致才归类 `Mismatch`，读回错误/无效归类 `Other`。

## 4. 周期刷新

`tick(now)`：未初始化 → `initialize`；若距上次 tick 超过 `4 × poll_interval`（默认 4s）→ `handle_resume`（重新恢复固件自动并读回确认，丢弃软件目标，保留/更新提示锁存）；否则按阶段刷新。worker 可见时每0.5秒调用 `tick`，隐藏时按固件/软件控制分别为3秒/1秒（见 `fan-speed-calibration.md`）；`Engine.poll_interval` 仍为1秒用于恢复检测。

- `refresh_auto`：仅读；≥85°C → `enter_protection` 置提示锁存与 `Protect`（不写）；≤80°C 且处于 `Protect` → `Auto`；读失败计数并保留旧读数。
- `refresh_software`（Manual/Curve）：读遥测；失败累计 3 次 → `handle_software_read_failure`；否则 `update_latch_from_readings()` 更新高温提示（不改变 phase、不写 100%）；Manual 下限上升时仅提升低于下限的通道（写+读回）；Curve 重新求值，目标变化才写；目标不变时核对读回，外部偏离（Mismatch）→ 恢复自动一次（不回写 100%）；写入错误 → `auto_fallback(try_full=true)`。
- `refresh_protect`（固件自动提示态）：读遥测；读失败计数；`update_latch_from_readings`；≤80°C 且锁存解除 → `Auto/Firmware`；不写目标占空比。
- `refresh_fault`：只读显示并更新锁存/档位，绝不写。
- `handle_resume`：可写会话 0x69+读回；失败尝试 100%；只读会话仅重读；保留锁存并按新读数判断。
- `handle_software_read_failure`：0x69+读回 → 成功保留锁存并按新读数 `Auto/Protect`；失败尝试 100% 写读回 → `Fault/Software` 或 `Fault/Unknown`，并设置 `last_error`。
- `auto_fallback(reason, try_full)`：一次 0x69+读回；成功保留锁存并按新读数 `Auto/Protect`；失败且 `try_full` 才尝试一次 100%；Mismatch 永不带 `try_full=true`，避免与固件抢写。

已移除原先“软件控制触发 85°C 即强制写 100% 并进入 Protect”的逻辑、`FLOOR_PROTECT_PERCENT=100` 常量与仅服务该路径的 `fallback_after_release_failure`。

## 5. 曲线

`src/safety/curve.rs`：`CurvePoint { temperature_c: f32, percent: f32 }`，`default_curve()` 为 40°C→40% 起、85°C→100% 的 6 节点折线；`validate_curve` 要求 2..=12 点、温度严格递增、范围 0..100；`normalize_curve` 排序、去重、截断后重新校验；`evaluate_curve` 分段线性插值、四舍五入、边界钳制。启用时按全局最高通道温度求值（保守、同时对两路使用同一目标），再套用下限与读回/保护。

## 6. 测试覆盖（`src/safety/tests/*`，确定性 `MockBackend` + 传入时刻）

`state_machine.rs`（16 tests）覆盖：档位滞回与钳制、启动恢复与高温提示、80°C 释放、只读永不写、独立目标与下限提升、外部接管只恢复一次、曲线模式高温保持/下限/更新、曲线外部接管、通道数不匹配只读、`return_auto`、曲线更新、写入读回失败（Mismatch 回 Auto、Other 回 Fault）。

`high_temp.rs`（6 tests，2026-12-19 扩充）覆盖：手动高温保持控制并仅提示、锁存期间独立调速与 80°C 解除、从固件自动 Protect 接管并降低、读取瞬间 85°C 仍允许接管、曲线在 Protect 可启用且仅按 80% 下限；新增延迟读回下接管成功（不重写）与 `return_auto` 等待 EC 真正离开旧手动 raw 才确认。

`recovery.rs`（12 tests）覆盖：手动/曲线连续 3 次读失败回 Auto、回退失败时 100%+Fault、持续读失败无法确认→Fault Unknown 后停止写、shutdown 成功/恢复失败/确认失败、resume 恢复自动与只读重读、recover 成功、高温下 recover 保持锁存、手动高温 `return_auto` 保留锁存到 ≤80°C。

共 38 个安全/曲线测试（16 状态机 + 12 恢复 + 6 高温/延迟读回 + 4 曲线）；全库 **88** 个单元测试（v0.3.2；v0.3.1发布时87、v0.3.0时85；新增为UI滚动策略，不改变安全状态机）。真实 FnKey 抢写、真实睡眠恢复、真实恢复失败等硬件异常路径未被真机复现，仅由上述确定性测试覆盖。**2026-12-19 用户明确授权并完成一次 CPU 80% 短时真机写入/稳态学习/恢复自动**（GPU保持100%；设备87–91°C；约0.2s写入生效、约0.3s开始恢复自动、随后升回100%，见 `fan-speed-calibration.md`）。**2026-12-20用户真实鼠标复测 v0.3.0 发现释放滑块不提交目标（仅本地预览），v0.3.1 已修复并新增真实 egui 指针拖动释放回归测试；用户安装补丁后的真实鼠标操作待确认**。未做长期压力/误差统计。
