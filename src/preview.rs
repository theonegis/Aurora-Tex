//! Keep the fast first-pass images for scrolling. Once the viewport settles,
//! redraw just its pages from the original layout or PDF, at device resolution.
use super::*;
use std::{collections::HashMap, ops::Range, process::Command, sync::Weak};

pub fn render_typst(page: &typst_layout::Page, scale: f64) -> anyhow::Result<Vec<u8>> {
    let options = typst_render::RenderOptions {
        pixel_per_pt: scale.into(),
        ..Default::default()
    };
    Ok(typst_render::render(page, &options).encode_png()?)
}

fn render_page(out: &Output, index: usize, width: u32) -> anyhow::Result<Vec<u8>> {
    if let Some(layout) = &out.layout {
        let page = &layout.pages()[index];
        return render_typst(page, width as f64 / page.frame.size().x.to_pt());
    }
    let renderer = engine::find("pdftocairo")
        .or_else(|| engine::find("pdftoppm"))
        .ok_or_else(|| anyhow::anyhow!("Poppler unavailable"))?;
    // Never read a live build directory: a newer compile may already be writing there.
    let temp = tempfile::tempdir()?;
    let file = temp.path().join("preview.pdf");
    fs::write(&file, &out.pdf)?;
    let page = (index + 1).to_string();
    let status = Command::new(renderer)
        .args([
            "-png",
            "-singlefile",
            "-f",
            &page,
            "-l",
            &page,
            "-scale-to-x",
            &width.to_string(),
            "-scale-to-y",
            "-1",
        ])
        .arg(file)
        .arg(temp.path().join("page"))
        .status()?;
    anyhow::ensure!(status.success(), "Preview failed: {status}");
    Ok(fs::read(temp.path().join("page.png"))?)
}

// Limit the decoded texture size for very large screens and unusually tall pages.
fn raster_width(pixels: u32, aspect: f32) -> u32 {
    let aspect = aspect.max(0.01);
    pixels
        .min(4096)
        .min((6144. / aspect) as u32)
        .min((12_000_000. / aspect).sqrt() as u32)
}

#[derive(Default)]
pub struct Detail {
    source: Weak<Output>,
    pixels: u32,
    visible: Range<usize>,
    images: HashMap<usize, Arc<RenderImage>>,
    task: Option<Task<()>>,
}

impl Detail {
    pub fn clear(&mut self, cx: &mut Context<Workspace>) {
        for (_, image) in self.images.drain() {
            cx.drop_image(image, None);
        }
        *self = Self::default();
    }

    fn matches(&self, out: Option<&Arc<Output>>) -> bool {
        out.is_some_and(|out| self.source.as_ptr() == Arc::as_ptr(out))
    }

    pub fn image(
        &self,
        out: Option<&Arc<Output>>,
        index: usize,
        fallback: &Arc<Image>,
    ) -> ImageSource {
        if self.matches(out) {
            if let Some(image) = self.images.get(&index) {
                return ImageSource::Render(image.clone());
            }
        }
        ImageSource::Image(fallback.clone())
    }

    pub fn refresh(
        &mut self,
        doc: &Document,
        pixels: u32,
        visible: Range<usize>,
        cx: &mut Context<Workspace>,
    ) {
        let same = self.matches(doc.preview.as_ref()) && pixels == self.pixels;
        if same && visible == self.visible {
            return;
        }
        self.task = None;
        self.images.retain(|index, image| {
            let keep = same && visible.contains(index);
            if !keep {
                cx.drop_image(image.clone(), None);
            }
            keep
        });
        let Some(out) = &doc.preview else { return };
        self.source = Arc::downgrade(out);
        self.pixels = pixels;
        self.visible = visible.clone();
        let jobs: Vec<_> = visible
            .filter_map(|i| {
                let (base, aspect) = &doc.images[i];
                let width = raster_width(pixels, *aspect);
                let base_width = u32::from_be_bytes(base.bytes.get(16..20)?.try_into().ok()?);
                (width > 0 && base_width != width && !self.images.contains_key(&i))
                    .then_some((i, width))
            })
            .collect();
        if jobs.is_empty() {
            return;
        }
        let source = out.clone();
        let renderer = cx.svg_renderer();
        self.task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(100))
                .await;
            for (index, width) in jobs {
                let out = source.clone();
                let renderer = renderer.clone();
                let image = cx
                    .background_executor()
                    .spawn(async move {
                        let png = render_page(&out, index, width).ok()?;
                        Image::from_bytes(ImageFormat::Png, png)
                            .to_image_data(renderer)
                            .ok()
                    })
                    .await;
                let Some(image) = image else { continue };
                let _ = this.update(cx, |app, cx| {
                    if app.detail.matches(Some(&source))
                        && app.detail.pixels == pixels
                        && app.detail.visible.contains(&index)
                    {
                        app.detail.images.insert(index, image);
                        cx.notify();
                    }
                });
            }
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::{raster_width, render_page};
    use crate::{engine, Command, Format, Root, Workspace};
    use gpui::{px, size, AppContext, TestAppContext};
    use std::time::Duration;

    #[test]
    fn bound_large_textures() {
        assert_eq!(raster_width(1728, 1.414), 1728);
        assert!(raster_width(9000, 0.5) <= 4096);
        assert!(raster_width(9000, 10.) * 10 <= 6144);
        assert!(raster_width(9000, 1.414).pow(2) as f32 * 1.414 <= 12_000_000.);
    }

    #[test]
    #[ignore = "requires XeLaTeX, ctex and Poppler"]
    fn latex_at_device_width() {
        let out =
            engine::compile(Format::Latex, Format::Latex.info().2.into(), None, None).unwrap();
        let original = &out.pages[0];
        let width = |png: &[u8]| u32::from_be_bytes(png[16..20].try_into().unwrap());
        let detail = render_page(&out, 0, 1728).unwrap();
        assert!(width(original) < 1728);
        assert_eq!(width(&detail), 1728);
        assert!((engine::aspect(original) - engine::aspect(&detail)).abs() < 0.003);
    }

    #[gpui::test]
    fn visible_typst_pages_follow_zoom(cx: &mut TestAppContext) {
        cx.update(gpui_component::init);
        let mut view = None;
        let (_, cx) = cx.add_window_view(|w, cx| {
            let app = cx.new(|cx| Workspace::new(w, cx));
            view = Some(app.clone());
            Root::new(app, w, cx)
        });
        let view = view.unwrap();
        cx.simulate_resize(size(px(1260.), px(650.)));
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                app.settings.typst_cli = None;
                app.panels = [false, true, true];
                app.load(
                    None,
                    Format::Typst,
                    "湖泊观测 $A = pi r^2$\n#pagebreak()\nNext".into(),
                    w,
                    cx,
                );
            })
        });
        for zoom in [0, 70] {
            cx.update(|w, cx| view.update(cx, |app, cx| app.handle(Command::Zoom(zoom), w, cx)));
            cx.run_until_parked();
            cx.cx
                .background_executor
                .advance_clock(Duration::from_millis(120));
            cx.run_until_parked();
            cx.update(|w, cx| {
                let app = view.read(cx);
                assert_eq!(app.images.len(), 2);
                assert_eq!(app.detail.images.len(), 1);
                let image = &app.detail.images[&0];
                assert_eq!(
                    image.size(0).width.0,
                    (app.page_width(w) * w.scale_factor()).round() as i32
                );
                assert!(app.detail.matches(app.preview.as_ref()));
            });
        }
    }
}
