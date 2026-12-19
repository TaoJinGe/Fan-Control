# 硬件适配与协议（已实现）

## 1. 分层

- `src/hardware/protocol.rs`：纯函数编解码（无 I/O、无 unsafe），可独立单元测试。
- `src/hardware/identity.rs`：读取 BIOS/系统/CPU 身份并给出写入门禁判定。
- `src/hardware/clevo.rs`：Clevo / Insyde DCHU 适配器；只有 DLL SHA-256 与已验证白名单一致时才 `LoadLibraryW`。
- `src/hardware/nvml.rs`：NVIDIA NVML 只读 GPU 名称/温度（`LoadLibraryW("%SystemRoot%\\System32\\nvml.dll")`，通过 `GetProcAddress` 解析 `nvmlInit_v2` 等函数）。
- `src/hardware/generic.rs`：`sysinfo::Components` 通用 Windows 热区温度（只读回退）与 `GlobalMemoryStatusEx` 内存信息。
- `src/hardware/mod.rs`：`FanBackend` trait、`Telemetry`、`ChannelReading`、`HardwareError`；安全状态机只依赖该 trait。

只有 `ClevoDchuBackend` 实现写风扇；其它硬件仅由只读监控提供可获得的温度读数。

## 2. 已真机验证的 Clevo DCHU 协议（来自旧项目只读参考）

旧项目 `TaoJinGe/clevo-fan-control` 在**同一台** HASEE N960SC 上验证了以下命令与公式；本项目重新实现并保持完全一致：

| 操作 | 命令 | 负载 / 解码 |
| --- | --- | --- |
| 读取风扇数量 | `0x0D`（13） | 返回码须等于 13；`buf[12]` 为通道数（1..=8） |
| 读取遥测 | `0x0C`（12） | 通道 `i` 温度 `buf[18+3i]`（1..=125°C）；原始占空比 `buf[16+3i]`；计数 `buf[2+2i]<<8 \| buf[3+2i]` |
| 单通道写 | `0x04`（4） | 256 字节清零；`[0]=1`、`[1]=i+1`、`[2]=raw`、`[6]=0xC1`；返回码须为 4；**不使用 0x68 批量写** |
| 恢复自动 | `0x69`（0x69） | `mask = (1<<fan_count)-1` 小端 4 字节；返回码须为 0x69 |

换算：`percent = (raw*100 + 127)/255`；`raw = (percent*255 + 50)/100`（0..100 往返恒等）；`rpm = (2156250 + counter/2)/counter`；`counter==0` 表示停转、RPM=0，是合法读数。通道 0/1 分别对应 CPU / GPU 风扇（EC 同时给出通道温度）。

**原生精度与不可得信息**：温度字节为 1°C 分辨率，协议没有小数温度；已验证命令没有额定最高 RPM/风扇型号/控制所有者寄存器。软件只能以实测 RPM 与实测 100% 稳态基线估算转速占比，并用稳态学习映射预测目标档位 RPM（见 `fan-speed-calibration.md`）。

读缓冲区 4096 字节、以 `0xA5` 填充；返回码不等于命令号或前 256 字节仍全为 sentinel 视为失败；成功只取前 256 字节解码。

## 3. 写入门禁（单一判定入口）

`identity::evaluate_write_gate(identity, exports_ok)` 要求全部满足：

1. Windows x64 且 `architecture == "x86_64"`；
2. 厂商 `HASEE Computer`（忽略大小写/首尾空白）；
3. 机型 `N960SC`；
4. BIOS `1.07.02THZX`；
5. DLL SHA-256 = `5bc9d882b9e01eed07aacc8400bf70affdb829f60e22b1b7cd818dec9d2cb632`；
6. 导出函数 `GetDCHU_Data_Buffer` 与 `SetDCHU_Data` 均存在；
7. 首次有效遥测通道数必须恰为 2，否则写会话关闭并转只读。

**加载顺序**：读取 DLL 字节→SHA-256→不匹配立即返回且**不调用 LoadLibraryW**；匹配才加载并解析导出。`ClevoDchuBackend` 的 `write_channel` / `restore_auto` 每次再次检查 `write_eligible`，形成纵深防御。

DLL 路径固定 `C:\Program Files (x86)\ControlCenter\InsydeDCHU.dll`。机型/BIOS 不匹配但哈希与导出匹配时允许只读遥测；DLL 不存在或哈希不匹配则无该适配器（通用只读监控回退）。

## 4. 通用只读监控

- CPU 温度：`GenericMonitor` 使用 `sysinfo::Components::new_with_refreshed_list()`，过滤含 gpu/nvme/ssd 的标签，优先 CPU/Package/Core 标签，取最高有效温度（0..125°C）。Windows 上标签可能为 “Computer” 或 ACPI Thermal Zone；仅作回退，界面标注来源与原始标签。
- 当 Clevo 通道提供温度时，worker **不执行** sysinfo/WMI 与 NVML 查询，避免后台无谓开销（旧版1秒轮询实测隐藏 CPU 从约 2.8% 降至 0.94% 单核；当前可见0.5s/隐藏策略见 `fan-speed-calibration.md`）。
- GPU：`NvmlMonitor` 初始化并取第一个设备，读 `nvmlDeviceGetTemperature(handle, NVML_TEMPERATURE_GPU=0)` 与 `nvmlDeviceGetName`。任何一步失败返回 `None`；不调用 NVML 风扇/功率控制接口。
- 内存：`GlobalMemoryStatusEx` 返回已用/总字节。

## 5. 真实硬件验证记录（2026-12-18，本机）

环境：HASEE Computer N960SC，BIOS `1.07.02THZX`，Windows 10 Pro 22H2 19045.6456，Intel i5-10400，NVIDIA RTX 2070，InsydeDCHU.dll 哈希与白名单一致；进程具备管理员权限。

`dist/Fan-Control.exe --probe`（release，只读）：

```text
适配器：Clevo DCHU   写入校验：通过（仅表示白名单匹配；本次探测不写入）
风扇数量：2
通道 1（CPU）：87°C · 实际占空比 100%（raw 255）· 5234 RPM（counter 412）
通道 2（GPU）：90°C · 实际占空比 100%（raw 255）· 5515 RPM（counter 391）
NVIDIA GPU：NVIDIA GeForce RTX 2070 · 90°C（NVML，只读）
通用 CPU 温度：Computer · 61.9°C（sysinfo）
```

`--write-test`（显式运维命令；当前温度 ≥85°C、硬件已 100% 满转时执行）：向通道 0/1 写入 100%（raw 255）→ 读回确认两路 raw=255 → 发送 `0x69` 恢复固件自动 → 读回确认仍可读；随后独立 `--probe` 复核仍正常。

**2026-12-19 后续真机发现（临时受控程序，用户明确授权，已删除）**：低于100%写入不是立即读回生效——CPU 通道写 raw204=80% 后约 218ms 才在遥测显示；写另一通道100%不会覆盖。80% 下 CPU RPM 约 4330–4356，探针约4356、模型4秒稳态均值4344 RPM（100%基线约5246，约占83%）；GPU保持100%约5515–5529 RPM，温度保持约87–91°C。`0x69` 返回后约293ms duty 才从80%离开（90%中间档），约1.3s回到raw255=100%，约2.7s RPM回到接近满转。安全引擎已改为轮询读回/恢复观测，详见 `fan-speed-calibration.md` 第4节；本轮不是完整的温控/噪音或长期压力测试。

## 6. 测试（`cargo test --lib`）

- `hardware::protocol::tests`：真机读数样本（counter 411→5246 RPM、389→5543 RPM）、0 计数停转、越界温度/长度/风扇数拒绝、占空比 0..100 往返、RPM 边界、写负载字节布局、恢复自动掩码。
- `hardware::identity::tests`：白名单通过、任一字段变化/导出缺失阻断、大小写/空白容忍。
- `hardware::clevo::tests`：SHA-256 已知向量。
- `hardware::generic::tests`：本机内存状态合理。
- 未对未知品牌硬件做写入测试；未验证其他适配器（架构已预留 trait）。
