//! 用户设置持久化、语言解析与 HKCU 开机自启动。
//!
//! - 设置文件：`%APPDATA%\Fan-Control\settings.json`（测试可用 `FAN_CONTROL_DATA_DIR`
//!   隔离到临时目录，避免污染真实用户配置）。
//! - 原子写入：先写 `settings.json.tmp`，再重命名替换。
//! - 自启动仅写当前用户 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`
//!   的 `Fan-Control` 值，不触碰系统级启动项或其他程序的值。
//! - 手动/曲线控制目标绝不持久化为“活动状态”；重启总是先恢复固件自动。

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use winreg::enums::{HKEY_CURRENT_USER, KEY_SET_VALUE};
use winreg::RegKey;

use crate::safety::{default_curve, normalize_curve, validate_curve, CurvePoint};

pub const SCHEMA_VERSION: u32 = 2;
pub const APP_DIR_NAME: &str = "Fan-Control";
pub const SETTINGS_FILE: &str = "settings.json";
pub const RUN_SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
pub const RUN_VALUE_NAME: &str = "Fan-Control";
pub const APP_REG_SUBKEY: &str = r"Software\Fan-Control";
pub const LANGUAGE_VALUE_NAME: &str = "Language";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[serde(rename = "zh-CN")]
    ZhCn,
    #[serde(rename = "en-US")]
    EnUs,
}

impl Language {
    pub fn code(self) -> &'static str {
        match self {
            Language::ZhCn => "zh-CN",
            Language::EnUs => "en-US",
        }
    }

    pub fn native_name(self) -> &'static str {
        match self {
            Language::ZhCn => "简体中文",
            Language::EnUs => "English",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim().to_ascii_lowercase().as_str() {
            "zh-cn" | "zh_cn" | "zh" | "2052" => Some(Language::ZhCn),
            "en-us" | "en_us" | "en" | "1033" => Some(Language::EnUs),
            _ => None,
        }
    }

    /// 由安装器的语言 ID（NSIS `$LANGUAGE`：2052 / 1033）转换。
    pub fn from_langid(id: u32) -> Option<Self> {
        match id {
            2052 => Some(Language::ZhCn),
            1033 => Some(Language::EnUs),
            _ => None,
        }
    }
}

/// 界面主题。默认使用亮色（白天）主题；深色主题可在设置中切换并持久化。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    #[default]
    #[serde(rename = "light")]
    Light,
    #[serde(rename = "dark")]
    Dark,
}

impl ThemeMode {
    pub fn code(self) -> &'static str {
        match self {
            ThemeMode::Light => "light",
            ThemeMode::Dark => "dark",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim().to_ascii_lowercase().as_str() {
            "light" => Some(ThemeMode::Light),
            "dark" => Some(ThemeMode::Dark),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub schema_version: u32,
    /// None 表示尚未保存语言：首次启动回退到安装器语言 / 系统 UI 语言。
    pub language: Option<Language>,
    pub auto_start: bool,
    pub silent_start: bool,
    /// 界面明暗主题，默认亮色（白天主题）。
    pub theme: ThemeMode,
    /// 是否显示实时趋势并采集 120 秒趋势历史；默认开启，关闭后完全跳过趋势绘制与采样。
    pub show_trends: bool,
    pub curve: Vec<CurvePoint>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            language: None,
            auto_start: false,
            silent_start: false,
            theme: ThemeMode::Light,
            show_trends: true,
            curve: default_curve(),
        }
    }
}

impl Settings {
    /// 归一化从磁盘读入的曲线：非法时回退默认并返回提示。
    pub fn sanitize(&mut self) -> Option<String> {
        if self.schema_version < SCHEMA_VERSION {
            // 旧版本设置缺少 theme 字段时由 serde 默认填入 Light；随后写入新 schema。
            self.schema_version = SCHEMA_VERSION;
        }
        match normalize_curve(&self.curve) {
            Ok(curve) if validate_curve(&curve).is_ok() => {
                self.curve = curve;
                None
            }
            _ => {
                self.curve = default_curve();
                Some(
                    "temperature curve in settings was invalid; default curve restored".to_string(),
                )
            }
        }
    }
}

/// 数据目录：默认 `%APPDATA%\Fan-Control`；`FAN_CONTROL_DATA_DIR` 仅用于测试隔离。
pub fn data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("FAN_CONTROL_DATA_DIR") {
        if !dir.is_empty() {
            return PathBuf::from(dir);
        }
    }
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join(APP_DIR_NAME)
}

#[derive(Clone, Debug)]
pub struct SettingsStore {
    path: PathBuf,
}

impl SettingsStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn default_location() -> Self {
        Self::new(data_dir().join(SETTINGS_FILE))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// 读取设置。文件不存在 → 默认值且无警告；损坏/非法 → 默认值 + 警告，
    /// 不覆盖原文件（直到用户主动保存）。
    pub fn load(&self) -> (Settings, Option<String>) {
        let bytes = match fs::read(&self.path) {
            Ok(bytes) => bytes,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                return (Settings::default(), None);
            }
            Err(err) => {
                return (
                    Settings::default(),
                    Some(format!(
                        "无法读取设置文件（{}）：{err}",
                        self.path.display()
                    )),
                );
            }
        };
        match serde_json::from_slice::<Settings>(&bytes) {
            Ok(mut settings) => {
                let warning = settings.sanitize();
                (settings, warning)
            }
            Err(err) => (
                Settings::default(),
                Some(format!(
                    "设置文件内容无效（{}）：{err}；已回退默认值且未覆盖原文件",
                    self.path.display()
                )),
            ),
        }
    }

    /// 原子保存：写临时文件 → flush/sync → rename 覆盖。
    pub fn save(&self, settings: &Settings) -> Result<(), String> {
        let dir = self
            .path
            .parent()
            .ok_or_else(|| "设置文件路径没有父目录".to_string())?;
        fs::create_dir_all(dir).map_err(|e| format!("创建设置目录失败：{e}"))?;
        let json =
            serde_json::to_vec_pretty(settings).map_err(|e| format!("序列化设置失败：{e}"))?;
        let tmp = self.path.with_extension("json.tmp");
        {
            use std::io::Write;
            let mut file =
                fs::File::create(&tmp).map_err(|e| format!("创建设置临时文件失败：{e}"))?;
            file.write_all(&json)
                .map_err(|e| format!("写入设置临时文件失败：{e}"))?;
            file.sync_all()
                .map_err(|e| format!("同步设置临时文件失败：{e}"))?;
        }
        if let Err(err) = fs::rename(&tmp, &self.path) {
            let _ = fs::remove_file(&tmp);
            return Err(format!("替换设置文件失败：{err}"));
        }
        Ok(())
    }
}

/// 读取安装器为首次启动写入的语言（HKCU\Software\Fan-Control\Language）。
pub fn read_installer_language() -> Option<Language> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let key = hkcu.open_subkey(APP_REG_SUBKEY).ok()?;
    let value: String = key.get_value(LANGUAGE_VALUE_NAME).ok()?;
    Language::from_code(&value)
}

/// 系统 UI 语言：2052（简体中文）→ zh-CN，其余 → en-US。
pub fn system_language() -> Language {
    let id = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() };
    if id == 2052 || (id & 0x3FF) == 4 {
        Language::ZhCn
    } else {
        Language::EnUs
    }
}

/// 首次启动语言：设置中已保存则用设置；否则用安装器所选语言；最后回退系统语言。
pub fn effective_language(settings_language: Option<Language>) -> Language {
    settings_language
        .or_else(read_installer_language)
        .unwrap_or_else(system_language)
}

/// Run 值：带引号的 exe 绝对路径（不含参数；是否静默由设置决定）。
pub fn autostart_command(exe_path: &Path) -> String {
    format!("\"{}\"", exe_path.display())
}

/// 写入或删除当前用户的 Fan-Control 自启动项。
pub fn set_autostart(enabled: bool, exe_path: &Path) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    if enabled {
        let (key, _) = hkcu
            .create_subkey(RUN_SUBKEY)
            .map_err(|e| format!("打开 Run 注册表项失败：{e}"))?;
        let command = autostart_command(exe_path);
        key.set_value(RUN_VALUE_NAME, &command)
            .map_err(|e| format!("写入开机自启动项失败：{e}"))?;
        Ok(())
    } else {
        match hkcu.open_subkey_with_flags(RUN_SUBKEY, KEY_SET_VALUE) {
            Ok(key) => match key.delete_value(RUN_VALUE_NAME) {
                Ok(()) => Ok(()),
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(err) => Err(format!("删除开机自启动项失败：{err}")),
            },
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(err) => Err(format!("打开 Run 注册表项失败：{err}")),
        }
    }
}

/// 当前用户 Run 项中 Fan-Control 的值（若存在）。
pub fn autostart_value() -> Option<String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let key = hkcu.open_subkey(RUN_SUBKEY).ok()?;
    key.get_value::<String, _>(RUN_VALUE_NAME).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_is_default_without_warning() {
        let dir = tempfile::tempdir().unwrap();
        let store = SettingsStore::new(dir.path().join("settings.json"));
        let (settings, warning) = store.load();
        assert!(warning.is_none());
        assert_eq!(settings.schema_version, SCHEMA_VERSION);
        assert!(!settings.auto_start);
        assert!(!settings.silent_start);
        assert_eq!(settings.theme, ThemeMode::Light, "默认使用亮色（白天）主题");
        assert!(settings.language.is_none());
        assert_eq!(settings.curve, default_curve());
    }

    #[test]
    fn theme_round_trips_and_old_settings_default_to_light() {
        let dir = tempfile::tempdir().unwrap();
        let store = SettingsStore::new(dir.path().join("settings.json"));
        let mut settings = Settings::default();
        settings.theme = ThemeMode::Dark;
        store.save(&settings).unwrap();
        let (loaded, _) = store.load();
        assert_eq!(loaded.theme, ThemeMode::Dark);

        // 旧版 settings.json 没有 theme 字段：必须回退为亮色，而不是报错。
        let defaults = Settings::default();
        let mut value = serde_json::to_value(&defaults).unwrap();
        value.as_object_mut().unwrap().remove("theme");
        value.as_object_mut().unwrap().remove("show_trends");
        value["schema_version"] = serde_json::Value::from(1);
        fs::write(store.path(), serde_json::to_vec(&value).unwrap()).unwrap();
        let (loaded, warning) = store.load();
        assert!(warning.is_none(), "{warning:?}");
        assert_eq!(loaded.theme, ThemeMode::Light);
        assert!(
            loaded.show_trends,
            "旧设置缺少 show_trends 时默认开启实时趋势"
        );
        assert_eq!(loaded.schema_version, SCHEMA_VERSION);
        assert_eq!(ThemeMode::from_code("dark"), Some(ThemeMode::Dark));
        assert_eq!(ThemeMode::from_code("LIGHT"), Some(ThemeMode::Light));
    }

    #[test]
    fn save_and_load_roundtrip_is_atomic() {
        let dir = tempfile::tempdir().unwrap();
        let store = SettingsStore::new(dir.path().join("settings.json"));
        let mut settings = Settings::default();
        settings.auto_start = true;
        settings.silent_start = true;
        settings.show_trends = false;
        settings.language = Some(Language::EnUs);
        settings.curve = vec![
            CurvePoint {
                temperature_c: 40.0,
                percent: 50.0,
            },
            CurvePoint {
                temperature_c: 80.0,
                percent: 100.0,
            },
        ];
        store.save(&settings).unwrap();
        assert!(!dir.path().join("settings.json.tmp").exists());
        let (loaded, warning) = store.load();
        assert!(warning.is_none());
        assert!(loaded.auto_start);
        assert!(loaded.silent_start);
        assert!(!loaded.show_trends);
        assert_eq!(loaded.language, Some(Language::EnUs));
        assert_eq!(loaded.curve.len(), 2);
    }

    #[test]
    fn trend_visibility_round_trips_and_defaults_to_on() {
        assert!(Settings::default().show_trends);
        let dir = tempfile::tempdir().unwrap();
        let store = SettingsStore::new(dir.path().join("settings.json"));
        let mut settings = Settings::default();
        settings.show_trends = false;
        store.save(&settings).unwrap();
        let (loaded, warning) = store.load();
        assert!(warning.is_none());
        assert!(!loaded.show_trends);

        let old_json = r#"{"schema_version":2,"language":null,"auto_start":false,"silent_start":false,"theme":"light","curve":[{"temperature_c":40.0,"percent":40.0},{"temperature_c":85.0,"percent":100.0}]}"#;
        fs::write(store.path(), old_json).unwrap();
        let (loaded, warning) = store.load();
        assert!(warning.is_none(), "{warning:?}");
        assert!(
            loaded.show_trends,
            "缺少 show_trends 的旧设置必须默认显示实时趋势"
        );
    }

    #[test]
    fn corrupt_file_falls_back_without_overwriting() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        fs::write(&path, b"{ not json").unwrap();
        let store = SettingsStore::new(path.clone());
        let (settings, warning) = store.load();
        assert!(warning.is_some());
        assert!(!settings.auto_start);
        assert_eq!(fs::read(&path).unwrap(), b"{ not json");
    }

    #[test]
    fn invalid_curve_falls_back_to_default() {
        let dir = tempfile::tempdir().unwrap();
        let store = SettingsStore::new(dir.path().join("settings.json"));
        let mut settings = Settings::default();
        settings.curve = vec![
            CurvePoint {
                temperature_c: 70.0,
                percent: 60.0,
            },
            CurvePoint {
                temperature_c: 40.0,
                percent: 40.0,
            },
        ];
        store.save(&settings).unwrap();
        let (loaded, warning) = store.load();
        assert!(warning.is_none(), "乱序但合法的曲线会被归一化");
        assert_eq!(loaded.curve[0].temperature_c, 40.0);

        let mut bad = settings.clone();
        bad.curve = vec![CurvePoint {
            temperature_c: 50.0,
            percent: 50.0,
        }];
        store.save(&bad).unwrap();
        let (loaded, warning) = store.load();
        assert!(warning.is_some());
        assert_eq!(loaded.curve, default_curve());
    }

    #[test]
    fn language_codes_round_trip() {
        assert_eq!(Language::ZhCn.code(), "zh-CN");
        assert_eq!(Language::EnUs.code(), "en-US");
        assert_eq!(Language::from_code("zh-CN"), Some(Language::ZhCn));
        assert_eq!(Language::from_code("en-us"), Some(Language::EnUs));
        assert_eq!(Language::from_code("fr-FR"), None);
        assert_eq!(Language::from_langid(2052), Some(Language::ZhCn));
        assert_eq!(Language::from_langid(1033), Some(Language::EnUs));
    }

    #[test]
    fn autostart_command_is_quoted_absolute_path() {
        let cmd = autostart_command(Path::new(
            r"D:\Program Files (x86)\Fan-Control\Fan-Control.exe",
        ));
        assert_eq!(
            cmd,
            "\"D:\\Program Files (x86)\\Fan-Control\\Fan-Control.exe\""
        );
    }
}
