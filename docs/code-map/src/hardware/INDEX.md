# 代码详细索引 — `src/hardware/`（硬件适配与只读监控）

- `src/hardware/mod.rs` — `HardwareError`、`ChannelReading`、`Telemetry` 类型与 `FanBackend` trait（identity/expected_channels/is_write_eligible/read_telemetry/write_channel/restore_auto）；错误类型不泄露敏感信息。
- `src/hardware/protocol.rs` — 已验证命令常量与纯编解码：`decode_fan_count`、`decode_telemetry`、`raw_to_duty`/`duty_to_raw`、`decode_rpm`、`encode_write_channel`、`encode_restore_auto`；8 个单元测试。高影响：0x0D/0x0C/0x04/0x69 字节布局与换算。关联 FLOW_ID：HW_TELEMETRY_003、HW_WRITE_004、HW_AUTO_RESTORE_005。
- `src/hardware/identity.rs` — 常量白名单（HASEE Computer / N960SC / BIOS 1.07.02THZX / DLL SHA-256 / DLL 路径 / 2 通道）；`read_system_identity()`（BIOS/OS/CPU 注册表读取）；`evaluate_write_gate(identity, exports_ok)` 单一判定入口；3 个单元测试。关联 FLOW_ID：HW_IDENTITY_002、HW_PROBE_001。
- `src/hardware/clevo.rs` — `ClevoDchuBackend`：读取 DLL 字节→SHA-256→门禁通过才 `LoadLibraryW`；解析 `GetDCHU_Data_Buffer`/`SetDCHU_Data`；4096 sentinel 读缓冲；`read_telemetry`（0x0D+0x0C）；`write_channel`（0x04，写前门禁）；`restore_auto`（0x69 mask，写前门禁）；Drop FreeLibrary；`sha256_hex` 测试。高影响：FFI/unsafe、白名单与写入。关联 FLOW_ID：HW_IDENTITY_002、HW_TELEMETRY_003、HW_WRITE_004、HW_AUTO_RESTORE_005。
- `src/hardware/nvml.rs` — 只读 NVIDIA GPU 名称/温度：System32 nvml.dll 加载、GetProcAddress 解析、设备句柄、`nvmlDeviceGetTemperature`、Drop 关闭库；不调用任何风扇/功率控制。关联 FLOW_ID：HW_GPU_NVML_006。
- `src/hardware/generic.rs` — `GenericMonitor`（sysinfo Components 热区温度解析与源标签）与 `memory_status()`（GlobalMemoryStatusEx）；测试内存值合理。关联 FLOW_ID：HW_GENERIC_MONITOR_007。
