# 精准采样与风扇转速自校准（v0.3.0 实现，v0.3.1 修复滑块提交与转速表，v0.3.2 布局补丁）

实现：`src/worker.rs`、`src/fan_model.rs`、`src/app/dashboard.rs`、`src/app/settings_page.rs`、`src/safety/engine.rs`；需求记录见 `docs/todo/completed/008-精准采样与转速自校准.md`。v0.3.0（2026-12-19）正式发布；2026-12-21 经明确授权发布补丁 **v0.3.1**（滑块鼠标释放提交、实时 RPM 圆表）与 **v0.3.2**（关闭趋势时首页无滚动条/轻微滚动，开启趋势/小窗仍可滚动，见 `docs/todo/completed/010-关闭实时趋势首页滚动条修复.md`）。

## 1. 硬件能力与限制（诚实边界）

- 已验证 Clevo DCHU 协议（`src/hardware/protocol.rs`）只提供：每路 EC 温度为 **1°C 整数**（`f32::from(u8)`，无小数位），原始占空比 `u8`，以及风扇计数器换算 RPM（`round(2_156_250 / counter)`，counter=0 表示停转）。
- 协议**没有额定最高 RPM、厂商最大转速或风扇型号表**；软件不能声称某型号“官方最高转速”。本功能通过运行时学习每路 100% 稳态 RPM 得到**实测最高基线**。
- EC 写入/恢复自动**不是同步生效**：真机实测写 CPU 80%（raw 204）后约 0.2s 才在遥测读到新 raw；`0x69` 返回后约 0.3s duty 才开始离开手动值，并经过中间档位（90%）逐步升回 100%。因此原“立即读一次”会把成功写入误判为外部接管，也会过早认为恢复自动已完成；本次已修复安全引擎的确认逻辑（见第 4 节）。

## 2. 温度/遥测刷新节奏

- `VISIBLE_POLL_INTERVAL = 500ms`：窗口可见时 worker 每 0.5 秒读一次遥测并发布快照（UI 仍在可见时每 200ms 重绘读取快照）。
- 窗口隐藏且固件自动/高温提示：`HIDDEN_POLL_INTERVAL = 3s`；隐藏且手动/曲线软件控制：仍 `POLL_INTERVAL = 1s`。`Engine` 的 `resume_gap` 仍按 1s×4=4s 计算，可见刷新加快不会缩成 2s 误判睡眠。
- 趋势历史仍按 **1Hz** 采样（`TREND_SAMPLE_INTERVAL`），容量 120 点；两次快照之间不足 1s 不追加重复趋势点，因此 0.5s 刷新不会把“120 秒趋势”压缩成 60 秒，也不增加趋势图点数。
- 界面顶部温度来源标注 `EC · 1°C · 0.5s` 或 `通用 Windows 热区（0.5s）`，页脚显示“可见时每 0.5 秒采样”。**仅降低刷新延迟，不伪造小数精度**：EC 原始读数仍为 1°C 分辨率。

## 3. 最高 RPM 基线、实测占比与预测

### 3.1 学习状态与持久化

`FanSpeedModel { schema_version: 1, channels: Vec<ChannelFanModel> }`，每路：

- `max_rpm: Option<u32>`：100% 占空比下获得的**稳态平均 RPM 的最高已观测值**（只在 100% 学习；不因后续较低读数下降）。未得到前为 `None`，界面显示“最高基线待校准”，不编造。
- `anchors: Vec<RpmAnchor>{ duty_percent: 1..=99, rpm }>`：非 100% 档位的稳态平均 RPM 学习点（每路独立，最多 99 个）。
- `RpmStabilityTracker` 每路独立：同一占空比、RPM 在基准容差 `max(12 RPM, RPM/150)` 内持续 **4 秒**才输出窗口平均 RPM；换挡、RPM 明显漂移、无观测超过8秒、遥测无效都会重置窗口。否则过渡值不会写入模型。
- 学习由 worker 在每次有效 `tick` 后完成；只有 `learn_stable` 返回实质变化时才原子保存到 `%APPDATA%\Fan-Control\fan_model.json`（临时文件 write→sync→rename）。读取损坏/缺失回退空模型，不覆盖损坏文件直到再次学习成功。`FAN_CONTROL_DATA_DIR` 环境变量仍隔离数据目录。
- 高位锚点若后续实测与旧值相差超过 `max(50 RPM, 旧值/16)` 才更新（容忍小幅抖动）；基线只增不减，如硬件老化需重置校准。
- 设置 → 硬件与安全显示每路最高基线与稳态点数、模型文件路径；**重置转速校准**按钮发送 `Command::ResetFanModel`，清空模型与文件并重置稳定窗口，重新在 100% 稳态保持约4秒学习。

### 3.2 预测算法（`ChannelFanModel::prediction_at(duty)`）

- 有 100% 基线时作为 `(100, max_rpm)` 点，与锚点按档位排序。没有任何已知点 → `None`（UI 不显示 RPM 预测）。
- 目标恰为已学习点（含100%基线）→ `Measured`（实测稳态点）。
- 位于相邻两点之间 → 线性插值 → `Interpolated`。
- 低于最低或高于最高已知点 → 用最近两点线性外推 → `Extrapolated`；外推结果限制在 0..=30,000 且不超过 100% 基线（若存在）。
- 只有一个已知点（没有100%基线）→ 按占空比比例粗估 → `Proportional`。这些均标为**预计/估算**，不是当前实测 RPM；只表示目标档位的稳态预期。
- 当前“实测转速占比”= `实测 RPM / max_rpm * 100%`；只反映相对本机实测最高基线，未校准时显示 `--`。实际稳态受温度、电压、进灰/老化、风扇差异影响，模型持续更新；不能保证任意时点误差界。

### 3.3 界面（`dashboard.rs`）

- 每路圆弧仪表改为**实时 RPM 转速表**（v0.3.1 修复；v0.3.0 曾显示“实测占最高百分比”中心值，易被用户误读且不直观）：圆心显示当前实测 RPM（千位分组，如 `5,234`，小字 `RPM · 实时`），270°弧按实测 RPM / 实测最高基线填充；未校准最高基线时空环但圆心仍显示实时 RPM，并在下方提示待校准。明确标注的“实测占最高 x% · 基线 n RPM”保留在数字 RPM 下方，不再占据圆心。
- 大号 RPM 保持实测值，右侧仍显示 EC 实际占空比；下方新增“实测占最高 x% · 基线 n RPM”或在未校准时提示“手动设为 100% 并保持约 4 秒”。
- 占空比滑块的数值框改为 `{duty}% → ≈{预计 RPM} RPM`（`custom_formatter`；`custom_parser` 仍解析 `%` 前数字，不改变目标值/安全下限语义）。无校准时只显示 `{duty}%`。
- 滑块下方一行：`目标/占空比 x% → 预计 RPM · 最高占比%（依据：实测稳态点/插值估算/外推估算/粗估）`；未校准时提示建立基线。拖动中本地 `manual_targets` 预览即时更新此预测；**松开滑块（释放帧 `drag_stopped=true`）发送 `SetTargets` 实际写硬件**（v0.3.0 误放在 `changed` 内，鼠标释放通常 `changed=false`，导致只预览不写；v0.3.1 以 `slider_commit_due = drag_stopped || (changed && !dragged)` 修复，键盘/直接输入仍即时提交）。实际 RPM 可能几秒才接近。
- 设置页“硬件与安全”显示校准状态与重置；安全边界说明保留。
- 新截图：`docs/images/dashboard-calibration-light.png`（v0.3.2 release 构建，隔离用户设置/模型副本、`show_trends=false`，自动模式；88/95°C、实时圆表 `5,259`/`5,529` RPM、基线5261/5549、目标预测 `≈5,261`/`≈5,549 RPM`、页脚v0.3.2、**右侧无滚动条首屏完整**）；开启趋势的对照为 `docs/images/dashboard-trends-on-light.png`（趋势图在下方）。

## 4. 延迟读回与恢复自动（真机发现，安全修复）

真机由临时受控测试程序（用户 2026-12-19 明确授权将 CPU 风扇短暂设为80%）确认：

- 0x04 写 CPU raw204 返回成功；立即读仍为 raw255；约 **218ms** 后遥测显示 raw204=80%；写另一路100%不会覆盖它。写入指令本身未重发。
- 80% 时 CPU RPM 从约 5246 降到 4330–4356（2秒内）；约稳定均值 **4344 RPM**（相对基线5246为82.8%），GPU保持100%约5515–5529 RPM。CPU/GPU温度期间约87–91°C，无过热中止。
- `0x69` 恢复自动返回成功后约 **293ms** 遥测开始离开手动 raw（先从80%到90%中间档），约1.3s raw=100%，约2.7s RPM 回到接近满转；期间不是瞬时完成。
- 因此 `Engine::write_all_and_verify` 改为：**每通道只写一次（不重写）**，随后最多1.5秒、每40ms读回遥测，直到所有通道 raw 等于目标才成功；仍超时才判 `Mismatch` 外部接管。读失败仍按写入后读回错误处理。单元测试用 Mock 的延迟读回覆盖。
- `Engine::restore_auto_and_confirm`：发送 `0x69` 后若存在软件<100%目标，最多轮询1.5秒等待遥测 raw **实际离开旧手动值**；若原本全部100%（固件自动/高温提示很可能同样100%），等待无观测意义则接受可读确认。超时或原本全100%仍以“命令返回0x69+遥测可读”为限（协议无控制所有者寄存器，不宣称排他/证明最终目标）；真机80%→自动在293ms即观测到离开旧值。
- 退出/关闭/升级卸载仍通过安全屏障，退出进程后固件可能继续从中间档位升回100%数秒；主程序退出前已观测到固件重新接管。

## 5. 实测验证记录（2026-12-19，HASEE N960SC/i5-10400/RTX2070）

1. **只读/新界面**：使用隔离 `FAN_CONTROL_DATA_DIR`，可见轮询 0.5s；运行数秒后 `fan_model.json` 学习到 CPU 基线约5242–5261、GPU约5496–5549（随采样波动）；**v0.3.2** release 构建的内部截图 `dashboard-calibration-light.png`（关闭趋势）显示 88/95°C、5259/5529 RPM、圆表实时 RPM `5,259`/`5,529`、实际占最高100.0%/99.6%、基线5261/5549 RPM、滑块框 `100% → ≈5,261 RPM` 与 `…≈5,549 RPM`、来源 `EC · 1°C · 0.5s`、页脚 `Fan-Control v0.3.2`，右侧无滚动条/首屏完整；开启趋势对照 `dashboard-trends-on-light.png` 显示趋势图在首屏下方。自动模式只读学习，无降速。
2. **受控降速/学习/恢复**（临时 `examples` 程序已删除）：CPU 80%、GPU 100%，稳态学习点 **CPU 80% → 4344 RPM**（模型保存），GPU 100% 基线更新为5526；预测：80%→4344（Measured）、85%→4570（Interpolated）、90%→4795（Interpolated）、95%→5021（Interpolated）、100%→5246（Measured）；示例转速占比：4356→83.0%、4792→91.3%、5234→99.7%。
3. **恢复自动与安全收尾**：首次定位异步行为时用 `--write-test` 将 CPU 显式写回100%并0x69恢复，独立 `--probe` 验证两路100%；修复后受控 Engine 测试中 `return_auto` 观测 CPU raw 204→230→255、RPM约4330→4792→满转，最终两路100%；随后独立 `--probe` 复核 CPU100% raw255约5234 RPM、GPU100% raw255约5501 RPM；CPU温度约87–88°C、GPU90–91°C。未降GPU风扇；除80%短测外只做了100%/恢复；无长期压力测试。
4. **GUI**：自动模式新界面内部截图已检查（v0.3.1 圆表显示实时 RPM）。用户 2026-12-20 实际鼠标测试 v0.3.0 发现拖动只预览不提交；v0.3.1 新增真实 egui `Context` 指针按下→移动→释放回归测试，确认释放帧 `drag_stopped=true` 且提交；**代理仍无系统输入 API，未由自动化真实鼠标拖动新版本**，由用户安装补丁后确认最终操作。2026-12-20 用户实际使用 v0.3.0 的 `fan_model.json` 已累计 CPU 30/97%、GPU 20/87/91/93/95/97% 等稳态锚点；v0.3.1 保留这些真实学习数据。真机低于100%写入另有 2026-12-19 CPU80%受控短测；未做多温度/多机精度误差统计或长期压力测试。

## 6. 测试

- `fan_model.rs` 5 个单测：满占空比基线只增、锚点学习、插值/外推/粗估与依据、4秒稳态窗口/换挡/漂移/长间隔重置、模型原子存储/损坏回退/清理、sanitize。
- `safety/tests/high_temp.rs` 新增 2 个单测：`takeover_waits_for_delayed_ec_duty_readback_without_rewriting`、`return_auto_waits_for_delayed_ec_release_and_observes_duty_change`；MockBackend 支持可配置延迟读回。
- `worker` 单测：`visible_half_second_polling_keeps_trend_history_at_one_hz`；既有趋势开关/历史容量保持。
- `app` 单测（v0.3.2 共7项）：`slider_label_shows_predicted_rpm_and_still_parses_duty`、`slider_release_commits_after_drag_even_when_changed_is_false`、`egui_slider_pointer_drag_reports_drag_stopped_on_release`、**v0.3.2新增** `dashboard_without_trends_has_no_scroll_area_when_first_screen_fits`（关闭趋势且高度≥650→无ScrollArea；开启趋势/低于阈值/设置曲线页→可滚动）、原有手动基准/拖动/滑块范围。
- 总计 **88** 个库单元测试通过（v0.3.2）；v0.3.1发布时87项、v0.3.0时85项。额外 Clippy/format/构建与发布结果见 `docs/todo/completed/010-关闭实时趋势首页滚动条修复.md`、`completed/009`、`completed/008` 与 `build-release.md` 第8/9/11/12节。
