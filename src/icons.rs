use gpui::{AssetSource, SharedString};
use std::borrow::Cow;

const APP_LOGO: &str = "branding/aurora-tex.svg";

// Map GPUI Component's icon paths to the same embedded SVGs used by the app.
macro_rules! icons {
    ($($path:literal $(=> $($alias:literal)|+)?),* $(,)?) => {
        pub const ICONS: &[(&str, &[u8])] = &[
            (APP_LOGO, include_bytes!("../packaging/aurora-tex.svg")),
            $(($path, include_bytes!(concat!("../assets/", $path, ".svg"))),)*
        ];
        const WIDGET_ICONS: &[(&str, &str)] = &[
            $(
                $( $((concat!("icons/", $alias, ".svg"), $path),)+ )?
            )*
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
    "tabler/alert-triangle" => "triangle-alert",
    "tabler/arrow-back-up" => "undo" | "undo-2",
    "tabler/arrow-down" => "arrow-down",
    "tabler/arrow-forward-up" => "redo" | "redo-2",
    "tabler/arrow-left" => "arrow-left",
    "tabler/arrow-right" => "arrow-right",
    "tabler/arrow-up" => "arrow-up",
    "tabler/arrows-diagonal" => "resize-corner",
    "tabler/arrows-maximize",
    "tabler/arrows-minimize",
    "tabler/article",
    "tabler/asterisk" => "asterisk",
    "tabler/backspace" => "delete",
    "tabler/bell" => "bell",
    "tabler/blockquote",
    "tabler/bold",
    "tabler/book" => "book-open",
    "tabler/brand-github" => "github",
    "tabler/buildings" => "building-2",
    "tabler/bulb",
    "tabler/calendar" => "calendar",
    "tabler/chart-pie" => "chart-pie",
    "tabler/check" => "check",
    "tabler/chevron-down" => "chevron-down",
    "tabler/chevron-left" => "chevron-left",
    "tabler/chevron-right" => "chevron-right",
    "tabler/chevron-up" => "chevron-up",
    "tabler/circle-check" => "circle-check",
    "tabler/circle-x" => "circle-x",
    "tabler/code",
    "tabler/copy" => "copy",
    "tabler/device-desktop",
    "tabler/device-floppy",
    "tabler/dots-vertical" => "ellipsis-vertical",
    "tabler/dots" => "ellipsis",
    "tabler/external-link" => "external-link",
    "tabler/eye-off" => "eye-off",
    "tabler/eye" => "eye",
    "tabler/file-code",
    "tabler/file-download",
    "tabler/file-pencil",
    "tabler/file-plus",
    "tabler/file-text",
    "tabler/file-type-pdf",
    "tabler/file" => "file",
    "tabler/flask",
    "tabler/focus-2",
    "tabler/folder-open" => "folder-open",
    "tabler/folder" => "folder" | "folder-closed",
    "tabler/frame" => "frame",
    "tabler/heart-off" => "heart-off",
    "tabler/heart" => "heart",
    "tabler/id",
    "tabler/inbox" => "inbox",
    "tabler/indent-increase",
    "tabler/info-circle" => "info",
    "tabler/italic",
    "tabler/language",
    "tabler/layout-bottombar-expand" => "panel-bottom-open",
    "tabler/layout-bottombar" => "panel-bottom",
    "tabler/layout-dashboard" => "layout-dashboard",
    "tabler/layout-sidebar-left-collapse" => "panel-left-close",
    "tabler/layout-sidebar-left-expand" => "panel-left-open",
    "tabler/layout-sidebar-right-collapse" => "panel-right-close",
    "tabler/layout-sidebar-right-expand" => "panel-right-open",
    "tabler/layout-sidebar-right" => "panel-right",
    "tabler/layout-sidebar" => "panel-left",
    "tabler/letter-case" => "a-large-small" | "case-sensitive",
    "tabler/link-off",
    "tabler/link",
    "tabler/list-numbers",
    "tabler/list-search",
    "tabler/list-tree",
    "tabler/loader-2" => "loader" | "loader-circle",
    "tabler/map" => "map",
    "tabler/markdown",
    "tabler/math-function",
    "tabler/maximize" => "maximize",
    "tabler/menu" => "menu",
    "tabler/message-code",
    "tabler/minimize" => "minimize",
    "tabler/minus" => "dash" | "minus",
    "tabler/moon" => "moon",
    "tabler/package",
    "tabler/palette" => "palette",
    "tabler/photo",
    "tabler/player-play",
    "tabler/plus" => "plus",
    "tabler/pointer" => "inspector",
    "tabler/presentation",
    "tabler/prompt",
    "tabler/refresh",
    "tabler/replace" => "replace",
    "tabler/robot" => "bot",
    "tabler/school",
    "tabler/search" => "search",
    "tabler/selector" => "chevrons-up-down",
    "tabler/settings-2" => "settings-2",
    "tabler/settings" => "settings",
    "tabler/sort-ascending" => "sort-ascending",
    "tabler/sort-descending" => "sort-descending",
    "tabler/sparkles",
    "tabler/stack-2" => "gallery-vertical-end",
    "tabler/star-off" => "star-off",
    "tabler/star" => "star",
    "tabler/sun" => "sun",
    "tabler/switch-horizontal",
    "tabler/table",
    "tabler/terminal-2" => "square-terminal",
    "tabler/text-plus",
    "tabler/thumb-down" => "thumbs-down",
    "tabler/thumb-up" => "thumbs-up",
    "tabler/trash",
    "tabler/user-circle" => "circle-user",
    "tabler/user" => "user",
    "tabler/viewport-wide",
    "tabler/world" => "globe",
    "tabler/x" => "close",
    // Original AuroraTex format marks on the same 24 px grid.
    "formats/latex",
    "formats/typst",
    // Original Windows window buttons from gpui-component-assets 0.5.1.
    "window-controls/windows/window-close" => "window-close",
    "window-controls/windows/window-maximize" => "window-maximize",
    "window-controls/windows/window-minimize" => "window-minimize",
    "window-controls/windows/window-restore" => "window-restore",
);

pub fn app_logo() -> gpui::ImageSource {
    // GPUI 0.2.2 converts SVG pixels to BGRA only in the resource loader.
    gpui::ImageSource::Resource(gpui::Resource::Embedded(APP_LOGO.into()))
}

pub struct Assets;
impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        let key = if path.starts_with("icons/") {
            let Some((_, key)) = WIDGET_ICONS.iter().find(|(alias, _)| *alias == path) else {
                return Ok(None);
            };
            *key
        } else {
            path
        };
        Ok(ICONS
            .iter()
            .find(|(name, _)| *name == key)
            .map(|(_, bytes)| Cow::Borrowed(*bytes)))
    }

    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(ICONS
            .iter()
            .map(|(name, _)| *name)
            .chain(WIDGET_ICONS.iter().map(|(alias, _)| *alias))
            .filter(|name| name.starts_with(path))
            .map(SharedString::from)
            .collect())
    }
}

#[test]
fn component_icons_resolve_without_a_fallback_bundle() {
    use std::collections::BTreeSet;

    let paths = Assets.list("icons/").unwrap();
    let unique: BTreeSet<_> = paths.iter().map(|path| path.as_ref()).collect();
    assert_eq!(unique.len(), paths.len());
    // GPUI Component declares these paths in its IconNamed implementation.
    let source = include_str!("../vendor/gpui-component/src/icon.rs");
    let names = regex::Regex::new(r#"Self::\w+\s*=>\s*"(icons/[^"]+\.svg)""#).unwrap();
    let expected: BTreeSet<_> = names
        .captures_iter(source)
        .map(|capture| capture.get(1).unwrap().as_str())
        .collect();
    assert_eq!(unique, expected);
    for &(alias, target) in WIDGET_ICONS {
        let prefix = if alias.starts_with("icons/window-") {
            "window-controls/windows/"
        } else {
            "tabler/"
        };
        assert!(target.starts_with(prefix), "{alias} -> {target}");
        assert!(Assets.load(alias).unwrap().is_some(), "{alias}");
    }
}

#[test]
fn format_marks_keep_their_colors_and_small_size_detail() {
    use crate::Format;
    use resvg::{tiny_skia, usvg};

    for (format, color) in [
        (Format::Markdown, 0x448ad2),
        (Format::Typst, 0x219b96),
        (Format::Latex, 0x9270d9),
    ] {
        let (key, ink) = format.badge_style();
        assert_eq!(ink, color);
        let svg = Assets.load(key).unwrap().unwrap();
        let tree = usvg::Tree::from_data(&svg, &usvg::Options::default()).unwrap();
        assert_eq!((tree.size().width(), tree.size().height()), (24., 24.));
        for size in [15, 17, 19, 21] {
            let mut pixmap = tiny_skia::Pixmap::new(size, size).unwrap();
            let scale = size as f32 / 24.;
            resvg::render(
                &tree,
                tiny_skia::Transform::from_scale(scale, scale),
                &mut pixmap.as_mut(),
            );
            let ink = pixmap.pixels().iter().filter(|p| p.alpha() >= 128).count();
            assert!(ink >= size as usize, "{key} too faint at {size}px");
        }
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
