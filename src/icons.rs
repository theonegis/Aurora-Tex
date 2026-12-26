use gpui::{AssetSource, SharedString};
use std::borrow::Cow;

// Compile the selected upstream SVGs into the binary on all platforms.
macro_rules! icons {
    ($($path:literal),* $(,)?) => {
        pub const ICONS: &[(&str,&[u8])] = &[
            $(($path,include_bytes!(concat!("../assets/",$path,".svg"))),)*
        ];
    }
}
icons!(
    // Colloid GTK symbolic masks from AuroraPDF.
    "window-controls/window-minimize",
    "window-controls/window-maximize",
    "window-controls/window-restore",
    "window-controls/window-close",
    "math/0",
    "math/1",
    "math/2",
    "math/3",
    "math/4",
    "math/5",
    "math/6",
    "math/7",
    "math/8",
    "math/9",
    "math/10",
    "math/11",
    "math/12",
    "math/13",
    "math/14",
    "math/15",
    "math/16",
    "math/17",
    "math/18",
    "math/19",
    "math/20",
    "math/21",
    "math/22",
    "math/23",
    "math/24",
    "math/25",
    "math/26",
    "math/27",
    "math/28",
    "math/29",
    "math/30",
    "math/31",
    "math/32",
    "math/33",
    "phosphor-regular/info",
    "phosphor-regular/heart",
    "phosphor-regular/arrow-square-out",
    "phosphor-regular/book-open",
    "phosphor-regular/graduation-cap",
    "phosphor-regular/presentation-chart",
    "phosphor-regular/identification-card",
    "phosphor-regular/article",
    "phosphor-regular/flask",
    "phosphor-regular/file",
    "phosphor-regular/translate",
    "phosphor-regular/lightbulb",
    "phosphor-regular/arrows-left-right",
    "phosphor-regular/file-text",
    "phosphor-regular/x",
    "phosphor-regular/equals",
    "phosphor-regular/link-simple-break",
    "phosphor-regular/link-simple",
    "phosphor-regular/arrows-clockwise",
    "phosphor-regular/warning-circle",
    "phosphor-regular/tree-structure",
    "phosphor-regular/arrows-in-simple",
    "phosphor-regular/arrows-out-simple",
    "simple/markdown",
    "simple/typst",
    "simple/latex",
    "phosphor-regular/file-plus",
    "phosphor-regular/folder-open",
    "phosphor-regular/floppy-disk",
    "phosphor-regular/floppy-disk-back",
    "phosphor-regular/sigma",
    "phosphor-regular/magnifying-glass",
    "phosphor-regular/sidebar",
    "phosphor-regular/note-pencil",
    "phosphor-regular/file-pdf",
    "phosphor-regular/trash",
    "phosphor-regular/circle-notch",
    "phosphor-regular/play",
    "phosphor-regular/file-arrow-down",
    "phosphor-regular/gear-six",
    "phosphor-regular/palette",
    "phosphor-regular/text-aa",
    "phosphor-regular/package",
    "phosphor-regular/monitor",
    "phosphor-regular/copy",
    "phosphor-regular/check",
    "phosphor-regular/caret-down",
    "phosphor-regular/caret-up",
    "phosphor-regular/minus",
    "phosphor-regular/plus",
    "phosphor-regular/caret-left",
    "phosphor-regular/caret-right",
    "phosphor-regular/arrow-left",
    "phosphor-regular/check-circle",
    "phosphor-regular/globe",
    "phosphor-regular/text-indent"
);

pub struct Assets;
impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        if let Some((_, bytes)) = ICONS.iter().find(|(name, _)| *name == path) {
            return Ok(Some(Cow::Borrowed(bytes)));
        }
        gpui_component_assets::Assets.load(path)
    }
    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        let mut items = gpui_component_assets::Assets.list(path)?;
        items.extend(
            ICONS
                .iter()
                .filter(|(key, _)| key.starts_with(path))
                .map(|(key, _)| SharedString::from(*key)),
        );
        Ok(items)
    }
}
