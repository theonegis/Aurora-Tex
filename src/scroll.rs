//! Per-document scroll mapping. The two panes share a piecewise linear curve.
//! Sample actual offsets after layout, including keyboard and scrollbar scrolling.
use super::*;

pub const GAP: f32 = 12.;
#[derive(Default)]
pub struct Linked {
    last: Option<Metrics>,
    anchors: Vec<crate::anchors::Anchor>,
    curve: Vec<(f32, f32)>,
    tops: Vec<f32>,
    pub go: Option<usize>,
}
impl Linked {
    pub fn last_reset(&mut self) {
        self.last = None;
    }
}
#[derive(PartialEq, Clone, Copy)]
struct Metrics {
    source: f32,
    paper: f32,
    source_max: f32,
    paper_max: f32,
    source_height: f32,
    paper_height: f32,
    width: f32,
}
fn map(points: &[(f32, f32)], value: f32, reverse: bool) -> f32 {
    let pair = |(x, y)| if reverse { (y, x) } else { (x, y) };
    let i = points.partition_point(|&v| pair(v).0 < value);
    if i == 0 {
        return 0.;
    }
    let (x, y) = pair(points[i - 1]);
    let Some(&(a, b)) = points.get(i) else {
        return y;
    };
    let (end, target) = pair((a, b));
    y + (target - y) * (value - x) / (end - x)
}
impl Document {
    pub fn set_pages(&mut self, out: &mut Output) {
        self.images = out
            .pages
            .drain(..)
            .map(|png| {
                let aspect = engine::aspect(&png);
                let image = Arc::new(Image::from_bytes(ImageFormat::Png, png));
                (image, aspect)
            })
            .collect();
        self.linked.anchors = std::mem::take(&mut out.anchors);
        self.linked.last_reset();
    }
    fn compute_curve(&mut self, m: Metrics, cx: &App) {
        let mut height = 0.;
        let tops = self
            .images
            .iter()
            .map(|(_, aspect)| {
                let top = height;
                height += m.width * aspect + GAP;
                top
            })
            .collect::<Vec<_>>();
        let mut offset = 0.;
        let rows = self
            .editor
            .read(cx)
            .logical_heights()
            .map(|h| {
                let y = offset;
                offset += h;
                y
            })
            .collect::<Vec<_>>();
        let mut points = vec![(0., 0.)];
        if !self.linked.anchors.is_empty() {
            let mut candidates = Vec::new();
            for a in &self.linked.anchors {
                if a.file.is_some() && a.file != self.path {
                    continue;
                }
                if let (Some(&row), Some(&top)) = (rows.get(a.line), tops.get(a.page)) {
                    // Align the reading line near the upper third of each pane.
                    let x = row - m.source_height * 0.3;
                    let y = top + a.y * m.width * self.images[a.page].1 - m.paper_height * 0.3;
                    if x > 0. && y > 0. && x < m.source_max && y < m.paper_max {
                        candidates.push((x, y));
                    }
                }
            }
            candidates.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
            for (x, y) in candidates {
                let &(prev_x, prev_y) = points.last().unwrap();
                if x > prev_x + 0.5 && y > prev_y + 0.5 {
                    points.push((x, y));
                }
            }
        }
        points.push((m.source_max, m.paper_max));
        self.linked.tops = tops;
        self.linked.curve = points;
    }
}
impl Workspace {
    pub fn page_width(&self, w: &Window) -> f32 {
        (self.preview_width(w) - 32.).max(80.) * self.zoom as f32 / 100.
    }
    pub fn scroll_probe(&self, width: f32, cx: &Context<Self>) -> impl IntoElement {
        let weak = cx.weak_entity();
        let id = self.id;
        canvas(
            |_, _, _| (),
            move |_, _, _, cx| {
                cx.defer(move |cx| {
                    let _ = weak.update(cx, |app, cx| {
                        if app.id == id
                            && !app.preferences
                            && app.panels[2]
                            && !app.images.is_empty()
                        {
                            app.sync_scroll(width, cx);
                        }
                    });
                });
            },
        )
        .absolute()
        .size(px(0.))
    }
    fn sync_scroll(&mut self, width: f32, cx: &mut Context<Self>) {
        let (source, source_max, source_height) = self.editor.read(cx).vertical_metrics();
        let handle = self.paper_scroll.clone();
        let mut m = Metrics {
            source,
            source_max,
            source_height,
            width,
            paper: -f32::from(handle.offset().y),
            paper_max: f32::from(handle.max_offset().height),
            paper_height: f32::from(handle.bounds().size.height),
        };
        if self.linked.last == Some(m) && self.linked.go.is_none() {
            return;
        }
        let last = self.linked.last;
        let resized = last.is_none_or(|old| {
            Metrics {
                source: m.source,
                paper: m.paper,
                ..old
            } != m
        });
        if resized {
            self.compute_curve(m, cx);
        }
        let go = self.linked.go.take();
        let both =
            self.settings.linked_scroll && self.panels[1] && m.source_max > 0. && m.paper_max > 0.;
        let from_paper = go.is_some() || !resized && last.is_some_and(|old| old.paper != m.paper);
        if let Some(page) = go {
            if let Some(&y) = self.linked.tops.get(page) {
                m.paper = y.min(m.paper_max);
            }
        } else if resized && !both {
            if let Some(old) = last.filter(|s| s.paper_max > 0.) {
                m.paper = old.paper / old.paper_max * m.paper_max;
            }
        }
        if both {
            if from_paper {
                let y = map(&self.linked.curve, m.paper, true);
                if (y - m.source).abs() > 0.1 {
                    self.editor.update(cx, |e, cx| e.scroll_vertical(y, cx));
                    m.source = self.editor.read(cx).vertical_metrics().0;
                }
            } else {
                m.paper = map(&self.linked.curve, m.source, false);
            }
        }
        if (f32::from(handle.offset().y) + m.paper).abs() > 0.1 {
            handle.set_offset(point(handle.offset().x, px(-m.paper)));
            cx.notify();
        } else {
            m.paper = -f32::from(handle.offset().y);
        }
        let page = self
            .linked
            .tops
            .partition_point(|&top| top <= m.paper + m.paper_height * 0.35)
            .saturating_sub(1);
        if page != self.page {
            self.page = page;
            cx.notify();
        }
        // Store both post-update offsets. A repaint caused by the follower is a no-op.
        self.linked.last = Some(m);
    }
}

#[cfg(test)]
mod tests {
    use crate::{Command, Format, Root, Workspace};
    use gpui::{point, px, AppContext, ScrollDelta, ScrollWheelEvent, TestAppContext};
    #[gpui::test]
    fn both_directions(cx: &mut TestAppContext) {
        check(cx, Format::Markdown);
    }
    #[gpui::test]
    fn typst_scroll(cx: &mut TestAppContext) {
        check(cx, Format::Typst);
    }
    #[gpui::test]
    #[ignore = "requires TeX and Poppler"]
    fn latex_scroll(cx: &mut TestAppContext) {
        check(cx, Format::Latex);
    }
    fn check(cx: &mut TestAppContext, format: Format) {
        cx.update(gpui_component::init);
        let mut view = None;
        let (_, cx) = cx.add_window_view(|w, cx| {
            let app = cx.new(|cx| Workspace::new(w, cx));
            view = Some(app.clone());
            Root::new(app, w, cx)
        });
        let view = view.unwrap();
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                let body = (0..150)
                    .map(|n| match format {
                        Format::Latex => format!("Paragraph {n}\n\n"),
                        Format::Typst => format!("== 第 {n} 段\n\n"),
                        Format::Markdown => format!("## 第 {n} 段\n\n"),
                    })
                    .collect::<String>();
                let text = if format == Format::Latex {
                    format!(
                        r"\documentclass{{article}}\begin{{document}}
{body}\end{{document}}"
                    )
                } else {
                    body
                };
                app.settings.linked_scroll = true;
                app.settings.typst_cli = None;
                app.settings.latex_auto = false;
                app.load(None, format, text, w, cx);
                if format == Format::Latex {
                    app.build(cx);
                }
            })
        });
        cx.run_until_parked();
        let paper = cx.debug_bounds("paper-scroll").unwrap().center();
        let source = cx.debug_bounds("source-pane").unwrap().center();
        let wheel = |position, y| ScrollWheelEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(0.), px(y))),
            ..Default::default()
        };
        cx.update(|_, cx| {
            let app = view.read(cx);
            assert!(app.images.len() > 2, "{}", app.status);
            assert!(
                app.linked.curve.len() > 10,
                "{} anchors and {} points",
                app.linked.anchors.len(),
                app.linked.curve.len()
            );
        });
        cx.simulate_event(wheel(paper, -950.));
        cx.update(|_, cx| {
            let app = view.read(cx);
            assert!(app.paper_scroll.offset().y < px(-900.));
            assert!(app.editor.read(cx).vertical_metrics().0 > 10.);
            assert_eq!(app.editor.read(cx).cursor(), 0);
            assert!(app.page > 0);
        });
        cx.simulate_event(wheel(source, -400.));
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                assert!(
                    app.paper_scroll.offset().y < px(-960.),
                    "{:?}",
                    app.paper_scroll.offset()
                );
                app.handle(Command::Zoom(20), w, cx);
            })
        });
        cx.run_until_parked();
        let mut before = px(0.);
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                before = app.paper_scroll.offset().y;
                app.load(None, Format::Latex, String::new(), w, cx);
            })
        });
        cx.run_until_parked();
        cx.update(|w, cx| view.update(cx, |app, cx| app.select_doc(1, w, cx)));
        cx.run_until_parked();
        cx.update(|_, cx| {
            assert!((f32::from(view.read(cx).paper_scroll.offset().y - before)).abs() < 1.)
        });
        cx.simulate_event(wheel(source, 90000.));
        cx.update(|_, cx| {
            let app = view.read(cx);
            assert_eq!(app.editor.read(cx).vertical_metrics().0, 0.);
            assert_eq!(app.paper_scroll.offset().y, px(0.));
            assert_eq!(app.page, 0);
        });
        // Layout changes must retain both directions of linked scrolling.
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                app.handle(Command::SwapPanes, w, cx);
                app.handle(Command::ResetZoom, w, cx);
            })
        });
        cx.run_until_parked();
        let grip = cx.debug_bounds("divider").unwrap().center();
        let dest = point(grip.x + px(40.), grip.y);
        cx.simulate_mouse_down(grip, gpui::MouseButton::Left, Default::default());
        cx.simulate_mouse_move(dest, gpui::MouseButton::Left, Default::default());
        cx.simulate_mouse_up(dest, gpui::MouseButton::Left, Default::default());
        let page_number = cx.debug_bounds("page-number").unwrap();
        cx.simulate_click(page_number.center(), Default::default());
        cx.simulate_input("2");
        cx.simulate_keystrokes("enter");
        cx.update(|_, cx| {
            let app = view.read(cx);
            assert_eq!(app.page, 1);
            assert!(app.editor.read(cx).vertical_metrics().0 > 10.);
        });
        let source = cx.debug_bounds("source-pane").unwrap().center();
        cx.simulate_event(wheel(source, 90000.));
        cx.update(|_, cx| assert_eq!(view.read(cx).paper_scroll.offset().y, px(0.)));
    }
}
