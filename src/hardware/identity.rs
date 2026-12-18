//! 机器身份与写入白名单门禁。
//!
//! 这里只读取系统信息并做纯判断，不加载任何 DLL。DLL 的 SHA-256 由
//! `clevo` 适配器在加载前计算，然后交给 `evaluate_write_gate` 统一判定。

use serde::{Deserialize, Serialize};
use winreg::enums::HKEY_LOCAL_MACHINE;
use winreg::RegKey;

pub const CLEVO_MANUFACTURER: &str = "HASEE Computer";
pub const CLEVO_MODEL: &str = "N960SC";
pub const CLEVO_BIOS_VERSION: &str = "1.07.02THZX";
pub const CLEVO_DLL_SHA256: &str =
    "5bc9d882b9e01eed07aacc8400bf70affdb829f60e22b1b7cd818dec9d2cb632";
pub const CLEVO_DLL_PATH: &str = r"C:\Program Files (x86)\ControlCenter\InsydeDCHU.dll";
pub const CLEVO_CHANNEL_COUNT: usize = 2;
pub const CLEVO_ADAPTER_NAME: &str = "Clevo DCHU";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SystemIdentity {
    pub manufacturer: String,
    pub model: String,
    pub bios_version: String,
    pub os: String,
    pub architecture: String,
    pub cpu_name: String,
    pub dll_path: String,
    pub dll_sha256: String,
    pub adapter: String,
    pub expected_channels: usize,
    pub write_eligible: bool,
    pub write_block_reason: String,
}

impl SystemIdentity {
    /// 仅用于测试的构造器，避免在测试里访问真实注册表。
    #[cfg(test)]
    pub fn fixture() -> Self {
        Self {
            manufacturer: CLEVO_MANUFACTURER.to_string(),
            model: CLEVO_MODEL.to_string(),
            bios_version: CLEVO_BIOS_VERSION.to_string(),
            os: "Windows 10 Pro".to_string(),
            architecture: "x86_64".to_string(),
            cpu_name: "Intel Core i5-10400".to_string(),
            dll_path: CLEVO_DLL_PATH.to_string(),
            dll_sha256: CLEVO_DLL_SHA256.to_string(),
            adapter: CLEVO_ADAPTER_NAME.to_string(),
            expected_channels: CLEVO_CHANNEL_COUNT,
            write_eligible: true,
            write_block_reason: String::new(),
        }
    }
}

fn read_reg_string(root: &RegKey, subkey: &str, name: &str) -> Option<String> {
    let key = root.open_subkey(subkey).ok()?;
    let value: String = key.get_value(name).ok()?;
    let value = value.trim().trim_matches('\0').trim().to_string();
    if value.is_empty() {
        None
    } else {
        Some(value)
    }
}

fn read_os_name() -> String {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let subkey = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    let product = read_reg_string(&hklm, subkey, "ProductName").unwrap_or_else(|| "Windows".into());
    let display = read_reg_string(&hklm, subkey, "DisplayVersion")
        .or_else(|| read_reg_string(&hklm, subkey, "ReleaseId"));
    let build = read_reg_string(&hklm, subkey, "CurrentBuildNumber");
    let ubr: Option<u32> = hklm
        .open_subkey(subkey)
        .ok()
        .and_then(|k| k.get_value("UBR").ok());
    let mut details = Vec::new();
    if let Some(d) = display {
        details.push(d);
    }
    if let Some(b) = build {
        match ubr {
            Some(u) if u > 0 => details.push(format!("{b}.{u}")),
            _ => details.push(b),
        }
    }
    if details.is_empty() {
        product
    } else {
        format!("{product}（{}）", details.join(" · "))
    }
}

/// 读取机器、操作系统与 CPU 身份。缺失的字段留空，由门禁给出原因。
pub fn read_system_identity() -> SystemIdentity {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let bios = r"HARDWARE\DESCRIPTION\System\BIOS";
    let manufacturer = read_reg_string(&hklm, bios, "SystemManufacturer").unwrap_or_default();
    let model = read_reg_string(&hklm, bios, "SystemProductName").unwrap_or_default();
    let bios_version = read_reg_string(&hklm, bios, "BIOSVersion").unwrap_or_default();
    let cpu_name = read_reg_string(
        &hklm,
        r"HARDWARE\DESCRIPTION\System\CentralProcessor\0",
        "ProcessorNameString",
    )
    .unwrap_or_default();

    let architecture = std::env::consts::ARCH.to_string();
    SystemIdentity {
        manufacturer,
        model,
        bios_version,
        os: read_os_name(),
        architecture,
        cpu_name,
        dll_path: CLEVO_DLL_PATH.to_string(),
        dll_sha256: String::new(),
        adapter: "通用只读监控".to_string(),
        expected_channels: CLEVO_CHANNEL_COUNT,
        write_eligible: false,
        write_block_reason: "尚未完成写入门禁评估".to_string(),
    }
}

/// 写入资格的单一判定入口。DLL 哈希不匹配时，调用方不得在判定前加载 DLL。
pub fn evaluate_write_gate(identity: &SystemIdentity, exports_ok: bool) -> (bool, String) {
    let mut reasons: Vec<String> = Vec::new();
    if !(cfg!(target_os = "windows") && cfg!(target_arch = "x86_64")) {
        reasons.push("仅支持 Windows x64".to_string());
    }
    if identity.architecture != "x86_64" {
        reasons.push("运行架构不是 x86_64".to_string());
    }
    if !identity
        .manufacturer
        .trim()
        .eq_ignore_ascii_case(CLEVO_MANUFACTURER)
    {
        reasons.push(format!("厂商不匹配（期望 {CLEVO_MANUFACTURER}）"));
    }
    if !identity.model.trim().eq_ignore_ascii_case(CLEVO_MODEL) {
        reasons.push(format!("机型不匹配（期望 {CLEVO_MODEL}）"));
    }
    if !identity
        .bios_version
        .trim()
        .eq_ignore_ascii_case(CLEVO_BIOS_VERSION)
    {
        reasons.push(format!("BIOS 版本不匹配（期望 {CLEVO_BIOS_VERSION}）"));
    }
    if !identity.dll_sha256.eq_ignore_ascii_case(CLEVO_DLL_SHA256) {
        reasons.push("DLL SHA-256 不匹配".to_string());
    }
    if !exports_ok {
        reasons.push("DLL 导出不可用".to_string());
    }
    if reasons.is_empty() {
        (true, String::new())
    } else {
        (false, format!("写入已禁用：{}", reasons.join("；")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matching_identity_passes_gate() {
        let id = SystemIdentity::fixture();
        let (ok, reason) = evaluate_write_gate(&id, true);
        assert!(ok, "{reason}");
        assert!(reason.is_empty());
    }

    #[test]
    fn any_changed_field_blocks_write() {
        let cases: Vec<(&str, Box<dyn Fn(&mut SystemIdentity)>)> = vec![
            (
                "manufacturer",
                Box::new(|i| i.manufacturer = "Other".into()),
            ),
            ("model", Box::new(|i| i.model = "N950".into())),
            ("bios", Box::new(|i| i.bios_version = "1.07.03".into())),
            ("hash", Box::new(|i| i.dll_sha256 = "00".repeat(32))),
        ];
        for (name, change) in cases {
            let mut id = SystemIdentity::fixture();
            change(&mut id);
            let (ok, reason) = evaluate_write_gate(&id, true);
            assert!(!ok, "{name} should block");
            assert!(!reason.is_empty());
        }
        let id = SystemIdentity::fixture();
        assert!(
            !evaluate_write_gate(&id, false).0,
            "exports missing should block"
        );
    }

    #[test]
    fn gate_ignores_case_and_surrounding_whitespace() {
        let mut id = SystemIdentity::fixture();
        id.manufacturer = "  hasee computer ".into();
        id.model = " n960sc ".into();
        id.bios_version = "1.07.02thzx".into();
        assert!(evaluate_write_gate(&id, true).0);
    }
}
