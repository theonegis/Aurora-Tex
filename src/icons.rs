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
    "lucide/info",
    "lucide/heart",
    "lucide/arrow-square-out",
    "lucide/book-open",
    "lucide/graduation-cap",
    "lucide/presentation-chart",
    "lucide/identification-card",
    "lucide/article",
    "lucide/flask",
    "lucide/file",
    "lucide/translate",
    "lucide/lightbulb",
    "lucide/arrows-left-right",
    "lucide/file-text",
    "lucide/x",
    "lucide/equals",
    "lucide/link-simple-break",
    "lucide/link-simple",
    "lucide/arrows-clockwise",
    "lucide/warning-circle",
    "lucide/tree-structure",
    "lucide/arrows-in-simple",
    "lucide/arrows-out-simple",
    "simple/markdown",
    "simple/typst",
    "simple/latex",
    "lucide/file-plus",
    "lucide/folder-open",
    "lucide/floppy-disk",
    "lucide/floppy-disk-back",
    "lucide/sigma",
    "lucide/magnifying-glass",
    "lucide/sidebar",
    "lucide/note-pencil",
    "lucide/file-pdf",
    "lucide/trash",
    "lucide/circle-notch",
    "lucide/play",
    "lucide/file-arrow-down",
    "lucide/gear-six",
    "lucide/palette",
    "lucide/text-aa",
    "lucide/package",
    "lucide/monitor",
    "lucide/copy",
    "lucide/check",
    "lucide/caret-down",
    "lucide/caret-up",
    "lucide/minus",
    "lucide/plus",
    "lucide/caret-left",
    "lucide/caret-right",
    "lucide/arrow-left",
    "lucide/check-circle",
    "lucide/globe",
    "lucide/text-indent",
    "lucide/add-square",
    "lucide/command",
    "lucide/gallery",
    "lucide/grid",
    "lucide/code",
    "lucide/quote",
    "lucide/text-bold",
    "lucide/text-italic",
    "lucide/moon",
    "lucide/fit-width"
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
