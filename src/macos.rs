use super::*;
use objc2::{sel, MainThreadMarker};
use objc2_app_kit::{NSApplication, NSEventModifierFlags as Flags, NSMenuItem};
use objc2_foundation::NSString;

actions!(aurora, [Quit, Hide, HideOthers, ShowAll]);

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
            ],
        },
        Menu {
            name: label("窗口", "Window").into(),
            items: vec![],
        },
    ]);

    let app = NSApplication::sharedApplication(mtm);
    let Some(bar) = app.mainMenu() else { return };
    for index in 0..2 {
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
    if let Some(menu) = bar.itemAtIndex(2).and_then(|i| i.submenu()) {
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
