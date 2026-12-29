//! Per-document scroll mapping. The two panes share a piecewise linear curve.
//! Sample actual offsets after layout, including keyboard and scrollbar scrolling.
use super::*;
use crate::anchors::Anchor;

pub const GAP: f32 = 12.;
#[derive(Default)]
pub struct Linked {
    last: Option<Metrics>,
    anchors: Arc<[Anchor]>,
    target: Option<Anchor>,
    pub marker: Option<Anchor>,
    flash: Option<Task<()>>,
    curve: Vec<(f32, f32)>,
    tops: Vec<f32>,
    pub go: Option<usize>,
}
impl Linked {
    pub fn can_reveal(&self, path: Option<&Path>) -> bool {
        self.anchors
            .iter()
            .any(|a| a.file.is_none() || a.file.as_deref() == path)
    }
    pub fn set_anchors(&mut self, anchors: Vec<Anchor>) {
        self.anchors = anchors.into();
        self.marker = None;
        self.target = None;
        self.last_reset();
    }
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
        self.linked.set_anchors(std::mem::take(&mut out.anchors));
    }
    fn anchor_y(&self, a: &Anchor, width: f32) -> f32 {
        self.images
            .get(a.page)
            .map_or(0., |(_, aspect)| a.y * width * aspect)
    }
    pub fn has_locations(&self) -> bool {
        self.format == Format::Markdown || self.preview.is_some()
    }
    fn compute_curve(&mut self, m: Metrics, cx: &App) {
        let mut height = 0.;
        let tops = if self.format == Format::Markdown {
            let origin = self.paper_scroll.bounds().top();
            (0..self.linked.anchors.len())
                .map_while(|i| {
                    self.paper_scroll
                        .bounds_for_item(i)
                        .map(|b| f32::from(b.top() - origin))
                })
                .collect()
        } else {
            self.images
                .iter()
                .map(|(_, aspect)| {
                    let top = height;
                    height += m.width * aspect + GAP;
                    top
                })
                .collect::<Vec<_>>()
        };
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
            let mut prev = None;
            for a in self.linked.anchors.iter() {
                if prev == Some((a.line, a.page, a.y)) {
                    continue;
                }
                if a.file.is_some() && a.file != self.path {
                    continue;
                }
                prev = Some((a.line, a.page, a.y));
                if let (Some(&row), Some(&top)) = (rows.get(a.line), tops.get(a.page)) {
                    // Align the reading line near the upper third of each pane.
                    let x = row - m.source_height * 0.3;
                    let y = top + self.anchor_y(a, m.width) - m.paper_height * 0.3;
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
    fn highlight_pdf(&mut self, a: Anchor, cx: &mut Context<Self>) {
        let id = self.id;
        self.linked.marker = Some(a);
        self.linked.flash = Some(cx.spawn(async move |app, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(1500))
                .await;
            let _ = app.update(cx, |app, cx| {
                app.for_document(id, |app, _| app.linked.marker = None);
                cx.notify();
            });
        }));
        cx.notify();
    }
    pub fn reveal_pdf(&mut self, cx: &mut Context<Self>) -> anyhow::Result<()> {
        let pos = self.editor.read(cx).cursor_position();
        let a = self
            .linked
            .anchors
            .iter()
            .filter(|a| a.file.is_none() || a.file == self.path)
            .min_by_key(|a| {
                (
                    a.line.abs_diff(pos.line as usize),
                    a.column.abs_diff(pos.character as usize),
                )
            })
            .filter(|_| self.has_locations())
            .cloned()
            .ok_or_else(|| anyhow::anyhow!("{}", self.tr("当前预览没有可用的源码位置")))?;
        self.nav.restore = None;
        self.assistant.open = false;
        self.panels[2] = true;
        self.linked.go = None;
        self.linked.target = Some(a.clone());
        self.highlight_pdf(a, cx);
        Ok(())
    }
    pub fn jump_source(
        &mut self,
        page: usize,
        position: Point<Pixels>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> anyhow::Result<()> {
        let Some(bounds) = self.paper_scroll.bounds_for_item(page) else {
            return Ok(());
        };
        let p = position - bounds.origin - self.paper_scroll.offset();
        let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
        let score = |a: &Anchor| {
            let dy = (a.y * height - f32::from(p.y) - width * 0.005).abs();
            let dx = (a.x * width - f32::from(p.x)).abs();
            // Choose the closest baseline first, then the closest glyph on it.
            (dy * 3. + dx.min(width * 0.035)) + dx * 0.005
        };
        let a = self
            .linked
            .anchors
            .iter()
            .filter(|a| a.page == page)
            .min_by(|a, b| score(a).total_cmp(&score(b)))
            .filter(|_| self.has_locations())
            .cloned()
            .ok_or_else(|| anyhow::anyhow!("{}", self.tr("当前预览没有可用的源码位置")))?;
        let before = self.location(cx);
        if let Some(path) = a.file.as_ref().filter(|p| Some(*p) != self.path.as_ref()) {
            let path = path.canonicalize()?;
            let main = self
                .project
                .target(self.path.as_deref())
                .ok_or_else(|| anyhow::anyhow!("Missing main file"))?
                .to_owned();
            anyhow::ensure!(
                main.parent().is_some_and(|root| path.starts_with(root))
                    && Format::detect(&path) == Some(Format::Latex),
                "{}",
                self.tr("请选择项目中的文件")
            );
            let shared = self.project.master.as_ref() == Some(&main);
            let (preview, images, anchors, zoom) = (
                self.preview.clone(),
                self.images.clone(),
                self.linked.anchors.clone(),
                self.zoom,
            );
            self.open(path, w, cx)?;
            if shared {
                self.images = images;
                self.preview = preview;
                self.linked.anchors = anchors;
                self.linked.last_reset();
                self.zoom = zoom;
                self.linked.target = Some(a.clone());
            }
        }
        self.nav.restore = None;
        self.panels[1] = true;
        self.editor.update(cx, |e, cx| {
            e.set_cursor_position(
                gpui_component::input::Position::new(a.line as u32, a.column as u32),
                w,
                cx,
            )
        });
        self.remember(before, cx);
        self.status = format!("已定位到第 {} 行", a.line + 1);
        if self.has_locations() {
            self.highlight_pdf(a, cx);
        }
        Ok(())
    }
    pub fn page_width(&self, w: &Window) -> f32 {
        let logical = (self.preview_width(w) - 32.).max(80.) * self.zoom as f32 / 100.;
        (logical * w.scale_factor()).round() / w.scale_factor()
    }
    pub fn scroll_probe(&self, width: f32, cx: &Context<Self>) -> impl IntoElement {
        let weak = cx.weak_entity();
        let id = self.id;
        canvas(
            |_, _, _| (),
            move |_, _, w, cx| {
                let pixels = (width * w.scale_factor()).round() as u32;
                cx.defer(move |cx| {
                    let _ = weak.update(cx, |app, cx| {
                        if app.active.as_ref().is_none_or(|doc| doc.id != id)
                            || app.preferences
                            || !app.panels[2]
                        {
                            return;
                        }
                        if app.format == Format::Markdown || !app.images.is_empty() {
                            app.sync_scroll(width, cx);
                        }
                        let Some(doc) = &app.active else { return };
                        let top = -f32::from(doc.paper_scroll.offset().y);
                        let bottom = top + f32::from(doc.paper_scroll.bounds().size.height);
                        let starts = &doc.linked.tops;
                        let first = starts.partition_point(|&y| y <= top).saturating_sub(1);
                        let end = starts
                            .partition_point(|&y| y < bottom)
                            .min(doc.images.len());
                        app.detail.refresh(doc, pixels, first..end, cx);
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
        if self.linked.last == Some(m) && self.linked.go.is_none() && self.linked.target.is_none() {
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
        if let Some(a) = self.linked.target.take() {
            if let Some(top) = self.linked.tops.get(a.page) {
                m.paper =
                    (top + self.anchor_y(&a, width) - m.paper_height * 0.3).clamp(0., m.paper_max);
                let x = (a.x * width + 16. - f32::from(handle.bounds().size.width) * 0.5)
                    .clamp(0., f32::from(handle.max_offset().width));
                handle.set_offset(point(px(-x), handle.offset().y));
                cx.notify();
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
        if self.format != Format::Markdown && page != self.page {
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
            if format == Format::Markdown {
                assert!(app.images.is_empty());
                assert_eq!(app.linked.anchors.len(), 150);
            } else {
                assert!(app.images.len() > 2, "{}", app.status);
            }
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
            if format != Format::Markdown {
                assert!(app.page > 0);
            }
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
        if format != Format::Markdown {
            let page_number = cx.debug_bounds("page-number").unwrap();
            cx.simulate_click(page_number.center(), Default::default());
            cx.simulate_input("2");
            cx.simulate_keystrokes("enter");
            cx.update(|_, cx| {
                let app = view.read(cx);
                assert_eq!(app.page, 1);
                assert!(app.editor.read(cx).vertical_metrics().0 > 10.);
            });
        } else {
            cx.update(|_, cx| assert_eq!(view.read(cx).page, 0));
        }
        let source = cx.debug_bounds("source-pane").unwrap().center();
        cx.simulate_event(wheel(source, 90000.));
        cx.update(|_, cx| assert_eq!(view.read(cx).paper_scroll.offset().y, px(0.)));

        // Reveal a later page with linking off, then double click after scrolling.
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                app.settings.linked_scroll = false;
                app.jump(140, w, cx);
                app.reveal_pdf(cx).unwrap();
                assert!(app.linked.marker.as_ref().unwrap().line.abs_diff(140) <= 2);
            })
        });
        cx.run_until_parked();
        let mut position = paper;
        let mut expected = 0;
        cx.update(|_, cx| {
            let app = view.read(cx);
            assert!(app.paper_scroll.offset().y < px(-50.));
            let marker = app.linked.marker.as_ref().unwrap();
            if format == Format::Markdown {
                let block = marker.page + 1;
                let bounds = app.paper_scroll.bounds_for_item(block).unwrap();
                expected = app.linked.anchors[block].line;
                position = bounds.center() + app.paper_scroll.offset();
                assert!(app.paper_scroll.bounds().contains(&position));
                return;
            }
            let bounds = app.paper_scroll.bounds_for_item(marker.page).unwrap();
            let anchor = app
                .linked
                .anchors
                .iter()
                .find(|a| {
                    a.page == marker.page
                        && a.line > marker.line + 1
                        && a.line < marker.line + 14
                        && a.y > marker.y
                        && a.y < marker.y + 0.13
                        && a.x > 0.05
                        && a.x < 0.9
                        && (format != Format::Typst || a.column > 1)
                })
                .expect("a visible second line");
            expected = anchor.line;
            position = bounds.origin
                + app.paper_scroll.offset()
                + point(
                    bounds.size.width * anchor.x,
                    bounds.size.height * anchor.y - bounds.size.width * 0.005,
                );
            assert!(
                app.paper_scroll.bounds().contains(&position),
                "{position:?} {bounds:?} {marker:?} {anchor:?}"
            );
        });
        cx.simulate_event(gpui::MouseDownEvent {
            position,
            button: gpui::MouseButton::Left,
            click_count: 2,
            modifiers: Default::default(),
            first_mouse: false,
        });
        cx.simulate_event(gpui::MouseUpEvent {
            position,
            button: gpui::MouseButton::Left,
            click_count: 2,
            modifiers: Default::default(),
        });
        cx.run_until_parked();
        cx.update(|_, cx| {
            let app = view.read(cx);
            let pos = app.editor.read(cx).cursor_position();
            assert_eq!(pos.line as usize, expected, "{}", app.status);
            if format == Format::Typst {
                assert!(pos.character > 1);
            }
        });
    }

    #[gpui::test]
    #[ignore = "requires TeX and Poppler"]
    fn synctex_chapter_navigation(cx: &mut TestAppContext) {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let main = root.join("main.tex");
        let sub = root.join("section.tex");
        std::fs::write(
            &main,
            "\\documentclass{article}\n\\begin{document}\n\\input{section}\n\\end{document}",
        )
        .unwrap();
        std::fs::write(&sub, "% test\nResearch results.\n\n").unwrap();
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
                app.settings.latex_auto = false;
                app.project = crate::project::Project::scan(root).unwrap();
                app.project.master = Some(main.clone());
                app.open(main, w, cx).unwrap();
                app.build(cx);
            })
        });
        cx.run_until_parked();
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                let a = app
                    .linked
                    .anchors
                    .iter()
                    .find(|a| a.file.as_ref() == Some(&sub))
                    .expect("chapter anchor");
                let bounds = app.paper_scroll.bounds_for_item(a.page).unwrap();
                let pos = bounds.origin + point(bounds.size.width * a.x, bounds.size.height * a.y);
                let line = a.line;
                app.jump_source(a.page, pos, w, cx).unwrap();
                assert_eq!(app.path.as_ref(), Some(&sub));
                assert_eq!(app.editor.read(cx).cursor_position().line as usize, line);
                app.reveal_pdf(cx).unwrap();
                assert_eq!(
                    app.linked.marker.as_ref().unwrap().file.as_ref(),
                    Some(&sub)
                );
            })
        });
    }
}
