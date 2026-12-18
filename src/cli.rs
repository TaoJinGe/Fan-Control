//! 命令行入口：版本/帮助、只读硬件探测与一次性的真机 100% 写入验证。
//!
//! 命令行路径不获取单实例锁、不创建界面、不读取/写入用户设置；除显式的
//! `--write-test` 外绝不执行风扇写入，且该命令只写 100% 并立即恢复自动。

use crate::hardware::clevo::open_clevo_backend;
use crate::hardware::generic::{memory_status, GenericMonitor};
use crate::hardware::nvml::NvmlMonitor;
use crate::hardware::{FanBackend, Telemetry};

pub const APP_NAME: &str = "Fan-Control";

pub fn version_line() -> String {
    format!("{APP_NAME} {}", env!("CARGO_PKG_VERSION"))
}

pub fn help_text() -> String {
    [
        version_line(),
        "轻量、美观、稳定的 Windows 风扇控制与硬件温度监控软件。".to_string(),
        String::new(),
        "用法：Fan-Control [选项]".to_string(),
        "  （无参数）        启动图形界面；已启用静默启动时只驻留系统托盘".to_string(),
        "  --silent          强制本次启动不显示主窗口，直接进入托盘".to_string(),
        "  --probe           只读硬件探测：不调用任何写入函数".to_string(),
        "  --write-test      真机写入验证：仅写 100% 并读回，然后恢复固件自动".to_string(),
        "  --update-check    从 GitHub Releases 检查更新并打印结果（不下载）".to_string(),
        "  --version, -V     显示版本".to_string(),
        "  --help, -h        显示本帮助".to_string(),
        String::new(),
        "设置文件：%APPDATA%\\Fan-Control\\settings.json".to_string(),
        "官方发布：https://github.com/TaoJinGe/Fan-Control/releases".to_string(),
    ]
    .join("\n")
}

pub fn channel_name(index: usize) -> String {
    match index {
        0 => "CPU".to_string(),
        1 => "GPU".to_string(),
        other => format!("CH{}", other + 1),
    }
}

pub fn summarize_telemetry(tel: &Telemetry) -> String {
    tel.channels
        .iter()
        .take(tel.fan_count)
        .map(|c| {
            format!(
                "通道 {}（{}）：{:.0}°C · {}%（raw {}）· {} RPM",
                c.index + 1,
                channel_name(c.index),
                c.temperature_c,
                c.duty_percent,
                c.duty_raw,
                c.rpm
            )
        })
        .collect::<Vec<_>>()
        .join("；")
}

/// 通过 GitHub Releases 检查最新正式版本；不下载、不安装。
pub fn update_check() -> i32 {
    println!("{} — GitHub Releases 更新检测", version_line());
    match crate::update::UpdateClient::default().check() {
        Ok(outcome) => {
            println!("当前版本：v{}", outcome.current);
            println!(
                "最新正式版本：v{}（标签 {}）",
                outcome.latest.version, outcome.latest.tag
            );
            if outcome.available {
                println!("状态：发现新版本");
                if outcome.installable {
                    println!(
                        "可自动安装：{}（{} 字节）+ SHA256SUMS.txt",
                        outcome
                            .latest
                            .installer
                            .as_ref()
                            .map(|a| a.name.as_str())
                            .unwrap_or("?"),
                        outcome
                            .latest
                            .installer
                            .as_ref()
                            .map(|a| a.size)
                            .unwrap_or(0)
                    );
                } else {
                    println!("状态：该 Release 缺少可校验的安装包或 SHA256SUMS.txt");
                }
                println!("更新内容：\n{}", outcome.latest.notes.trim());
            } else {
                println!("状态：已是最新正式版本");
            }
            0
        }
        Err(crate::update::UpdateError::NoRelease) => {
            println!(
                "状态：GitHub Releases 尚无正式发布的版本（这是开发版仓库初始化后的正常状态）。"
            );
            0
        }
        Err(err) => {
            println!("检测更新失败：{err}");
            1
        }
    }
}

/// 只读探测。返回进程退出码（0 成功取得遥测）。
pub fn probe() -> i32 {
    println!("{} — 只读硬件探测（--probe）", version_line());
    println!("模式：只读诊断；不执行任何写入");
    println!();

    let outcome = open_clevo_backend();
    let identity = &outcome.identity;
    println!("厂商：{}", identity.manufacturer);
    println!("机型：{}", identity.model);
    println!("BIOS：{}", identity.bios_version);
    println!("操作系统：{}", identity.os);
    println!("架构：{}", identity.architecture);
    println!("CPU：{}", identity.cpu_name);
    println!("适配器：{}", identity.adapter);
    println!("DLL：{}", identity.dll_path);
    println!("SHA-256：{}", identity.dll_sha256);
    println!(
        "写入校验：{}",
        if identity.write_eligible {
            "通过（仅表示白名单匹配；本次探测不写入）"
        } else if identity.write_block_reason.is_empty() {
            "未通过"
        } else {
            &identity.write_block_reason
        }
    );

    let mut clevo_ok = false;
    match outcome.backend {
        Some(mut backend) => match backend.read_telemetry() {
            Ok(tel) => {
                clevo_ok = true;
                println!("风扇数量：{}", tel.fan_count);
                for channel in tel.channels.iter().take(tel.fan_count) {
                    println!(
                        "通道 {}（{}）：{:.0}°C · 实际占空比 {}%（raw {}）· {} RPM（counter {}）",
                        channel.index + 1,
                        channel_name(channel.index),
                        channel.temperature_c,
                        channel.duty_percent,
                        channel.duty_raw,
                        channel.rpm,
                        channel.counter
                    );
                }
            }
            Err(err) => println!("Clevo 遥测读取失败：{err}"),
        },
        None => println!(
            "Clevo 适配器不可用：{}",
            outcome
                .unavailable_reason
                .unwrap_or_else(|| "未知原因".to_string())
        ),
    }

    match NvmlMonitor::open() {
        Some(nvml) => match nvml.read_temperature() {
            Some(temp) => println!("NVIDIA GPU：{} · {temp:.0}°C（NVML，只读）", nvml.name()),
            None => println!("NVIDIA GPU：{} · 温度读取失败（NVML）", nvml.name()),
        },
        None => println!("NVIDIA GPU：NVML 不可用"),
    }

    let mut generic = GenericMonitor::new();
    match generic.read_cpu_temperature() {
        Some((label, temp)) => println!("通用 CPU 温度：{label} · {temp:.1}°C（sysinfo）"),
        None => println!("通用 CPU 温度：不可用（sysinfo 未返回有效传感器）"),
    }
    if let Some((used, total)) = memory_status() {
        println!(
            "内存：已用 {:.1} GiB / 共 {:.1} GiB",
            used as f64 / 1024.0 / 1024.0 / 1024.0,
            total as f64 / 1024.0 / 1024.0 / 1024.0
        );
    }

    if clevo_ok {
        println!("结果：只读探测完成；没有调用任何写入函数。");
        0
    } else {
        println!("结果：未取得 Clevo 遥测；仅显示其他可用只读监控。");
        1
    }
}

/// 真机写入验证：只写 100%（提高转速的方向），逐通道读回确认，
/// 无论成功失败都发送恢复自动并读回。绝不在此命令中降低转速。
pub fn write_test() -> i32 {
    println!("{} — 真机写入验证（仅 100% + 恢复自动）", version_line());
    let outcome = open_clevo_backend();
    let Some(mut backend) = outcome.backend else {
        eprintln!(
            "Clevo 适配器不可用，拒绝写入：{}",
            outcome
                .unavailable_reason
                .unwrap_or_else(|| "未知原因".to_string())
        );
        return 2;
    };
    if !backend.is_write_eligible() {
        eprintln!(
            "写入门禁未通过，拒绝写入：{}",
            backend.identity().write_block_reason
        );
        return 2;
    }
    let expected = backend.expected_channels();
    let before = match backend.read_telemetry() {
        Ok(tel) => tel,
        Err(err) => {
            eprintln!("写入前读取遥测失败，未执行写入：{err}");
            return 2;
        }
    };
    if before.fan_count != expected {
        eprintln!(
            "通道数 {} 与已验证的 {expected} 不一致，拒绝写入",
            before.fan_count
        );
        return 2;
    }
    println!("写入前：{}", summarize_telemetry(&before));

    let mut ok = true;
    for channel in 0..expected {
        if let Err(err) = backend.write_channel(channel, 255) {
            println!("通道 {} 写入 100% 失败：{err}", channel + 1);
            ok = false;
        } else {
            println!("通道 {} 已写入 100%（raw 255）", channel + 1);
        }
    }
    if ok {
        match backend.read_telemetry() {
            Ok(tel) => {
                let confirmed = tel.fan_count == expected
                    && tel
                        .channels
                        .iter()
                        .take(expected)
                        .all(|c| c.duty_raw == 255);
                println!(
                    "写入后读回：{}（{}）",
                    if confirmed {
                        "确认全部通道 100%"
                    } else {
                        "未全部确认"
                    },
                    summarize_telemetry(&tel)
                );
                if !confirmed {
                    ok = false;
                }
            }
            Err(err) => {
                println!("写入后读回失败：{err}");
                ok = false;
            }
        }
    }

    // 无论上面的结果如何，都执行恢复自动并读回确认。
    match backend.restore_auto(expected) {
        Ok(()) => match backend.read_telemetry() {
            Ok(tel) => {
                println!(
                    "已发送恢复固件自动（0x69）并读回确认：{}",
                    summarize_telemetry(&tel)
                );
                println!(
                    "说明：已验证协议没有“控制所有者”查询；读回确认只证明恢复命令被接受且设备仍可读。"
                );
            }
            Err(err) => {
                println!("恢复自动后读回确认失败：{err}");
                ok = false;
            }
        },
        Err(err) => {
            println!("恢复固件自动失败：{err}");
            ok = false;
        }
    }
    if ok {
        println!("结果：100% 写入、读回与恢复自动均成功。");
        0
    } else {
        println!("结果：验证未全部成功，请立即查看上方读数并确认固件自动恢复。");
        1
    }
}
