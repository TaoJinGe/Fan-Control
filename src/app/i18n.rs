use crate::settings::Language;

/// 轻量双语取词：静态 UI 文案使用 zh-CN / en-US 两套。
/// 引擎/协议产生的诊断文本保持中文，作为技术详情展示。
pub fn t<'a>(lang: Language, zh: &'a str, en: &'a str) -> &'a str {
    match lang {
        Language::ZhCn => zh,
        Language::EnUs => en,
    }
}
