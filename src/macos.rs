use super::*;
use objc2::{sel, MainThreadMarker};
use objc2_app_kit::{NSApplication, NSEventModifierFlags as Flags, NSMenuItem};
use objc2_foundation::NSString;

actions!(aurora, [Quit, Hide, HideOthers, ShowAll]);

pub fn drag_window() {
    let mtm = MainThreadMarker::new().expect("AppKit requires the main thread");
    if let Some(event) = NSApplication::sharedApplication(mtm).currentEvent() {
        if let Some(window) = event.window(mtm) {
            window.performWindowDragWithEvent(&event);
        }
    }
}

pub fn register_actions(window: AnyWindowHandle, view: WeakEntity<Workspace>, cx: &mut App) {
    cx.on_action(move |_: &Quit, cx| {
        let view = view.clone();
        // During action dispatch GPUI may have borrowed the active window.
        cx.defer(move |cx| {
            if let Err(error) = window.update(cx, |_, w, cx| {
                // remove_window bypasses on_window_should_close.
                if view.upgrade().is_none_or(|v| v.read(cx).confirm_exit(cx)) {
                    w.remove_window();
                } else {
                    w.activate_window();
                }
            }) {
                eprintln!("AuroraTex: {error}");
            }
        });
    });
    cx.on_action(|_: &Hide, cx| cx.hide());
    cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
    cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
}

pub fn menus(english: bool, cx: &App) {
    let label = |zh: &'static str, en: &'static str| if english { en } else { zh };
    let mtm = MainThreadMarker::new().expect("AppKit requires the main thread");
    NSMenuItem::setUsesUserKeyEquivalents(true, mtm);
    let cmd = Flags::Command;
    let mut keys = Vec::new();
    let mut shortcut = |title: &'static str, key, modifiers, action: Box<dyn Action>| {
        keys.push((title, key, modifiers));
        MenuItem::Action {
            name: title.into(),
            action,
            os_action: None,
        }
    };
    cx.set_menus(vec![
        Menu {
            name: "AuroraTex".into(),
            items: vec![
                shortcut(label("设置…", "Settings…"), ",", cmd, Box::new(Preferences)),
                MenuItem::Separator,
                shortcut(
                    label("隐藏 AuroraTex", "Hide AuroraTex"),
                    "h",
                    cmd,
                    Box::new(Hide),
                ),
                shortcut(
                    label("隐藏其他", "Hide Others"),
                    "h",
                    cmd | Flags::Option,
                    Box::new(HideOthers),
                ),
                MenuItem::action(label("全部显示", "Show All"), ShowAll),
                MenuItem::Separator,
                shortcut(
                    label("退出 AuroraTex", "Quit AuroraTex"),
                    "q",
                    cmd,
                    Box::new(Quit),
                ),
            ],
        },
        Menu {
            name: label("文件", "File").into(),
            items: vec![
                shortcut(label("新建", "New"), "n", cmd, Box::new(NewDocument)),
                shortcut(label("打开…", "Open…"), "o", cmd, Box::new(Open)),
                shortcut(
                    label("关闭标签页", "Close Tab"),
                    "w",
                    cmd,
                    Box::new(CloseDocument),
                ),
                MenuItem::Separator,
                shortcut(label("保存", "Save"), "s", cmd, Box::new(Save)),
                shortcut(
                    label("另存为…", "Save As…"),
                    "s",
                    cmd | Flags::Shift,
                    Box::new(SaveAs),
                ),
                MenuItem::Separator,
                shortcut(
                    label("导出 PDF…", "Export PDF…"),
                    "e",
                    cmd | Flags::Shift,
                    Box::new(ExportPdf),
                ),
                MenuItem::action(
                    label("系统阅读器打开 PDF", "Open PDF Externally"),
                    OpenExternalPdfAction,
                ),
            ],
        },
        Menu {
            name: label("编辑", "Edit").into(),
            items: vec![
                shortcut(
                    label("命令面板…", "Command Palette…"),
                    "k",
                    cmd,
                    Box::new(CommandPalette),
                ),
                MenuItem::Separator,
                shortcut(
                    label("项目搜索…", "Project Search…"),
                    "f",
                    cmd | Flags::Shift,
                    Box::new(ProjectFind),
                ),
                shortcut(
                    label("转到行…", "Go to Line…"),
                    "l",
                    cmd,
                    Box::new(GoToLine),
                ),
                MenuItem::Separator,
                shortcut(
                    label("切换注释", "Toggle Comment"),
                    "/",
                    cmd,
                    Box::new(ToggleComment),
                ),
            ],
        },
        Menu {
            name: label("格式", "Format").into(),
            items: vec![
                shortcut(label("加粗", "Bold"), "b", cmd, Box::new(ToggleBold)),
                shortcut(label("斜体", "Italic"), "i", cmd, Box::new(ToggleItalic)),
                MenuItem::action(label("行内代码", "Inline Code"), ToggleCode),
                MenuItem::Separator,
                MenuItem::action(label("插入与表格…", "Insert & Table…"), InsertMenuAction),
                MenuItem::action(label("插入图片…", "Insert Image…"), InsertImageAction),
            ],
        },
        Menu {
            name: label("视图", "View").into(),
            items: vec![
                MenuItem::action(label("切换侧栏", "Toggle Sidebar"), ToggleSidebarAction),
                MenuItem::action(label("切换预览", "Toggle Preview"), TogglePreviewAction),
                MenuItem::action(label("交换编辑与预览", "Swap Panes"), SwapPanesAction),
                MenuItem::action(label("专注写作 (F8)", "Focus Mode (F8)"), FocusWriting),
                MenuItem::Separator,
                shortcut(label("放大", "Zoom In"), "=", cmd, Box::new(ZoomIn)),
                shortcut(label("缩小", "Zoom Out"), "-", cmd, Box::new(ZoomOut)),
                shortcut(
                    label("恢复 100%", "Actual Size"),
                    "0",
                    cmd,
                    Box::new(ResetZoomAction),
                ),
                MenuItem::action(label("适配整页 / 宽度", "Fit Page / Width"), FitPageAction),
                MenuItem::action(
                    label("深色护眼纸张", "Paper Dimming (Dark)"),
                    ToggleEyeCareAction,
                ),
            ],
        },
        Menu {
            name: label("排版", "Typeset").into(),
            items: vec![
                shortcut(label("立即编译", "Build"), "\r", cmd, Box::new(Build)),
                shortcut(
                    label("定位到 PDF", "Reveal in PDF"),
                    "j",
                    cmd | Flags::Shift,
                    Box::new(RevealPdf),
                ),
            ],
        },
        Menu {
            name: label("窗口", "Window").into(),
            items: vec![],
        },
    ]);

    let app = NSApplication::sharedApplication(mtm);
    let Some(bar) = app.mainMenu() else { return };
    for index in 0..6 {
        let Some(menu) = bar.itemAtIndex(index).and_then(|i| i.submenu()) else {
            continue;
        };
        for &(title, key, modifiers) in &keys {
            if let Some(item) = menu.itemWithTitle(&NSString::from_str(title)) {
                item.setKeyEquivalent(&NSString::from_str(key));
                item.setKeyEquivalentModifierMask(modifiers);
            }
        }
    }
    if let Some(menu) = bar.itemAtIndex(6).and_then(|i| i.submenu()) {
        for (title, action, key, modifiers) in [
            (
                label("关闭窗口", "Close Window"),
                sel!(performClose:),
                "w",
                cmd | Flags::Shift,
            ),
            (
                label("最小化", "Minimize"),
                sel!(performMiniaturize:),
                "m",
                cmd,
            ),
            (
                label("缩放", "Zoom"),
                sel!(performZoom:),
                "",
                Flags::empty(),
            ),
            (
                label("切换全屏", "Toggle Full Screen"),
                sel!(toggleFullScreen:),
                "f",
                cmd | Flags::Control,
            ),
        ] {
            // SAFETY: each selector is a one-argument AppKit responder action.
            let item = unsafe {
                menu.addItemWithTitle_action_keyEquivalent(
                    &NSString::from_str(title),
                    Some(action),
                    &NSString::from_str(key),
                )
            };
            item.setKeyEquivalentModifierMask(modifiers);
        }
        app.setWindowsMenu(Some(&menu));
    }
}

#[cfg(test)]
mod tests {
    use super::{register_actions, Quit};
    use crate::{Command, Root, Workspace};
    use gpui::{AppContext, TestAppContext};

    #[gpui::test]
    fn quit_from_settings_removes_main_window(cx: &mut TestAppContext) {
        cx.update(gpui_component::init);
        let (_, cx) = cx.add_window_view(|w, cx| {
            let app = cx.new(|cx| Workspace::new(w, cx));
            register_actions(w.window_handle(), app.downgrade(), cx);
            app.update(cx, |app, cx| app.handle(Command::Preferences, w, cx));
            Root::new(app, w, cx)
        });
        cx.run_until_parked();
        cx.cx.update(|cx| {
            assert_eq!(cx.windows().len(), 1);
            cx.dispatch_action(&Quit);
        });
        cx.run_until_parked();
        cx.cx.update(|cx| assert!(cx.windows().is_empty()));
    }
}
