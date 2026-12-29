use gpui::{rgb, App};
use gpui_component::{Theme, ThemeMode};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[cfg(target_os = "linux")]
fn fontconfig_family(generic: &str) -> Option<String> {
    let output = std::process::Command::new("fc-match")
        .args(["-f", "%{family[0]}", generic])
        .output()
        .ok()?;
    let family = String::from_utf8(output.stdout).ok()?;
    (output.status.success() && !family.trim().is_empty()).then_some(family)
}

// Keep the empty setting portable. Resolve it on this machine for both the editor and sample.
fn system_monospace() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        objc2_app_kit::NSFont::userFixedPitchFontOfSize(0.)?
            .familyName()
            .map(|family| family.to_string())
    }
    #[cfg(target_os = "linux")]
    {
        static FAMILY: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
        FAMILY
            .get_or_init(|| fontconfig_family("monospace"))
            .clone()
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        // The Windows theme already uses Consolas.
        None
    }
}

pub const THEMES: [(&str, u32); 9] = [
    ("暖红", 0xe0485a),
    ("橙", 0xd97316),
    ("黄", 0xb58100),
    ("绿", 0x248a4e),
    ("极光青", 0x138494),
    ("蓝", 0x0071e3),
    ("紫", 0x5856d6),
    ("堇紫", 0x9b4dca),
    ("墨", 0x3a3a40),
];

#[derive(Serialize, Deserialize, Debug, Clone, Copy, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Appearance {
    Light,
    Dark,
    #[default]
    System,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub ai: crate::ai::Config,
    pub theme: usize,
    pub appearance: Appearance,
    pub mica: bool,
    #[serde(skip)]
    pub system_dark: bool,
    pub english: bool,
    pub line_numbers: bool,
    pub wrap: bool,
    pub linked_scroll: bool,
    pub guides: bool,
    pub spaces: usize,
    pub latex_auto: bool,
    pub typst_cli: Option<PathBuf>,
    pub autosave: bool,
    pub save_interval: u16,
    pub delay: u16,
    pub ui: String,
    pub markdown: String,
    pub markdown_latin: String,
    pub markdown_template: crate::markdown::Template,
    pub markdown_size: u8,
    pub editor: String,
    pub ui_size: u8,
    pub editor_size: u8,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            ai: Default::default(),
            theme: 4,
            appearance: Appearance::System,
            mica: true,
            system_dark: false,
            english: false,
            line_numbers: true,
            wrap: true,
            linked_scroll: true,
            guides: false,
            spaces: 2,
            latex_auto: false,
            typst_cli: None,
            autosave: true,
            save_interval: 30,
            delay: 30,
            ui: String::new(),
            markdown: String::new(),
            markdown_latin: String::new(),
            markdown_template: Default::default(),
            markdown_size: 11,
            editor: String::new(),
            ui_size: 14,
            editor_size: 16,
        }
    }
}
impl Settings {
    #[cfg(test)]
    fn path() -> Option<PathBuf> {
        // UI tests exercise Apply and quick switching without touching user preferences.
        thread_local! {
            static DIR: tempfile::TempDir = tempfile::tempdir().unwrap();
        }
        Some(DIR.with(|dir| dir.path().join("preferences.json")))
    }

    #[cfg(not(test))]
    fn path() -> Option<PathBuf> {
        Some(dirs::config_dir()?.join("AuroraTex/preferences.json"))
    }
    fn parse(data: &[u8]) -> Self {
        let mut s: Self = serde_json::from_slice(data).unwrap_or_default();
        // Existing installations selected dark mode via the ninth swatch.
        if let Ok(serde_json::Value::Object(map)) = serde_json::from_slice(data) {
            // Older preferences had just one body font for both scripts.
            if !map.contains_key("markdown_latin") && !crate::markdown::cjk_family(&s.markdown) {
                s.markdown_latin = std::mem::take(&mut s.markdown);
            }
            if map.contains_key("theme") && !map.contains_key("appearance") {
                s.appearance = if s.theme == 8 {
                    Appearance::Dark
                } else {
                    Appearance::Light
                };
            }
        }
        if s.theme >= THEMES.len() {
            s.theme = 4;
        }
        s.spaces = s.spaces.clamp(1, 8);
        s.save_interval = s.save_interval.clamp(1, 3600);
        s.delay = s.delay.clamp(1, 3600);
        s.markdown_size = s.markdown_size.clamp(8, 40);
        s.ui_size = s.ui_size.clamp(12, 18);
        s.editor_size = s.editor_size.clamp(11, 32);
        s
    }
    pub fn load() -> Self {
        Self::path()
            .and_then(|p| fs::read(p).ok())
            .map(|b| Self::parse(&b))
            .unwrap_or_default()
    }
    pub fn save(&self) -> anyhow::Result<()> {
        let path = Self::path().ok_or_else(|| anyhow::anyhow!("无法定位配置目录"))?;
        fs::create_dir_all(path.parent().unwrap())?;
        crate::write_atomic(&path, &serde_json::to_vec_pretty(self)?)
    }
    pub fn dark(&self) -> bool {
        self.appearance == Appearance::Dark
            || self.appearance == Appearance::System && self.system_dark
    }
    pub fn accent(&self) -> gpui::Rgba {
        rgb(if self.dark() {
            [
                0xff8794, 0xffa95e, 0xf2cb5b, 0x5cd68d, 0x5ccfd9, 0x6cb4ff, 0x9b95ff, 0xc794ff,
                0xb5b9c4,
            ][self.theme]
        } else {
            THEMES[self.theme].1
        })
    }
    pub fn apply(&self, cx: &mut App) {
        gpui_component::set_locale(if self.english { "en" } else { "zh-CN" });
        Theme::change(
            if self.dark() {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            },
            None,
            cx,
        );
        let t = Theme::global_mut(cx);
        // On Linux GPUI's generic fallback can put Latin labels above the
        // icon center. Use the desktop face and keep explicit UI overrides.
        #[cfg(target_os = "linux")]
        {
            static UI: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
            if let Some(family) = UI.get_or_init(|| fontconfig_family("sans-serif")) {
                t.font_family = family.clone().into();
            }
        }
        if let Some(family) = system_monospace() {
            t.mono_font_family = family.into();
        }
        if self.dark() {
            t.colors.background = rgb(0x1e1e20).into();
            let style = &mut std::sync::Arc::make_mut(&mut t.highlight_theme).style;
            style.editor_background = Some(rgb(0x1e1e20).into());
            style.editor_foreground = Some(rgb(0xf2f2f7).into());
            style.editor_active_line = Some(rgb(0x28282c).into());
            t.colors.foreground = rgb(0xf2f2f7).into();
            t.colors.muted_foreground = rgb(0x98989d).into();
            t.colors.border = rgb(0x36363a).into();
            t.colors.popover = rgb(0x2c2c30).into();
            t.colors.input = rgb(0x3a3a3f).into();
        } else {
            t.colors.background = rgb(0xffffff).into();
            let style = &mut std::sync::Arc::make_mut(&mut t.highlight_theme).style;
            style.editor_background = Some(rgb(0xffffff).into());
            style.editor_foreground = Some(rgb(0x1d1d1f).into());
            style.editor_active_line = Some(rgb(0xf5f5f7).into());
            t.colors.foreground = rgb(0x1d1d1f).into();
            t.colors.muted_foreground = rgb(0x6e6e73).into();
            t.colors.border = rgb(0xe2e2e7).into();
            t.colors.popover = rgb(0xffffff).into();
            t.colors.input = rgb(0xd8d8de).into();
        }
        t.colors.primary = self.accent().into();
        t.colors.caret = self.accent().into();
        t.colors.ring = self.accent().into();
    }
}
#[test]
fn preferences() {
    let s = Settings {
        ui: "苹方".into(),
        editor: "Menlo".into(),
        theme: 8,
        markdown: "Songti SC".into(),
        markdown_template: crate::markdown::Template::Azure,
        markdown_latin: "Georgia".into(),
        markdown_size: 17,
        latex_auto: true,
        delay: 48,
        autosave: false,
        save_interval: 15,
        ..Default::default()
    };
    assert_eq!(Settings::parse(&serde_json::to_vec(&s).unwrap()), s);
    assert!(Settings::parse(b"{}").mica);
    let mut manual = Settings::parse(br#"{"mica":false,"markdown":"Georgia"}"#);
    assert_eq!(manual.markdown_latin, "Georgia");
    manual.english = true;
    assert!(!Settings::parse(&serde_json::to_vec(&manual).unwrap()).mica);
    assert_eq!(Settings::parse(b"{}").spaces, 2);
    assert_eq!(Settings::parse(b"{}").delay, 30);
    assert!(Settings::parse(b"{}").autosave);
    assert_eq!(Settings::parse(b"{}").save_interval, 30);
    assert_eq!(Settings::parse(br#"{"save_interval":0}"#).save_interval, 1);
    assert_eq!(
        Settings::parse(br#"{"save_interval":9999}"#).save_interval,
        3600
    );
    assert_eq!(Settings::parse(br#"{"theme":999,"ui_size":2}"#).ui_size, 12);
}

#[test]
fn independent_appearance() {
    let mut s = Settings::parse(br#"{"theme":8}"#);
    assert!(s.dark());
    s.appearance = Appearance::System;
    assert!(!s.dark());
    s.system_dark = true;
    assert!(s.dark());
    s.appearance = Appearance::Light;
    assert!(!s.dark());
    s.theme = 3;
    s.appearance = Appearance::Dark;
    assert!(s.dark());
    let restored = Settings::parse(&serde_json::to_vec(&s).unwrap());
    assert!(restored.dark() && !restored.system_dark);
}
