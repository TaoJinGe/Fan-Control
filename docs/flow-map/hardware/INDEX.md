# 功能地图 — hardware（硬件适配与只读监控）

FLOW_ID：HW_IDENTITY_002
功能名称：硬件身份识别与写入门禁评估
入口：应用启动探测、`--probe`、worker 初始化
触发点：`open_clevo_backend()` / `ClevoDchuBackend::is_write_eligible()`
客户端文件：`src/hardware/identity.rs`、`src/hardware/clevo.rs`
客户端函数或事件：`read_system_identity`、`evaluate_write_gate`、`open_clevo_backend`
API/服务端入口：不适用
服务端核心文件：不适用
数据影响：只读注册表 BIOS/CPU/OS 信息与 DLL 字节 SHA-256；不写入系统
状态变化：计算 `SystemIdentity.write_eligible/write_block_reason` 与适配器可用性；门禁通过才加载 DLL
关联功能：HW_TELEMETRY_003、SAFE_START_001
风险等级：高（决定是否允许后续写入）
验证方式：3 个门禁单测 + 真机 `--probe`：HASEE/N960SC/BIOS 1.07.02THZX/DLL 哈希匹配→“写入校验：通过”；修改任一字段/导出缺失测试→阻断
状态：已实现，已真机验证（单测 + 真机）

FLOW_ID：HW_PROBE_001
功能名称：只读硬件探测命令
入口：`Fan-Control.exe --probe`
触发点：CLI 参数分派
客户端文件：`src/cli.rs`、`src/main.rs`
客户端函数或事件：`cli::probe`、`open_clevo_backend`、`NvmlMonitor::open`、`GenericMonitor::read_cpu_temperature`
API/服务端入口：不适用
服务端核心文件：不适用
数据影响：仅输出身份、DLL 哈希、通道温度/占空比/计数、NVML/通用温度、内存；不写设置/注册表/硬件
状态变化：无持久化状态；不调用任何写函数
关联功能：HW_IDENTITY_002、HW_TELEMETRY_003、HW_GPU_NVML_006、HW_GENERIC_MONITOR_007
风险等级：低（只读）
验证方式：真机 `dist/Fan-Control.exe --probe` exit 0，输出 87/90°C、100%、5234/5515 RPM，与旧项目独立只读探测一致；`--write-test` 后复核可读
状态：已实现，已真机验证

FLOW_ID：HW_TELEMETRY_003
功能名称：Clevo 遥测读取（0x0D + 0x0C）
入口：worker 1s/3s 周期 tick、`--probe`、`--write-test`、安全动作前新鲜读取
触发点：`ClevoDchuBackend::read_telemetry` → `get_response(0x0D)`、`decode_fan_count`、`get_response(0x0C)`、`decode_telemetry`
客户端文件：`src/hardware/clevo.rs`、`src/hardware/protocol.rs`、`src/worker.rs`
客户端函数或事件：`decode_fan_count`、`decode_telemetry`、`raw_to_duty`、`decode_rpm`
API/服务端入口：不适用
服务端核心文件：不适用
数据影响：只读 DLL 缓冲；更新 `RuntimeSnapshot.safety.channels/history`（内存）
状态变化：解析通道温度、duty_raw/percent、counter/RPM；协议异常时返回错误→由安全引擎计数
关联功能：HW_IDENTITY_002、SAFE_START_001、HW_GENERIC_MONITOR_007
风险等级：中（错误读数影响保护/回退判断）
验证方式：协议单测（真机样本 411→5246 RPM、389→5543、0 计数、越界拒绝）；真机 `--probe` 双通道读数与旧探针一致
状态：已实现，已真机验证

FLOW_ID：HW_WRITE_004
功能名称：手动/曲线目标逐通道写入（0x04）与读回
入口：worker 收到 Takeover/SetTargets/EnableCurve 或安全刷新时写目标、`--write-test`
触发点：`Engine::write_all_and_verify` → `ClevoDchuBackend::write_channel`
客户端文件：`src/hardware/clevo.rs`、`src/hardware/protocol.rs`、`src/safety/engine.rs`、`src/safety/actions.rs`
客户端函数或事件：`encode_write_channel`、`write_channel`、`write_all_and_verify`、`duty_mismatch`
API/服务端入口：不适用
服务端核心文件：不适用
数据影响：写入厂商 DLL 单通道 256 字节负载（0x04）；不写注册表/文件
状态变化：各通道 raw 占空比变化；必须重新读回逐通道 raw 等于 `duty_to_raw(target)` 才判成功，否则 Mismatch/Other 触发安全回退
关联功能：HW_AUTO_RESTORE_005、SAFE_TAKEOVER_002、SAFE_ADJUST_003、SAFE_CURVE_004、SAFE_FALLBACK_006
风险等级：高（直接改变风扇转速；硬件过热/失控风险）
验证方式：编码单测（字节布局、通道号、raw 换算往返）；状态机写读回/失败回退单测；真机 `--write-test` 仅写 100%（raw 255）→ 读回确认 → 0x69 恢复；**未真机测试低于 100% 的降速写入**
状态：已实现；100% 写入已真机验证，独立降速写入仅单测/编码验证（高温保护期间不做）

FLOW_ID：HW_AUTO_RESTORE_005
功能名称：恢复固件自动（0x69）并读回确认
入口：启动初始化、`ReturnAuto`、`Recover`、`Shutdown`、睡眠恢复、回退路径
触发点：`Engine::restore_auto_and_confirm`
客户端文件：`src/hardware/clevo.rs`、`src/hardware/protocol.rs`、`src/safety/engine.rs`
客户端函数或事件：`encode_restore_auto`、`restore_auto`、`restore_auto_and_confirm`
API/服务端入口：不适用
服务端核心文件：不适用
数据影响：向 DLL 写 4 字节小端通道掩码（0x69）；不涉及文件
状态变化：固件重新接管风扇；随后读遥测校验通道数/有效性，只有读回成功才算“已确认”（协议无所有权查询）
关联功能：HW_TELEMETRY_003、SAFE_START_001、SAFE_RETURN_007、SAFE_SHUTDOWN_008
风险等级：高（退出/故障恢复的最后保障）
验证方式：掩码编码单测（1→[1,0,0,0]、2→[3,0,0,0]）；状态机 shutdown/return_auto/recover 单测；真机 `--write-test` 写 100% 后调用 0x69 并读回成功；升级/卸载运行中安全退出实测
状态：已实现，已真机验证

FLOW_ID：HW_GPU_NVML_006
功能名称：NVIDIA NVML 只读 GPU 名称/温度
入口：worker 启动时 `NvmlMonitor::open`；无 Clevo 通道时每秒 `read_temperature`
触发点：`NvmlMonitor::{open, read_temperature}`
客户端文件：`src/hardware/nvml.rs`、`src/worker.rs`
客户端函数或事件：`LoadLibraryW(System32\\nvml.dll)`、`GetProcAddress`、`nvmlDeviceGetTemperature(handle,0)`
API/服务端入口：不适用
服务端核心文件：不适用
数据影响：只读 GPU 温度；失败返回 None，不伪造
状态变化：更新 `RuntimeSnapshot.nvml_temp_c/gpu_name`；无写入
关联功能：HW_GENERIC_MONITOR_007、UI_DASH_001
风险等级：低（只读）
验证方式：真机 `--probe`：`NVIDIA GeForce RTX 2070 · 90°C（NVML，只读）`；无 NVML 时 None 分支；未单测硬件（依赖驱动）
状态：已实现，已真机验证

FLOW_ID：HW_GENERIC_MONITOR_007
功能名称：通用只读 CPU 温度（Windows 热区）与内存状态回退
入口：无 Clevo 适配器/通道时 worker 每秒 `GenericMonitor::read_cpu_temperature`、`memory_status`；`--probe`
触发点：`GenericMonitor::read_cpu_temperature`、`memory_status`
客户端文件：`src/hardware/generic.rs`、`src/worker.rs`
客户端函数或事件：`Components::new_with_refreshed_list/refresh`、`GlobalMemoryStatusEx`
API/服务端入口：不适用
服务端核心文件：不适用
数据影响：只读系统传感器/内存；只更新内存快照
状态变化：无系统写操作；读取不到则为 None，界面显示“不可用”
关联功能：HW_GPU_NVML_006、UI_DASH_001、SAFE_START_001
风险等级：低（只读回退，数据可能不准确需标注来源）
验证方式：`memory_status` 本机单测；真机 `--probe`：通用 CPU 温度 `Computer · 61.9°C（sysinfo）`（与 EC 通道 87°C 不同，界面按来源显示、Clevo 通道优先）；未验证其他品牌硬件
状态：已实现，已部分真机验证（本机 sysinfo 可用；非 Clevo 机器仅架构支持）
