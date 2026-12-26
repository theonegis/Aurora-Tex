use gpui::{rgb, App};
use gpui_component::{Theme, ThemeMode};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

pub const THEMES: [(&str, u32); 9] = [
    ("暖红", 0xdb5d6b),
    ("橙", 0xdf843d),
    ("黄", 0xbd8b00),
    ("绿", 0x439c66),
    ("极光青", 0x348e9b),
    ("蓝", 0x4a7fc9),
    ("紫", 0x706bdd),
    ("堇紫", 0x9965c9),
    ("墨", 0x22232c),
];

#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub theme: usize,
    pub latex_auto: bool,
    pub delay: u16,
    pub ui: String,
    pub markdown: String,
    pub markdown_size: u8,
    pub editor: String,
    pub ui_size: u8,
    pub editor_size: u8,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: 4,
            latex_auto: false,
            delay: 30,
            ui: String::new(),
            markdown: String::new(),
            markdown_size: 11,
            editor: String::new(),
            ui_size: 14,
            editor_size: 16,
        }
    }
}
impl Settings {
    fn path() -> Option<PathBuf> {
        Some(dirs::config_dir()?.join("AuroraTex/preferences.json"))
    }
    fn parse(data: &[u8]) -> Self {
        let mut s: Self = serde_json::from_slice(data).unwrap_or_default();
        if s.theme >= THEMES.len() {
            s.theme = 4;
        }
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
        self.theme == 8
    }
    pub fn accent(&self) -> gpui::Rgba {
        rgb(if self.dark() {
            0x5fd0bf
        } else {
            THEMES[self.theme].1
        })
    }
    pub fn apply(&self, cx: &mut App) {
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
        markdown_size: 17,
        latex_auto: true,
        delay: 48,
        ..Default::default()
    };
    assert_eq!(Settings::parse(&serde_json::to_vec(&s).unwrap()), s);
    assert_eq!(Settings::parse(b"{}").delay, 30);
    assert_eq!(Settings::parse(br#"{"theme":999,"ui_size":2}"#).ui_size, 12);
}
