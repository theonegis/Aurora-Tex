// Like BiliMusic, position AppKit controls in the coordinates of the view
// painting the header. The system title bar can have a different height.
use gpui::{Context, Window};
use objc2_app_kit::{NSView, NSWindowButton, NSWindowStyleMask};
use objc2_foundation::NSPoint;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

pub fn install<T: 'static>(window: &mut Window, cx: &mut Context<T>) {
    // AppKit may lay out the buttons again when the window becomes key,
    // resizes, or returns from fullscreen. Recheck after its layout pass.
    after_layout(window);
    cx.observe_window_bounds(window, |_, window, _| after_layout(window))
        .detach();
    cx.observe_window_activation(window, |_, window, _| after_layout(window))
        .detach();
}

fn after_layout(window: &Window) {
    window.on_next_frame(|window, _| {
        align(window);
        window.on_next_frame(|window, _| align(window));
    });
}

fn align(window: &Window) {
    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return;
    };
    let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
        return;
    };
    // SAFETY: GPUI owns this NSView for the borrowed handle's lifetime
    // and invokes frame callbacks on the AppKit main thread.
    let view = unsafe { handle.ns_view.cast::<NSView>().as_ref() };
    let Some(native) = view.window() else { return };
    if native.styleMask().contains(NSWindowStyleMask::FullScreen) {
        return;
    }

    let bounds = view.bounds();
    let half = f64::from(crate::caption::HEIGHT) / 2.;
    let center = bounds.origin.y
        + if view.isFlipped() {
            half
        } else {
            bounds.size.height - half
        };
    for (i, kind) in [
        NSWindowButton::CloseButton,
        NSWindowButton::MiniaturizeButton,
        NSWindowButton::ZoomButton,
    ]
    .into_iter()
    .enumerate()
    {
        let Some(button) = native.standardWindowButton(kind) else {
            continue;
        };
        // SAFETY: the window retains its standard controls throughout this
        // synchronous main-thread layout pass.
        let Some(parent) = (unsafe { button.superview() }) else {
            continue;
        };
        let target = NSPoint::new(bounds.origin.x + 12. + 23. * i as f64, center);
        let mut origin = parent.convertPoint_fromView(target, Some(view));
        let frame = button.frame();
        origin.y -= frame.size.height / 2.;
        if frame.origin != origin {
            button.setFrameOrigin(origin);
        }
    }
}
