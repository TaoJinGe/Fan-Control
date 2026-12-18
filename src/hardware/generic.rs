//! 通用只读系统监控：CPU 温度（Windows 热区 / sysinfo）与内存占用。
//!
//! 这些数据用于非 Clevo 适配器或作为补充读数；读取不到就返回 `None`，
//! 界面必须显示“不可用”，不得使用模拟数据。

use sysinfo::Components;
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

pub struct GenericMonitor {
    components: Option<Components>,
}

impl GenericMonitor {
    pub fn new() -> Self {
        Self {
            components: Some(Components::new_with_refreshed_list()),
        }
    }

    /// 返回优先的可信 CPU 温度：优先带 CPU/Package 标签的传感器，取最高温。
    /// Windows 上的 ACPI 热区常命名为 “Thermal Zone”，也作为候选。
    pub fn read_cpu_temperature(&mut self) -> Option<(String, f32)> {
        let components = self.components.as_mut()?;
        components.refresh(false);
        let mut best: Option<(u8, String, f32)> = None;
        for component in components.iter() {
            let Some(temp) = component.temperature() else {
                continue;
            };
            if !temp.is_finite() || temp <= 0.0 || temp > 125.0 {
                continue;
            }
            let label = component.label().trim().to_string();
            let lower = label.to_lowercase();
            if lower.contains("gpu") || lower.contains("nvme") || lower.contains("ssd") {
                continue;
            }
            let score = if lower.contains("cpu")
                || lower.contains("package")
                || lower.contains("tctl")
                || lower.contains("core")
            {
                2
            } else {
                1
            };
            let better = match &best {
                None => true,
                Some((best_score, _, best_temp)) => {
                    score > *best_score || (score == *best_score && temp > *best_temp)
                }
            };
            if better {
                best = Some((score, label, temp));
            }
        }
        best.map(|(_, label, temp)| (label, temp))
    }
}

impl Default for GenericMonitor {
    fn default() -> Self {
        Self::new()
    }
}

/// 物理内存使用情况（已用字节, 总字节）。
pub fn memory_status() -> Option<(u64, u64)> {
    let mut status: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    status.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
    let ok = unsafe { GlobalMemoryStatusEx(&mut status) };
    if ok == 0 || status.ullTotalPhys == 0 {
        return None;
    }
    let total = status.ullTotalPhys;
    let used = total.saturating_sub(status.ullAvailPhys);
    Some((used, total))
}

#[cfg(test)]
mod tests {
    use super::memory_status;

    #[test]
    fn memory_status_is_realistic() {
        let (used, total) = memory_status().expect("Windows memory status");
        assert!(total > 0);
        assert!(used <= total);
        assert!(used > 0);
    }
}
