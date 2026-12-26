use gpui::{AssetSource, SharedString};
use std::borrow::Cow;

pub struct Assets;
impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        let shape = match path {
            "markdown" => {
                r#"<rect x="1" y="4" width="22" height="16" rx="3"/><path d="M5 16V8l4 5 4-5v8m5-8v8m-2-2 2 2 2-2"/>"#
            }
            "typst" => r#"<path d="M4 8V4h16v4M12 4v13c0 5 7 3 7-1M7 9h10"/>"#,
            "latex" => {
                r#"<path d="M2 6V3h12v3M8 3v12M5 15h6m5-5H11v10h5m-5-5h4M17 6l6 10m0-10-6 10"/>"#
            }
            "formula" => r#"<path d="M19 7V4H5l8 8-8 8h14v-3"/>"#,
            "editor" => {
                r#"<rect x="2" y="4" width="20" height="16" rx="2"/><path d="M7 9h10M7 12h10M7 15h6"/>"#
            }
            "save" => {
                r#"<path d="M5 3h12l4 4v12a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2ZM8 3v6h8V3M7 21v-8h10v8"/>"#
            }
            "save-as" => {
                r#"<path d="M10 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h12l4 4v2M8 3v6h8V3M13 18l6-6 3 3-6 6-4 1Z"/>"#
            }
            "run" => {
                r#"<path d="M6 4a1 1 0 0 1 1.5-.86l13 8a1 1 0 0 1 0 1.72l-13 8A1 1 0 0 1 6 20Z"/>"#
            }
            "export" => {
                r#"<path d="M12 3v12m-5-5 5 5 5-5M4 15v4a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-4"/>"#
            }
            "clean" => r#"<path d="M3 6h18M9 6V3h6v3M5 6l1 15h12l1-15M10 10v7m4-7v7"/>"#,
            _ => return gpui_component_assets::Assets.load(path),
        };
        Ok(Some(Cow::Owned(format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">{shape}</svg>"#).into_bytes())))
    }
    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        gpui_component_assets::Assets.list(path)
    }
}
