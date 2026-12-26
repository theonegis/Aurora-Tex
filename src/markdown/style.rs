use crate::Settings;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Template {
    #[default]
    Classic,
    Clear,
    Journal,
    Azure,
    Coast,
    Column,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Decoration {
    Plain,
    Rule,
    Bar,
}

impl Template {
    pub const ALL: [Self; 6] = [
        Self::Classic,
        Self::Clear,
        Self::Journal,
        Self::Azure,
        Self::Coast,
        Self::Column,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Classic => "经典书卷",
            Self::Clear => "简洁笔记",
            Self::Journal => "学术期刊",
            Self::Azure => "蓝墨文稿",
            Self::Coast => "海岸手册",
            Self::Column => "专栏随笔",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::Classic => "全衬线 · 黑色标题",
            Self::Clear => "全无衬线 · 黑色标题",
            Self::Journal => "无衬线标题 · 衬线正文",
            Self::Azure => "全衬线 · 蓝色标题",
            Self::Coast => "全无衬线 · 蓝色标题",
            Self::Column => "衬线标题 · 无衬线正文",
        }
    }
    pub fn serif(self, heading: bool) -> bool {
        match self {
            Self::Classic | Self::Azure => true,
            Self::Clear | Self::Coast => false,
            Self::Journal => !heading,
            Self::Column => heading,
        }
    }
    pub fn color(self, dark: bool) -> u32 {
        match (self, dark) {
            (Self::Azure | Self::Coast | Self::Column, false) => 0x215fa7,
            (Self::Azure | Self::Coast | Self::Column, true) => 0x90c2ff,
            (_, false) => 0x171b22,
            (_, true) => 0xf2f5fa,
        }
    }
    pub fn decoration(self) -> Decoration {
        match self {
            Self::Journal | Self::Azure => Decoration::Rule,
            Self::Coast => Decoration::Bar,
            _ => Decoration::Plain,
        }
    }
}

pub fn scale(level: u8) -> f32 {
    match level {
        1 => 1.9,
        2 => 1.48,
        3 => 1.24,
        4 => 1.12,
        _ => 1.,
    }
}

fn cjk(c: char) -> bool {
    matches!(c as u32, 0x2e80..=0x9fff | 0xac00..=0xd7af | 0xf900..=0xfaff | 0xfe30..=0xfe4f | 0xff01..=0xffef | 0x20000..=0x323af | 0x2014 | 0x2018..=0x201d | 0x2026)
}
pub fn cjk_family(name: &str) -> bool {
    name.chars().any(cjk)
        || [
            "CJK",
            " SC",
            " TC",
            "Songti",
            "PingFang",
            "YaHei",
            "SimSun",
            "SimHei",
            "Kaiti",
            "Source Han",
            "FangSong",
        ]
        .iter()
        .any(|s| name.contains(s))
}

// Both renderers split on the same UTF-8 boundaries. Keep combining marks
// and variation selectors with their preceding character.
pub fn scripts(mut text: &str) -> impl Iterator<Item = (bool, &str)> {
    std::iter::from_fn(move || {
        let chinese = cjk(text.chars().next()?);
        let end = text
            .char_indices()
            .skip(1)
            .find(|(_, c)| {
                !matches!(*c as u32,0x300..=0x36f | 0xfe00..=0xfe0f | 0xe0100..=0xe01ef)
                    && cjk(*c) != chinese
            })
            .map_or(text.len(), |(i, _)| i);
        let run = &text[..end];
        text = &text[end..];
        Some((chinese, run))
    })
}

#[derive(Clone)]
pub struct Style {
    pub template: Template,
    pub size: u8,
    pub families: [[String; 2]; 2],
}
impl Style {
    pub fn new(s: &Settings, available: &[String]) -> Self {
        let choose = |heading: bool, chinese: bool| {
            let custom = if chinese {
                &s.markdown
            } else {
                &s.markdown_latin
            };
            if !heading && !custom.is_empty() && available.contains(custom) {
                return custom.clone();
            }
            let candidates: &[&str] = match (s.markdown_template.serif(heading), chinese) {
                (true, false) => &[
                    "Georgia",
                    "Times New Roman",
                    "Liberation Serif",
                    "Noto Serif",
                    "DejaVu Serif",
                ],
                (false, false) => &[
                    "Helvetica Neue",
                    "Segoe UI",
                    "Arial",
                    "Noto Sans",
                    "Liberation Sans",
                    "DejaVu Sans",
                ],
                (true, true) => &[
                    "Songti SC",
                    "Noto Serif CJK SC",
                    "Source Han Serif SC",
                    "SimSun",
                    "STSong",
                    "Noto Sans CJK SC",
                    "Microsoft YaHei",
                    "PingFang SC",
                ],
                (false, true) => &[
                    "PingFang SC",
                    "Microsoft YaHei",
                    "Noto Sans CJK SC",
                    "Source Han Sans SC",
                    "WenQuanYi Micro Hei",
                    "SimHei",
                    "Songti SC",
                    "SimSun",
                ],
            };
            candidates
                .iter()
                .find_map(|&name| available.iter().find(|a| a.eq_ignore_ascii_case(name)))
                .cloned()
                .unwrap_or_default()
        };
        Self {
            template: s.markdown_template,
            size: s.markdown_size,
            families: [
                [choose(false, false), choose(false, true)],
                [choose(true, false), choose(true, true)],
            ],
        }
    }
    pub fn family(&self, heading: bool, chinese: bool) -> &str {
        &self.families[heading as usize][chinese as usize]
    }
}
