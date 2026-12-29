use gpui::{AssetSource, SharedString};
use std::borrow::Cow;

const APP_LOGO: &str = "branding/aurora-tex.svg";

// Compile the selected upstream SVGs into the binary on all platforms.
macro_rules! icons {
    ($($path:literal),* $(,)?) => {
        pub const ICONS: &[(&str,&[u8])] = &[
            (APP_LOGO, include_bytes!("../packaging/aurora-tex.svg")),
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
    "math/34",
    "math/35",
    "math/36",
    "math/37",
    "math/38",
    "math/39",
    "math/40",
    "math/41",
    "math/42",
    "math/43",
    "math/44",
    "math/45",
    "math/46",
    "math/47",
    "math/48",
    "math/49",
    "math/50",
    "math/51",
    "math/52",
    "math/53",
    "math/54",
    "math/55",
    "math/56",
    "math/57",
    "math/58",
    "math/59",
    "math/60",
    "math/61",
    "math/62",
    "math/63",
    "math/64",
    "math/65",
    "math/66",
    "math/67",
    "math/68",
    "math/69",
    "math/70",
    "math/71",
    "math/72",
    "math/73",
    "math/74",
    "math/75",
    "math/76",
    "math/77",
    "math/78",
    "math/79",
    "math/80",
    "math/81",
    "math/82",
    "math/83",
    "math/84",
    "math/85",
    "math/86",
    "math/87",
    "math/88",
    "math/89",
    "math/90",
    "math/91",
    "math/92",
    "math/93",
    "math/94",
    "math/95",
    "math/96",
    "math/97",
    "math/98",
    "math/99",
    "math/100",
    "math/101",
    "math/102",
    "math/103",
    "math/104",
    "math/105",
    "math/106",
    "math/107",
    "math/108",
    "math/109",
    "math/110",
    "math/111",
    "math/112",
    "math/113",
    "math/114",
    "math/115",
    "math/116",
    "math/117",
    "math/118",
    "math/119",
    "math/120",
    "math/121",
    "math/122",
    "math/123",
    "math/124",
    "math/125",
    "math/126",
    "math/127",
    "math/128",
    "math/129",
    "math/130",
    "math/131",
    "math/132",
    "math/133",
    "math/134",
    "math/135",
    "math/136",
    "math/137",
    "math/138",
    "math/139",
    "math/140",
    "math/141",
    "math/142",
    "math/143",
    "math/144",
    "math/145",
    "math/146",
    "math/147",
    "math/148",
    "math/149",
    "math/150",
    "math/151",
    "math/152",
    "math/153",
    "math/154",
    // Tabler Icons v3.63.0, outline set (MIT, assets/tabler/LICENSE).
    "tabler/alert-circle",
    "tabler/alert-triangle",
    "tabler/arrow-left",
    "tabler/arrow-right",
    "tabler/arrows-maximize",
    "tabler/arrows-minimize",
    "tabler/article",
    "tabler/blockquote",
    "tabler/bold",
    "tabler/book",
    "tabler/bulb",
    "tabler/check",
    "tabler/chevron-down",
    "tabler/chevron-left",
    "tabler/chevron-right",
    "tabler/chevron-up",
    "tabler/circle-check",
    "tabler/circle-x",
    "tabler/code",
    "tabler/copy",
    "tabler/device-desktop",
    "tabler/device-floppy",
    "tabler/external-link",
    "tabler/eye",
    "tabler/eye-off",
    "tabler/file",
    "tabler/file-code",
    "tabler/file-download",
    "tabler/file-pencil",
    "tabler/file-plus",
    "tabler/file-text",
    "tabler/file-type-pdf",
    "tabler/flask",
    "tabler/focus-2",
    "tabler/folder-open",
    "tabler/heart",
    "tabler/id",
    "tabler/indent-increase",
    "tabler/info-circle",
    "tabler/italic",
    "tabler/language",
    "tabler/layout-sidebar",
    "tabler/layout-sidebar-right",
    "tabler/letter-case",
    "tabler/link",
    "tabler/link-off",
    "tabler/list-numbers",
    "tabler/list-search",
    "tabler/list-tree",
    "tabler/loader-2",
    "tabler/math-function",
    "tabler/message-code",
    "tabler/minus",
    "tabler/moon",
    "tabler/package",
    "tabler/palette",
    "tabler/photo",
    "tabler/player-play",
    "tabler/plus",
    "tabler/presentation",
    "tabler/prompt",
    "tabler/refresh",
    "tabler/replace",
    "tabler/school",
    "tabler/search",
    "tabler/settings",
    "tabler/sparkles",
    "tabler/star",
    "tabler/star-off",
    "tabler/switch-horizontal",
    "tabler/table",
    "tabler/text-plus",
    "tabler/trash",
    "tabler/viewport-wide",
    "tabler/world",
    "tabler/x",
    "simple/markdown",
    "simple/typst",
    "simple/latex",
);

pub fn app_logo() -> gpui::ImageSource {
    // GPUI 0.2.2 converts SVG pixels to BGRA only in the resource loader.
    gpui::ImageSource::Resource(gpui::Resource::Embedded(APP_LOGO.into()))
}

pub struct Assets;
impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        // GPUI Component uses its own icon paths for find, replace and password fields.
        if let Some(name) = path
            .strip_prefix("icons/")
            .and_then(|s| s.strip_suffix(".svg"))
        {
            let name = match name {
                "case-sensitive" => "letter-case",
                "close" => "x",
                "panel-left" => "layout-sidebar",
                "panel-right" => "layout-sidebar-right",
                "triangle-alert" => "alert-triangle",
                "loader" | "loader-circle" => "loader-2",
                "info" => "info-circle",
                name => name,
            };
            if let Some((_, bytes)) = ICONS
                .iter()
                .find(|(p, _)| p.strip_prefix("tabler/") == Some(name))
            {
                return Ok(Some(Cow::Borrowed(bytes)));
            }
        }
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

#[gpui::test]
fn welcome_logo_matches_packaged_colors(cx: &mut gpui::TestAppContext) {
    use gpui::{Asset, ImageSource, ImgResourceLoader, Resource};
    let rendered = cx.update(|cx| match app_logo() {
        ImageSource::Image(image) => image.to_image_data(cx.svg_renderer()).unwrap(),
        ImageSource::Resource(Resource::Embedded(name)) => {
            // TestAppContext has no asset source. Check the bytes, then run the
            // same GPUI resource decoder with the on-disk copy.
            let path =
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("packaging/aurora-tex.svg");
            assert_eq!(
                Assets.load(&name).unwrap().unwrap().as_ref(),
                std::fs::read(&path).unwrap()
            );
            futures_lite::future::block_on(ImgResourceLoader::load(path.into(), cx)).unwrap()
        }
        _ => panic!("expected a bundled application icon"),
    });
    let width = rendered.size(0).width.0 as usize;
    let pixel = |x: usize, y: usize| {
        let i = ((y * width / 256) * width + x * width / 256) * 4;
        let bgra = &rendered.as_bytes(0).unwrap()[i..i + 4];
        [bgra[2], bgra[1], bgra[0], bgra[3]]
    };
    assert_eq!(pixel(193, 49), [0x7b, 0xee, 0xd7, 255], "mint star");
    let [red, green, blue, _] = pixel(40, 40);
    assert!(blue > green && green > red, "blue background");
}

#[test]
fn built_in_editor_controls_use_the_workspace_icon_theme() {
    for (widget, app) in [
        ("icons/case-sensitive.svg", "tabler/letter-case"),
        ("icons/replace.svg", "tabler/replace"),
        ("icons/close.svg", "tabler/x"),
        ("icons/eye.svg", "tabler/eye"),
        ("icons/chevron-left.svg", "tabler/chevron-left"),
        ("icons/circle-x.svg", "tabler/circle-x"),
    ] {
        let actual = Assets.load(widget).unwrap().unwrap();
        let expected = Assets.load(app).unwrap().unwrap();
        assert!(actual == expected, "{widget} should use {app}");
    }
}
