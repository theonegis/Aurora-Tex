#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod engine;
mod header;
mod icons;
mod latex_build;
mod markdown;
use std::time::Duration;
mod settings;
mod typeset;
mod view;
use engine::{Format, Output};
use gpui::*;
use gpui_component::{
    input::{Input, InputEvent, InputState},
    Root,
};
use settings::Settings;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::Arc,
};

actions!(aurora, [Open, Save, Build, Preferences, SaveAs]);

fn write_atomic(path: &Path, data: &[u8]) -> anyhow::Result<()> {
    let mut file = tempfile::NamedTempFile::new_in(path.parent().unwrap_or(Path::new(".")))?;
    if let Ok(meta) = path.metadata() {
        file.as_file().set_permissions(meta.permissions())?;
    }
    file.write_all(data)?;
    file.as_file().sync_all()?;
    file.persist(path)?;
    Ok(())
}

#[derive(Clone, Copy, PartialEq)]
enum Family {
    Ui,
    Editor,
    Markdown,
}
#[derive(Clone, Copy)]
enum Command {
    New(Format),
    Open,
    Save(bool),
    Build,
    Export,
    Preferences,
    Theme(usize),
    Size(Family, i8),
    FontList(Family),
    Font(Family, usize),
    Page(i32),
    Zoom(i32),
    NewMenu,
    Mode(bool),
    Delay,
    Clean,
}
struct Workspace {
    #[cfg(test)]
    test_chrome: Option<header::Chrome>,
    header_press: Option<Point<Pixels>>,
    editor: Entity<InputState>,
    subscription: Subscription,
    format: Format,
    path: Option<PathBuf>,
    saved: String,
    settings: Settings,
    fonts: Vec<String>,
    font_list: Option<Family>,
    preferences: bool,
    new_menu: bool,
    revision: u64,
    busy: bool,
    preview: Option<Output>,
    page: usize,
    image: Option<Arc<Image>>,
    aspect: f32,
    paper_scroll: ScrollHandle,
    zoom: i32,
    status: String,
    distributions: Vec<(PathBuf, PathBuf, Vec<&'static str>)>,
    delay_input: Entity<InputState>,
    timer: Option<Task<()>>,
    queued: bool,
}
impl Workspace {
    fn input(
        window: &mut Window,
        cx: &mut Context<Self>,
        text: String,
    ) -> (Entity<InputState>, Subscription) {
        let editor = cx.new(|cx| {
            InputState::new(window, cx)
                .multi_line(true)
                .searchable(true)
                .soft_wrap(true)
                .default_value(text)
        });
        let sub = cx.subscribe(&editor, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.invalidate();
                this.schedule(cx);
                cx.notify();
            }
        });
        (editor, sub)
    }
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let settings = Settings::load();
        settings.apply(cx);
        let mut fonts = cx.text_system().all_font_names();
        fonts.sort();
        fonts.dedup();
        fonts.insert(0, String::new());
        let format = Format::Markdown;
        let saved = format.info().2.to_string();
        let (editor, subscription) = Self::input(window, cx, saved.clone());
        let distributions = engine::distributions();
        let delay_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(settings.delay.to_string())
                .validate(|text, _| text.len() <= 4 && text.bytes().all(|b| b.is_ascii_digit()))
        });
        let mut app = Self {
            #[cfg(test)]
            test_chrome: None,
            header_press: None,
            editor,
            subscription,
            format,
            path: None,
            saved,
            settings,
            fonts,
            font_list: None,
            preferences: false,
            new_menu: false,
            revision: 0,
            busy: false,
            preview: None,
            page: 0,
            image: None,
            aspect: 1.,
            paper_scroll: ScrollHandle::new(),
            zoom: 100,
            status: String::new(),
            distributions,
            delay_input,
            timer: None,
            queued: false,
        };
        if let Some(path) = std::env::args_os()
            .skip(1)
            .map(PathBuf::from)
            .find(|p| p.is_file())
        {
            if let Err(e) = app.open(path, window, cx) {
                app.status = e.to_string();
            }
        } else {
            app.build(cx);
        }
        app.editor.read(cx).focus_handle(cx).focus(window);
        app
    }
    fn schedule(&mut self, cx: &mut Context<Self>) {
        self.timer = None;
        self.queued = false;
        let delay = match self.format {
            Format::Latex if !self.settings.latex_auto => {
                self.status = "手动编译 · 按编译按钮更新预览".into();
                return;
            }
            Format::Latex => Duration::from_secs(self.settings.delay.into()),
            _ => Duration::from_millis(400),
        };
        self.status = if self.format == Format::Latex {
            format!("停止编辑 {} 秒后自动编译", self.settings.delay)
        } else {
            "等待实时预览…".into()
        };
        let timer = cx.background_executor().timer(delay);
        self.timer = Some(cx.spawn(async move |this, cx| {
            timer.await;
            let _ = this.update(cx, |app, cx| {
                app.build(cx);
                cx.notify();
            });
        }));
    }
    fn invalidate(&mut self) {
        self.timer = None;
        self.queued = false;
        self.revision += 1;
        self.preview = None;
    }
    fn dirty(&self, cx: &App) -> bool {
        self.editor.read(cx).value().as_str() != self.saved
    }
    fn confirm(&self, cx: &App) -> bool {
        !self.dirty(cx)
            || rfd::MessageDialog::new()
                .set_title("AuroraTex")
                .set_description("当前文档有未保存的修改。确定放弃修改吗？")
                .set_buttons(rfd::MessageButtons::YesNo)
                .show()
                == rfd::MessageDialogResult::Yes
    }
    fn load(
        &mut self,
        path: Option<PathBuf>,
        format: Format,
        text: String,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.invalidate();
        self.preferences = false;
        self.image = None;
        self.page = 0;
        self.paper_scroll.set_offset(Point::default());
        self.path = path;
        self.format = format;
        self.saved = text;
        (self.editor, self.subscription) = Self::input(w, cx, self.saved.clone());
        self.editor.read(cx).focus_handle(cx).focus(w);
        self.status = "已就绪".into();
        if format != Format::Latex {
            self.build(cx);
        }
    }
    fn open(
        &mut self,
        path: PathBuf,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> anyhow::Result<()> {
        let path = path.canonicalize()?;
        let format = Format::detect(&path)
            .ok_or_else(|| anyhow::anyhow!("请选择 .md、.typ 或 .tex 文件"))?;
        let text = fs::read_to_string(&path)?;
        self.load(Some(path), format, text, w, cx);
        Ok(())
    }
    fn save(&mut self, as_new: bool, cx: &mut Context<Self>) -> anyhow::Result<()> {
        let (name, ext, _) = self.format.info();
        let path = if as_new { None } else { self.path.clone() };
        let Some(mut path) = path.or_else(|| {
            rfd::FileDialog::new()
                .add_filter(name, &[ext])
                .set_file_name(format!("文稿.{ext}"))
                .save_file()
        }) else {
            return Ok(());
        };
        if path.extension().is_none() {
            path.set_extension(ext);
            anyhow::ensure!(!path.exists(), "目标已存在，请直接选择完整文件名");
        }
        anyhow::ensure!(
            Format::detect(&path) == Some(self.format),
            "文件扩展名应为 .{ext}"
        );
        let text = self.editor.read(cx).value().to_string();
        write_atomic(&path, text.as_bytes())?;
        let changed = self.path.as_ref() != Some(&path);
        if changed {
            self.invalidate();
        }
        self.path = Some(path);
        self.saved = text;
        self.status = "已保存".into();
        if changed {
            self.schedule(cx);
        }
        Ok(())
    }
    fn show_page(&mut self) {
        self.image = self
            .preview
            .as_ref()
            .and_then(|o| o.pages.get(self.page))
            .map(|png| {
                self.aspect = engine::aspect(png);
                Arc::new(Image::from_bytes(ImageFormat::Png, png.clone()))
            });
    }
    fn build(&mut self, cx: &mut Context<Self>) {
        self.timer = None;
        if self.busy {
            self.queued = true;
            return;
        }
        self.busy = true;
        self.status = "正在排版…".into();
        let (revision, format, path, source) = (
            self.revision,
            self.format,
            self.path.clone(),
            self.editor.read(cx).value().to_string(),
        );
        let font = self.settings.markdown.clone();
        let size = self.settings.markdown_size;
        let task = cx
            .background_executor()
            .spawn(async move { engine::compile(format, source, path, (&font, size)) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |app, cx| {
                app.busy = false;
                if app.revision == revision {
                    match result {
                        Ok(out) => {
                            app.status = if out.pages.is_empty() {
                                "PDF 已生成，安装 Poppler 可在此预览".into()
                            } else {
                                format!("{} · {} 页", out.engine, out.pages.len())
                            };
                            app.page = app.page.min(out.pages.len().saturating_sub(1));
                            app.preview = Some(out);
                            app.show_page();
                        }
                        Err(e) => {
                            app.preview = None;
                            app.image = None;
                            app.status = format!("{e:#}");
                        }
                    }
                }
                if std::mem::take(&mut app.queued) {
                    app.build(cx);
                }
                cx.notify();
            });
        })
        .detach();
    }
    fn handle(&mut self, cmd: Command, w: &mut Window, cx: &mut Context<Self>) {
        if let Err(e) = self.run(cmd, w, cx) {
            self.status = format!("{e:#}");
        }
        cx.notify();
    }
    fn run(&mut self, cmd: Command, w: &mut Window, cx: &mut Context<Self>) -> anyhow::Result<()> {
        use Command::*;
        self.new_menu = matches!(cmd, NewMenu) && !self.new_menu;
        match cmd {
            Mode(auto) => {
                self.settings.latex_auto = auto;
                self.schedule(cx);
                self.settings.save()?;
            }
            Delay => {
                let value = self.delay_input.read(cx).value();
                let delay = value
                    .parse::<u16>()
                    .ok()
                    .filter(|v| (1..=3600).contains(v))
                    .ok_or_else(|| anyhow::anyhow!("请输入 1 到 3600 秒"))?;
                self.settings.delay = delay;
                self.settings.save()?;
                if self.format == Format::Latex && self.settings.latex_auto && self.timer.is_some()
                {
                    self.schedule(cx);
                }
                self.status = format!("自动编译延迟已设为 {delay} 秒");
            }
            Clean => {
                anyhow::ensure!(!self.busy, "请等待排版结束");
                self.timer = None;
                self.queued = false;
                let path = self
                    .path
                    .as_deref()
                    .ok_or_else(|| anyhow::anyhow!("未保存的文稿使用系统临时目录"))?;
                self.status = latex_build::clean(path)?.into();
            }
            NewMenu => self.preferences = false,
            New(f) => {
                if self.confirm(cx) {
                    self.load(None, f, f.info().2.into(), w, cx);
                }
            }
            Open => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("文稿", &["tex", "typ", "md", "markdown"])
                    .pick_file()
                {
                    if self.confirm(cx) {
                        self.open(path, w, cx)?;
                    }
                }
            }
            Save(as_new) => self.save(as_new, cx)?,
            Build => {
                self.preferences = false;
                self.build(cx);
            }
            Export => {
                let out = self
                    .preview
                    .as_ref()
                    .ok_or_else(|| anyhow::anyhow!("请先编译预览"))?;
                let stem = self
                    .path
                    .as_deref()
                    .and_then(Path::file_stem)
                    .and_then(|s| s.to_str())
                    .unwrap_or("文稿");
                if let Some(mut path) = rfd::FileDialog::new()
                    .add_filter("PDF", &["pdf"])
                    .set_file_name(format!("{stem}.pdf"))
                    .save_file()
                {
                    if path.extension().is_none() {
                        path.set_extension("pdf");
                        anyhow::ensure!(!path.exists(), "目标已存在，请直接选择完整文件名");
                    }
                    anyhow::ensure!(
                        path.extension()
                            .is_some_and(|s| s.eq_ignore_ascii_case("pdf")),
                        "请选择 PDF 文件"
                    );
                    write_atomic(&path, &out.pdf)?;
                    self.status = "PDF 已导出".into();
                }
            }
            Preferences => {
                self.preferences = !self.preferences;
                if self.preferences {
                    self.distributions = engine::distributions();
                }
                self.font_list = None;
            }
            FontList(ui) => {
                self.font_list = if self.font_list == Some(ui) {
                    None
                } else {
                    Some(ui)
                }
            }
            Page(d) => {
                if let Some(out) = &self.preview {
                    self.page = self
                        .page
                        .saturating_add_signed(d as isize)
                        .min(out.pages.len().saturating_sub(1));
                    self.paper_scroll.set_offset(Point::default());
                    self.show_page();
                }
            }
            Zoom(d) => self.zoom = (self.zoom + d).clamp(50, 220),
            Theme(_) | Size(..) | Font(..) => {
                let s = &mut self.settings;
                match cmd {
                    Theme(i) => {
                        s.theme = i;
                        s.apply(cx);
                    }
                    Font(ui, i) => {
                        let target = match ui {
                            Family::Ui => &mut s.ui,
                            Family::Editor => &mut s.editor,
                            Family::Markdown => &mut s.markdown,
                        };
                        *target = self.fonts[i].clone();
                        self.font_list = None;
                    }
                    Size(Family::Ui, d) => {
                        s.ui_size = s.ui_size.saturating_add_signed(d).clamp(12, 18)
                    }
                    Size(Family::Editor, d) => {
                        s.editor_size = s.editor_size.saturating_add_signed(d).clamp(11, 32)
                    }
                    Size(Family::Markdown, d) => {
                        s.markdown_size = s.markdown_size.saturating_add_signed(d).clamp(8, 40)
                    }
                    _ => unreachable!(),
                }
                s.save()?;
                if self.format == Format::Markdown
                    && matches!(cmd, Size(Family::Markdown, _) | Font(Family::Markdown, _))
                {
                    self.invalidate();
                    self.schedule(cx);
                }
            }
        }
        Ok(())
    }
}

fn main() {
    Application::new().with_assets(icons::Assets).run(|cx| {
        gpui_component::init(cx);
        let modifier = if cfg!(target_os = "macos") {
            "cmd"
        } else {
            "ctrl"
        };
        cx.bind_keys([
            KeyBinding::new(&format!("{modifier}-s"), Save, None),
            KeyBinding::new(&format!("{modifier}-shift-s"), SaveAs, None),
            KeyBinding::new(&format!("{modifier}-o"), Open, None),
            KeyBinding::new(&format!("{modifier}-enter"), Build, None),
            KeyBinding::new(&format!("{modifier}-,"), Preferences, None),
        ]);
        let bounds = Bounds::centered(None, size(px(1260.), px(820.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(940.), px(580.))),
                app_id: Some("aurora-tex".into()),
                titlebar: Some(TitlebarOptions {
                    title: Some("AuroraTex".into()),
                    appears_transparent: cfg!(any(target_os = "windows", target_os = "linux")),
                    traffic_light_position: None,
                }),
                #[cfg(target_os = "linux")]
                window_decorations: Some(WindowDecorations::Client),
                #[cfg(any(target_os = "linux", target_os = "windows"))]
                window_background: WindowBackgroundAppearance::Transparent,
                ..Default::default()
            },
            |w, cx| {
                w.set_window_title("AuroraTex");
                let view = cx.new(|cx| Workspace::new(w, cx));
                let weak = view.downgrade();
                w.on_window_should_close(cx, move |_, cx| {
                    weak.upgrade().is_none_or(|v| v.read(cx).confirm(cx))
                });
                cx.new(|cx| Root::new(view, w, cx))
            },
        )
        .expect("打开 AuroraTex 窗口失败");
        cx.on_window_closed(|cx| cx.quit()).detach();
        cx.activate(true);
    });
}

#[cfg(test)]
mod tests {
    use super::{fs, write_atomic, InputState};
    use gpui::{AppContext, EntityInputHandler, TestAppContext};
    #[gpui::test]
    fn chinese_composition(cx: &mut TestAppContext) {
        cx.update(gpui_component::init);
        let (input, cx) = cx.add_window_view(|w, cx| {
            InputState::new(w, cx)
                .multi_line(true)
                .searchable(true)
                .soft_wrap(true)
        });
        cx.update(|w, cx| {
            input.update(cx, |state, cx| {
                state.replace_text_in_range(None, "A🌊", w, cx);
                state.replace_and_mark_text_in_range(None, "zhong", None, w, cx);
                state.replace_and_mark_text_in_range(None, "zhongwen", None, w, cx);
                state.replace_text_in_range(None, "中文", w, cx);
                assert_eq!(state.value().as_str(), "A🌊中文");
                state.replace_and_mark_text_in_range(None, "x", None, w, cx);
                state.replace_and_mark_text_in_range(None, "", None, w, cx);
                assert_eq!(state.value().as_str(), "A🌊中文");
            })
        });
    }
    #[gpui::test]
    fn workspace_preview(cx: &mut TestAppContext) {
        use super::{Command, Format, Root, Workspace};
        cx.update(gpui_component::init);
        let mut workspace = None;
        let (_, cx) = cx.add_window_view(|w, cx| {
            let view = cx.new(|cx| Workspace::new(w, cx));
            workspace = Some(view.clone());
            Root::new(view, w, cx)
        });
        let view = workspace.unwrap();
        let pane = cx.debug_bounds("paper-scroll").unwrap();
        let page = cx.debug_bounds("page-box").unwrap();
        let raster = cx.debug_bounds("page-image").unwrap();
        assert_eq!(pane.origin.y, page.origin.y);
        assert_eq!(page, raster);
        assert!(
            (f32::from(page.size.height) / f32::from(page.size.width) - 297. / 210.).abs() < 0.005
        );
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                assert!(app.image.is_some(), "{}", app.status);
                app.handle(Command::Preferences, w, cx);
                app.handle(Command::FontList(super::Family::Ui), w, cx);
            })
        });
        cx.run_until_parked();
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                app.handle(Command::New(Format::Typst), w, cx);
                assert_eq!(app.format, Format::Typst);
                assert!(app.preview.is_none());
            })
        });
    }

    #[gpui::test]
    fn debounce_and_mode_switch(cx: &mut TestAppContext) {
        use super::{Duration, Format, Root, Workspace};
        cx.update(gpui_component::init);
        let mut view = None;
        let (_, cx) = cx.add_window_view(|w, cx| {
            let v = cx.new(|cx| Workspace::new(w, cx));
            view = Some(v.clone());
            Root::new(v, w, cx)
        });
        let view = view.unwrap();
        let advance = |cx: &mut gpui::VisualTestContext, ms| {
            cx.run_until_parked();
            cx.cx
                .background_executor
                .advance_clock(Duration::from_millis(ms));
            cx.run_until_parked();
        };
        let edit = |cx: &mut gpui::VisualTestContext| {
            cx.update(|w, cx| {
                let input = view.read(cx).editor.clone();
                input.update(cx, |input, cx| {
                    input.replace_text_in_range(None, "新", w, cx)
                });
            });
        };
        edit(cx);
        advance(cx, 300);
        edit(cx);
        advance(cx, 399);
        cx.update(|_, cx| assert!(view.read(cx).preview.is_none()));
        advance(cx, 1);
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                assert!(app.preview.is_some(), "{}", app.status);
                app.load(None, Format::Latex, String::new(), w, cx);
                app.settings.latex_auto = true;
                app.settings.delay = 30;
                // Simulate a running job so the timer queues instead of spawning TeX.
                app.busy = true;
            })
        });
        edit(cx);
        advance(cx, 29999);
        cx.update(|_, cx| assert!(!view.read(cx).queued));
        advance(cx, 1);
        cx.update(|_, cx| {
            view.update(cx, |app, cx| {
                assert!(app.queued);
                app.settings.latex_auto = false;
                app.schedule(cx);
            })
        });
        edit(cx);
        advance(cx, 31000);
        cx.update(|_, cx| assert!(!view.read(cx).queued));
    }

    #[test]
    fn unicode_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("极光 笔记.md");
        for text in ["初稿", "中文🌊\n第二行"] {
            write_atomic(&path, text.as_bytes()).unwrap();
            assert_eq!(fs::read_to_string(&path).unwrap(), text);
        }
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }
}
