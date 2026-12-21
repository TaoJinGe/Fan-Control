# 功能地图总索引

覆盖 Fan-Control v0.3.1 已实现的功能链路。每条 FLOW_ID 仅在对应域的详细索引中定义一次；本入口只做域导航。状态：**已实现**；验证程度在每条记录的“验证方式”和“状态”中如实标注（真机验证 / 单元测试 + 夹具 / 未真机复现）。规划项不登记。

| 功能域 | 范围 | 详细索引 | 主要入口 | 高影响提示 |
| --- | --- | --- | --- | --- |
| hardware | 硬件身份与门禁、Clevo 协议/遥测/写入/恢复自动、NVML 与通用只读监控 | `docs/flow-map/hardware/INDEX.md` | `--probe`、`--write-test`、worker 轮询 | 直接与厂商 DLL/EC 交互；写入门禁与协议正确性 |
| safety | 启动姿态、手动/曲线控制、高温保护、回退与故障、退出/恢复屏障 | `docs/flow-map/safety/INDEX.md` | worker 命令、tick、Shutdown | 决定何时向风扇写入；故障回退与恢复确认是安全核心 |
| desktop | 仪表盘/趋势/曲线界面、0.5s采样与转速自校准、设置持久化、自启动/静默/主题/语言、托盘、单实例、退出事件 | `docs/flow-map/desktop/INDEX.md` | eframe 界面、托盘、WM_CLOSE、命名事件 | 退出/隐藏/主题与设置持久化；托盘唤醒依赖窗口消息；转速占比基于实测基线 |
| update | GitHub Releases 检查、下载校验（SHA-256/大小/来源/Authenticode 状态）、启动已校验安装器 | `docs/flow-map/update/INDEX.md` | 设置页更新区、`--update-check` | 未校验不得执行安装程序；官方发布源信任模型 |
| installer | NSIS 四步安装向导、运行中安全升级、卸载、构建/打包/发布流程 | `docs/flow-map/installer/INDEX.md` | 安装包/卸载器、scripts/*.ps1、GitHub Actions | 强杀禁止；升级目录/设置保留；发布需独立授权 |

## 跨域主链路

1. 启动：`SYS_SINGLE_007` → `SYS_WORKER_011` → `SAFE_START_001` → `HW_IDENTITY_002` → `HW_TELEMETRY_003` → `HW_AUTO_RESTORE_005`。
2. 手动控制：`UI_DASH_001` → `SAFE_TAKEOVER_002` → `HW_WRITE_004` → 读回比对；随后 `SAFE_ADJUST_003` 或 `SAFE_FALLBACK_006`。转速显示/预测：`UI_RPM_013` + `SYS_WORKER_011`。
3. 温度曲线：`UI_CURVE_002` → `SAFE_CURVE_004` → `HW_WRITE_004`；每次 tick 重新求值或回退。
4. 安全退出：`UI_CLOSE_005` / `UI_TRAY_004` / `SYS_EXIT_EVENT_008` → `SAFE_SHUTDOWN_008` → `HW_AUTO_RESTORE_005`；失败保持窗口并提示 → `SAFE_RETURN_007` 重试。
5. 更新：`UPD_CHECK_001` → `UPD_DOWNLOAD_002` → `UPD_INSTALL_003` → `INST_UPGRADE_002` → `SYS_EXIT_EVENT_008` → `SAFE_SHUTDOWN_008`。
6. 安装：`INST_INSTALL_001` / `INST_UPGRADE_002` / `INST_UNINSTALL_003`；构建/发布：`INST_BUILD_004`。

## 空/废弃状态

当前无废弃 FLOW_ID；`docs/flow-map/hardware` 等 5 个域详细索引全部可从本入口到达。
