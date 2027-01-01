#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod ai;
mod anchors;
mod completion;
mod documents;
mod library;
mod search;
use documents::Document;
mod caption;
mod engine;
mod header;
mod icons;
mod issues;
mod language;
#[cfg(target_os = "macos")]
mod mac_buttons;
#[cfg(target_os = "macos")]
mod macos;
mod math;
mod preferences;
mod preview;
mod project;
mod sidebar;
mod system_typst;
use sidebar::{Panel, Tab};
mod latex_build;
mod markdown;
use std::time::Duration;
// Pinned chapters share a build directory, even if one of their tabs closes mid-build.
static TEX_WORK: std::sync::Mutex<()> = std::sync::Mutex::new(());
mod recovery;
mod scroll;
mod settings;
mod syntax;
mod templates;
mod toolbar;
mod typeset;
mod view;
mod workbench;
mod writing;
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

actions!(
    aurora,
    [
        NewDocument,
        Open,
        Save,
        Build,
        Preferences,
        SaveAs,
        NextDocument,
        PreviousDocument,
        CloseDocument,
        GoToLine,
        ProjectFind,
        RevealPdf,
        FocusWriting,
        CommandPalette,
        ToggleAssistant,
        ToggleBold,
        ToggleItalic,
        ToggleCode,
        ToggleComment,
        InsertMenuAction,
        InsertImageAction,
        ExportPdf,
        OpenExternalPdfAction,
        ZoomIn,
        ZoomOut,
        ResetZoomAction,
        ToggleSidebarAction,
        TogglePreviewAction,
        SwapPanesAction,
        FitPageAction,
        ToggleEyeCareAction
    ]
);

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
    Latin,
}
#[derive(Clone, Copy)]
enum Command {
    Ai(ai::Action),
    New(Format),
    Templates(Format),
    FromTemplate(Format, usize),
    Engines(Pixels),
    SetEngine(Option<&'static str>),
    History(bool),
    FocusMode,
    SwapPanes,
    Prompt(bool),
    SubmitJump,
    ResetZoom,
    QuickSync,
    Reveal,
    SelectDoc(usize),
    CloseDoc(usize),
    LinkedScroll,
    Autosave,
    Lines,
    Wrap,
    Guides,
    Spaces(i8),
    Language(bool),
    Typst(bool),
    BrowseTypst,
    Math,
    VisualMath,
    ApplyFormula,
    Insert(usize),
    Find,
    SearchProject,
    ReplaceAll,
    Match(usize, usize),
    ImportBib,
    Reindex,
    Cite(usize),
    Toggle(Panel),
    Tab(Tab),
    Folder,
    Refresh,
    File(usize),
    Master(usize),
    Jump(usize),
    Issue(usize),
    Rename,
    CommitName,
    CancelName,
    Open,
    Save(bool),
    Build,
    Export,
    Preferences,
    Category(preferences::Category),
    Theme(usize),
    MarkdownTemplate(markdown::Template),
    Size(Family, i8),
    FontList(Family),
    Font(Family, usize),
    Page(i32),
    Zoom(i32),
    NewMenu,
    Mode(bool),
    ApplySettings,
    Appearance(settings::Appearance),
    Clean,
    InsertMenu,
    FormatInline(writing::InlineFormat),
    InsertBlock(writing::BlockSnippet),
    InsertTable(usize, usize),
    InsertImage,
    InsertDoi,
    CommandPalette,
    PaletteSubmit,
    StatsPopover,
    FitPage,
    ToggleEyeCare,
    OpenExternalPdf,
    NewProjectFile,
    RevealFile(usize),
    CopyIssues,
    TabContext(usize, Point<Pixels>),
    CloseOtherDocs(usize),
    CloseAllDocs,
    CopyDocPath(usize),
    RevealDoc(usize),
}
struct Workspace {
    active: Option<Document>,
    empty_status: String,
    nav: workbench::Navigation,
    others: Vec<Document>,
    next_id: usize,
    tab_scroll: ScrollHandle,
    #[cfg(test)]
    test_chrome: Option<header::Chrome>,
    header_press: Option<Point<Pixels>>,
    project: project::Project,
    search: search::ProjectSearch,
    library: library::Library,
    math_open: bool,
    formula: Option<math::visual::Draft>,
    table_picker: Option<writing::TablePicker>,
    insertion: Option<writing::objects::Insertion>,
    stats_open: bool,
    eye_care: bool,
    palette: Option<writing::PaletteState>,
    tab_menu: Option<writing::TabMenu>,
    math_category: usize,
    typst_path: Option<PathBuf>,
    typst_version: String,
    tab: Tab,
    panels: [bool; 3],
    rename: Option<(Entity<InputState>, Subscription)>,
    settings: Settings,
    draft: Settings,
    ai_form: ai::Form,
    fonts: Vec<String>,
    font_list: Option<Family>,
    category: preferences::Category,
    about_detail: Option<preferences::AboutDetail>,
    settings_focus: FocusHandle,
    settings_notice: Option<String>,
    workspace_focus: FocusHandle,
    detail: preview::Detail,
    preferences: bool,
    new_menu: bool,
    distributions: Vec<(PathBuf, PathBuf, Vec<&'static str>)>,
    recovery: Option<recovery::Store>,
    interval_input: Entity<InputState>,
    delay_input: Entity<InputState>,
}
impl Workspace {
    fn input(
        window: &mut Window,
        cx: &mut Context<Self>,
        text: String,
        format: Format,
        id: usize,
        settings: &Settings,
    ) -> (Entity<InputState>, Subscription) {
        let weak = cx.weak_entity();
        let editor = cx.new(|cx| {
            let mut state = InputState::new(window, cx)
                .code_editor("text")
                .source_colors(move |source| syntax::colors(format, source))
                .line_number(settings.line_numbers)
                .indent_guides(settings.guides)
                .soft_wrap(settings.wrap)
                .tab_size(documents::indent(settings))
                .default_value(text);
            state.lsp.completion_provider =
                Some(std::rc::Rc::new(completion::Provider(format, weak)));
            state
        });
        let sub = cx.subscribe(&editor, move |app, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                app.for_document(id, |this, _| {
                    this.headings = project::headings(this.format, &this.editor.read(cx).value());
                    this.invalidate();
                    this.schedule(cx);
                });
                cx.notify();
            }
        });
        (editor, sub)
    }
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut settings = Settings::load();
        settings.system_dark = matches!(
            window.appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        );
        cx.observe_window_activation(window, |_, _, cx| cx.notify())
            .detach();
        cx.observe_window_appearance(window, |app, w, cx| {
            let dark = matches!(
                w.appearance(),
                WindowAppearance::Dark | WindowAppearance::VibrantDark
            );
            app.settings.system_dark = dark;
            app.draft.system_dark = dark;
            if app.style_settings().appearance == settings::Appearance::System {
                app.style_settings().apply(cx);
                cx.notify();
            }
        })
        .detach();
        settings.apply(cx);
        let mut fonts = cx.text_system().all_font_names();
        fonts.retain(|name| !name.is_empty() && !name.starts_with('.'));
        fonts.sort();
        fonts.dedup();
        fonts.insert(0, String::new());
        let distributions = engine::distributions();
        let delay_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(settings.delay.to_string())
                .validate(|text, _| text.len() <= 4 && text.bytes().all(|b| b.is_ascii_digit()))
        });
        let typst_path = settings.typst_cli.clone().or_else(system_typst::detect);
        let typst_version = typst_path
            .as_deref()
            .and_then(|p| system_typst::version(p).ok())
            .unwrap_or_default();
        let interval_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(settings.save_interval.to_string())
                .validate(|v, _| v.len() <= 4 && v.bytes().all(|b| b.is_ascii_digit()))
        });
        let mut app = Self {
            recovery: None,
            interval_input,
            nav: Default::default(),
            active: None,
            empty_status: String::new(),
            others: vec![],
            next_id: 1,
            tab_scroll: ScrollHandle::new(),
            typst_path,
            typst_version,
            math_open: false,
            formula: None,
            table_picker: None,
            insertion: None,
            stats_open: false,
            eye_care: false,
            palette: None,
            tab_menu: None,
            math_category: 0,
            #[cfg(test)]
            test_chrome: None,
            header_press: None,
            project: Default::default(),
            search: search::ProjectSearch::new(window, cx),
            library: library::Library::new(window, cx),
            tab: Tab::Outline,
            panels: [true, true, true],
            rename: None,
            draft: settings.clone(),
            ai_form: ai::Form::new(window, cx),
            settings,
            fonts,
            font_list: None,
            category: preferences::Category::Appearance,
            about_detail: None,
            settings_focus: cx.focus_handle(),
            settings_notice: None,
            workspace_focus: cx.focus_handle(),
            detail: Default::default(),
            preferences: false,
            new_menu: false,
            distributions,
            delay_input,
        };
        for path in std::env::args_os()
            .skip(1)
            .map(PathBuf::from)
            .filter(|p| p.is_file() && Format::detect(p).is_some())
        {
            if let Err(e) = app.open(path, window, cx) {
                app.set_status(e.to_string());
            }
        }
        app.focus_work_area(window, cx);
        app
    }
    #[cfg(test)]
    fn with_markdown(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut app = Self::new(w, cx);
        app.load(None, Format::Markdown, "# Title\n\nParagraph".into(), w, cx);
        app
    }
    fn set_status(&mut self, message: String) {
        if let Some(doc) = &mut self.active {
            doc.status = message;
        } else {
            self.empty_status = message;
        }
    }
    fn schedule(&mut self, cx: &mut Context<Self>) {
        self.timer = None;
        self.queued = false;
        let delay = match self.format {
            Format::Markdown => return self.refresh_markdown(cx),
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
        let id = self.id;
        self.timer = Some(cx.spawn(async move |this, cx| {
            timer.await;
            let _ = this.update(cx, |app, cx| {
                app.for_document(id, |a, _| a.build(cx));
                cx.notify();
            });
        }));
    }
    fn load(
        &mut self,
        path: Option<PathBuf>,
        format: Format,
        text: String,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let id = self.next_id;
        self.next_id += 1;
        let doc = Document::new(id, path, format, text, w, &self.settings, cx);
        self.activate_new(doc, w, cx);
        if format != Format::Latex || self.settings.latex_auto {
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
        if let Some(id) = self.document_at(&path) {
            self.select_doc(id, w, cx);
            return Ok(());
        }
        let format = Format::detect(&path)
            .ok_or_else(|| anyhow::anyhow!("请选择 .md、.typ 或 .tex 文件"))?;
        let text = fs::read_to_string(&path)?;
        self.load(Some(path), format, text, w, cx);
        Ok(())
    }
    fn save(
        &mut self,
        as_new: bool,
        name: Option<&str>,
        cx: &mut Context<Self>,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(
            !self.editor.read(cx).is_composing(),
            "{}",
            self.tr("请先完成输入法选词，再保存文稿")
        );
        let (label, ext, _) = self.format.info();
        let path = if as_new { None } else { self.path.clone() };
        let Some(mut path) = path.or_else(|| {
            rfd::FileDialog::new()
                .add_filter(label, &[ext])
                .set_file_name(
                    name.map(str::to_owned)
                        .unwrap_or_else(|| format!("{}.{ext}", self.tr("文稿"))),
                )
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
        anyhow::ensure!(
            self.document_at(&path.canonicalize().unwrap_or_else(|_| path.clone()))
                .is_none_or(|id| id == self.id),
            "该文件已在其他标签中打开"
        );
        let text = self.editor.read(cx).value().to_string();
        if self.path.as_ref() == Some(&path) {
            recovery::save_unchanged(&path, &self.saved, &text)
                .map_err(|_| anyhow::anyhow!("{}", self.tr("原文件发生变化或不可写，请另存为")))?;
        } else {
            write_atomic(&path, text.as_bytes())?;
        }
        let changed = self.path.as_ref() != Some(&path);
        if changed {
            self.invalidate();
        }
        self.path = Some(path);
        if let Some(store) = &self.recovery {
            store.forget(self.id);
        }
        self.recovered = None;
        self.review = false;
        self.snapshot_revision = Some(self.revision);
        self.saved = text;
        self.status = "已保存".into();
        if changed {
            self.schedule(cx);
            self.project.refresh()?;
        }
        Ok(())
    }
    fn refresh_markdown(&mut self, cx: &mut Context<Self>) {
        self.flow = markdown::Flow::parse(&self.editor.read(cx).value());
        let anchors = self.flow.anchors();
        self.linked.set_anchors(anchors);
        self.status = self.settings.markdown_template.name().into();
    }
    fn build(&mut self, cx: &mut Context<Self>) {
        if self.format == Format::Markdown {
            return self.refresh_markdown(cx);
        }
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
        let target = self.project.target(path.as_deref()).map(Path::to_owned);
        let mut buffers = vec![];
        if format == Format::Latex && target.is_some() && target == self.project.master {
            for doc in self.documents().filter(|d| d.format == Format::Latex) {
                if let Some(p) = &doc.path {
                    if self.project.target(Some(p)) == target.as_deref()
                        && (doc.id == self.id || doc.dirty(cx))
                    {
                        buffers.push((p.clone(), doc.editor.read(cx).value().to_string()));
                    }
                }
            }
        }
        let preferred = self.latex_engine;
        let main = target.clone();
        let cli = self.settings.typst_cli.clone();
        let task = cx.background_executor().spawn(async move {
            if let (Format::Typst, Some(exe)) = (format, cli) {
                return system_typst::compile(&exe, &source, path.as_deref());
            }
            let _guard = (format == Format::Latex)
                .then(|| TEX_WORK.lock().unwrap_or_else(|e| e.into_inner()));
            if let Some(main) = main.filter(|_| !buffers.is_empty()) {
                engine::project(&main, &buffers, preferred)
            } else {
                engine::compile(format, source, path, preferred)
            }
        });
        let id = self.id;
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |app, cx| {
                app.for_document(id, |app, visible| {
                    app.busy = false;
                    if app.revision == revision {
                        match result {
                            Ok(mut out) => {
                                app.issues = std::mem::take(&mut out.warnings);
                                for issue in &mut app.issues {
                                    if issue.path.is_none() {
                                        issue.path = target.clone();
                                    }
                                }
                                app.status = if out.pages.is_empty() {
                                    "PDF 已生成，安装 Poppler 可在此预览".into()
                                } else {
                                    format!("{} · {} 页", out.engine, out.pages.len())
                                };
                                app.page = app.page.min(out.pages.len().saturating_sub(1));
                                app.set_pages(&mut out);
                                app.preview = Some(Arc::new(out));
                            }
                            Err(e) => {
                                app.preview = None;
                                app.images.clear();
                                app.issues = e
                                    .downcast_ref::<issues::Issues>()
                                    .map(|v| v.0.clone())
                                    .unwrap_or_else(|| {
                                        vec![issues::Issue::new(
                                            target.clone(),
                                            None,
                                            format!("{e:#}"),
                                        )]
                                    });
                                for item in &mut app.issues {
                                    if item.path.is_none() {
                                        item.path = target.clone();
                                    }
                                }
                                app.status = format!("编译失败 · {}", app.issues[0].summary);
                                if visible && app.nav.restore.is_none() {
                                    app.panels[0] = true;
                                    app.tab = Tab::Issues;
                                }
                            }
                        }
                    }
                    if std::mem::take(&mut app.queued) {
                        app.build(cx);
                    }
                });
                cx.notify();
            });
        })
        .detach();
    }
    // Shared by keyboard shortcuts, native menus and the command palette.
    fn command_available(&self, cmd: Command) -> bool {
        use Command::*;
        if let Ai(action) = cmd {
            return self.ai_action_available(action);
        }
        self.active.is_some()
            || matches!(
                cmd,
                NewMenu
                    | New(_)
                    | Templates(_)
                    | FromTemplate(..)
                    | Open
                    | Folder
                    | File(_)
                    | NewProjectFile
                    | RevealFile(_)
                    | Master(_)
                    | Refresh
                    | Tab(sidebar::Tab::Files | sidebar::Tab::Search)
                    | Toggle(Panel::Sidebar)
                    | SearchProject
                    | ReplaceAll
                    | Match(..)
                    | CommandPalette
                    | PaletteSubmit
                    | Preferences
                    | Category(_)
                    | ApplySettings
                    | Appearance(_)
                    | Theme(_)
                    | MarkdownTemplate(_)
                    | Size(..)
                    | FontList(_)
                    | Font(..)
                    | Autosave
                    | Lines
                    | Wrap
                    | Guides
                    | Spaces(_)
                    | Language(_)
                    | Typst(_)
                    | BrowseTypst
                    | LinkedScroll
                    | Mode(_)
            )
    }
    fn handle(&mut self, cmd: Command, w: &mut Window, cx: &mut Context<Self>) {
        if !self.command_available(cmd) {
            return;
        }
        let before = (self.active.is_some()
            && matches!(
                cmd,
                Command::Match(..)
                    | Command::File(_)
                    | Command::SelectDoc(_)
                    | Command::Issue(_)
                    | Command::Jump(_)
                    | Command::SubmitJump
                    | Command::Open
                    | Command::New(_)
                    | Command::FromTemplate(..)
            ))
        .then(|| self.location(cx));
        self.about_detail = None;
        let was_open = self.preferences;
        let was_ai = self.ai_settings_visible();
        self.settings_notice = None;
        if let Err(e) = self.run(cmd, w, cx) {
            if self.preferences {
                self.settings_notice = Some(format!("{e:#}"));
            } else {
                self.set_status(format!("{e:#}"));
            }
        }
        if let Some(previous) = before {
            self.remember(previous, cx);
        }
        if was_open && !self.preferences {
            self.ai_form.entries.clear();
            self.settings.apply(cx);
        }
        if was_ai != self.ai_settings_visible() {
            self.fetch_models(false, cx);
        }
        cx.notify();
    }
    fn run(&mut self, cmd: Command, w: &mut Window, cx: &mut Context<Self>) -> anyhow::Result<()> {
        use Command::*;
        // A toolbar click can switch popovers in one step. Clicking the current
        // trigger a second time closes it without disturbing the editor selection.
        let closing = match cmd {
            NewMenu => self.new_menu,
            Math => self.math_open,
            InsertMenu => self.insert_open(),
            StatsPopover => self.stats_open,
            CommandPalette => self.palette.is_some(),
            Engines(_) => self.nav.engines.is_some(),
            Prompt(page) => self.nav.prompt.as_ref().is_some_and(|p| p.0 == page),
            _ => false,
        };
        if self.popup_open()
            && !matches!(
                cmd,
                SubmitJump | PaletteSubmit | Templates(_) | Insert(_) | ApplyFormula
            )
        {
            self.dismiss(w, cx);
        }
        if closing {
            return Ok(());
        }
        match cmd {
            Ai(action) => self.handle_ai(action, w, cx),
            History(forward) => self.navigate(forward, w, cx),
            FocusMode => self.toggle_focus(w, cx),
            SwapPanes => self.nav.reversed = !self.nav.reversed,
            Prompt(page) => self.open_prompt(page, w, cx),
            SubmitJump => self.submit_jump(w, cx),
            ResetZoom => self.zoom = 100,
            Reveal => self.reveal_pdf(cx)?,
            QuickSync => {
                self.settings.linked_scroll = !self.settings.linked_scroll;
                for doc in self.active.iter_mut().chain(&mut self.others) {
                    doc.linked.last_reset();
                }
                self.settings.save()?;
            }
            LinkedScroll => self.draft.linked_scroll = !self.draft.linked_scroll,
            SelectDoc(id) => self.select_doc(id, w, cx),
            CloseDoc(id) => self.close_doc(id, w, cx),
            CloseAllDocs => self.close_all_docs(w, cx),
            Autosave => self.draft.autosave = !self.draft.autosave,
            Lines => self.draft.line_numbers = !self.draft.line_numbers,
            Wrap => self.draft.wrap = !self.draft.wrap,
            Guides => self.draft.guides = !self.draft.guides,
            Spaces(n) => {
                self.draft.spaces = self
                    .draft
                    .spaces
                    .saturating_add_signed(n as isize)
                    .clamp(1, 8)
            }
            Language(english) => {
                self.draft.english = english;
                self.draft.apply(cx);
            }
            Appearance(mode) => {
                self.draft.appearance = mode;
                self.draft.apply(cx);
            }
            Typst(_) | BrowseTypst => {
                if matches!(cmd, BrowseTypst) {
                    let Some(file) = rfd::FileDialog::new().pick_file() else {
                        return Ok(());
                    };
                    self.typst_version = system_typst::version(&file)?;
                    self.typst_path = Some(file);
                }
                self.draft.typst_cli = if matches!(cmd, Typst(false)) {
                    None
                } else {
                    anyhow::ensure!(!self.typst_version.is_empty(), "请选择有效的 Typst 程序");
                    self.typst_path.clone()
                };
            }
            Math => {
                self.math_open = !self.math_open;
                self.panels[1] = true;
                self.preferences = false;
            }
            VisualMath => self.open_formula(w, cx),
            ApplyFormula => self.apply_formula(w, cx),
            InsertMenu => self.open_insert_menu(w, cx),
            FormatInline(kind) => self.apply_inline(kind, w, cx),
            InsertBlock(kind) => self.paragraph(kind, w, cx)?,
            InsertTable(rows, cols) => self.open_table(rows, cols, w, cx)?,
            InsertImage => self.insert_image_dialog(w, cx)?,
            InsertDoi => self.open_doi(w, cx)?,
            CommandPalette => {
                self.preferences = false;
                self.open_palette(w, cx);
            }
            PaletteSubmit => self.submit_palette(w, cx),
            StatsPopover => {
                self.preferences = false;
                self.stats_open = true;
            }
            FitPage => self.fit_page_zoom(w),
            ToggleEyeCare => self.eye_care = !self.eye_care,
            OpenExternalPdf => self.open_external_pdf(cx)?,
            NewProjectFile => self.create_project_file(w, cx)?,
            RevealFile(i) => {
                if let Some(p) = self.project.files.get(i) {
                    writing::reveal_in_file_manager(p)?;
                }
            }
            CopyIssues => {
                let summary = self
                    .issues
                    .iter()
                    .map(|it| {
                        let file = it
                            .path
                            .as_deref()
                            .and_then(Path::file_name)
                            .and_then(|s| s.to_str())
                            .unwrap_or("current");
                        let line = it.line.map(|n| format!(":{}", n + 1)).unwrap_or_default();
                        format!("[{file}{line}] {} — {}", it.summary, it.detail)
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                cx.write_to_clipboard(ClipboardItem::new_string(summary));
                self.status = "已复制问题日志".into();
            }
            TabContext(id, position) => {
                self.select_doc(id, w, cx);
                self.tab_menu = Some(writing::TabMenu {
                    doc_id: id,
                    position,
                });
            }
            CloseOtherDocs(keep_id) => {
                let ids: Vec<usize> = self
                    .documents()
                    .map(|d| d.id)
                    .filter(|&id| id != keep_id)
                    .collect();
                for id in ids {
                    self.close_doc(id, w, cx);
                }
            }
            CopyDocPath(id) => {
                let text = self
                    .documents()
                    .find(|d| d.id == id)
                    .and_then(|d| d.path.as_ref())
                    .map(|p| p.display().to_string());
                if let Some(text) = text {
                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                    self.status = "路径已复制".into();
                }
            }
            RevealDoc(id) => {
                if let Some(path) = self
                    .documents()
                    .find(|d| d.id == id)
                    .and_then(|d| d.path.as_ref())
                {
                    writing::reveal_in_file_manager(path)?;
                }
            }
            Insert(i) => {
                let editor = self.editor.read(cx);
                let value = editor.value();
                let before = value.get(..editor.cursor()).unwrap_or("");
                let snippet = math::snippet(i, self.format, before);
                self.editor.update(cx, |s, cx| {
                    s.replace(snippet, w, cx);
                    s.focus(w, cx);
                });
                self.math_open = false;
            }
            Find => {
                let visible = self.panels[1];
                self.panels[1] = true;
                self.preferences = false;
                self.math_open = false;
                let editor = self.editor.clone();
                let search = move |w: &mut Window, cx: &mut App| {
                    editor.read(cx).focus_handle(cx).dispatch_action(
                        &gpui_component::input::Search,
                        w,
                        cx,
                    );
                };
                if visible {
                    search(w, cx);
                } else {
                    w.on_next_frame(search);
                }
            }
            Toggle(Panel::Preview) if self.assistant.open => {
                self.assistant.open = false;
                self.panels[2] = true;
                self.nav.restore = None;
                self.focus_work_area(w, cx);
            }
            Toggle(panel) => {
                self.nav.restore = None;
                self.preferences = false;
                if self.active.is_none()
                    && !matches!(self.tab, sidebar::Tab::Files | sidebar::Tab::Search)
                {
                    self.tab = sidebar::Tab::Files;
                    self.panels[0] = true;
                    return Ok(());
                }
                let index = panel as usize;
                if index == 0 || !self.panels[index] || self.panels[1] && self.panels[2] {
                    self.panels[index] = !self.panels[index];
                    if index == 1 || self.active.is_none() {
                        self.focus_work_area(w, cx);
                    }
                } else {
                    self.status = "请保留编辑器或预览".into();
                }
            }
            ImportBib => self.import_bib(cx),
            Reindex => self.refresh_library(cx),
            Cite(i) => self.cite(i, w, cx),
            SearchProject => self.search_project(cx),
            ReplaceAll => self.replace_project(w, cx)?,
            Match(i, j) => self.visit_match(i, j, w, cx)?,
            Tab(tab) => {
                if tab == sidebar::Tab::Search {
                    self.search.query.update(cx, |e, cx| e.focus(w, cx));
                }
                self.nav.restore = None;
                self.tab = tab;
                self.panels[0] = true;
                self.preferences = false;
            }
            Folder => {
                if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                    self.project = project::Project::scan(folder)?;
                    self.search.clear();
                    self.refresh_format(Format::Latex, true, cx);
                    if self.active.is_none() {
                        self.tab = sidebar::Tab::Files;
                        self.panels[0] = true;
                    }
                    self.set_status(format!("项目中有 {} 份文稿", self.project.files.len()));
                }
            }
            Refresh => {
                let previous = self.project.master.clone();
                self.project.refresh()?;
                if self.project.master != previous {
                    self.refresh_format(Format::Latex, true, cx);
                }
            }
            File(i) => {
                if let Some(p) = self.project.files.get(i).cloned() {
                    if self.active.as_ref().and_then(|d| d.path.as_ref()) != Some(&p) {
                        self.open(p, w, cx)?;
                    }
                }
            }
            Master(i) => {
                if let Some(p) = self.project.files.get(i).cloned() {
                    anyhow::ensure!(
                        Format::detect(&p) == Some(Format::Latex),
                        "请选择 LaTeX 主文件"
                    );
                    self.project.master = if self.project.master.as_ref() == Some(&p) {
                        None
                    } else {
                        Some(p)
                    };
                    self.refresh_format(Format::Latex, true, cx);
                    self.set_status(
                        self.project
                            .master
                            .as_ref()
                            .map(|p| format!("主文件 · {}", p.display()))
                            .unwrap_or_else(|| "已取消主文件".into()),
                    );
                }
            }
            Jump(line) => self.jump(line, w, cx),
            Issue(i) => {
                if let Some(issue) = self.issues.get(i).cloned() {
                    if let Some(path) = issue.path.filter(|p| Some(p) != self.path.as_ref()) {
                        let path = path.canonicalize()?;
                        let root = self
                            .project
                            .folder
                            .as_deref()
                            .filter(|d| self.path.as_ref().is_some_and(|p| p.starts_with(d)))
                            .or_else(|| self.path.as_deref().and_then(Path::parent));
                        anyhow::ensure!(
                            root.is_some_and(|dir| path.starts_with(dir)),
                            "该错误来自项目以外的文件"
                        );

                        self.open(path, w, cx)?;
                    }
                    if let Some(line) = issue.line {
                        self.jump(line, w, cx);
                    }
                }
            }
            Rename => self.begin_name(w, cx),
            CancelName => {
                self.rename = None;
                self.editor.read(cx).focus_handle(cx).focus(w);
            }
            CommitName => {
                let Some((input, _)) = &self.rename else {
                    return Ok(());
                };
                let name = project::filename(&input.read(cx).value(), self.format)?;
                if let Some(path) = self.path.clone() {
                    let new = project::rename(&path, &name)?;
                    if self.project.master.as_ref() == Some(&path) {
                        self.project.master = Some(new.clone());
                    }
                    self.path = Some(new);
                    self.invalidate();
                    self.schedule(cx);
                    self.project.refresh()?;
                    self.status = "已重命名，请同步检查文稿中的文件引用".into();
                } else {
                    self.save(true, Some(&name), cx)?;
                }
                self.rename = None;
                self.editor.read(cx).focus_handle(cx).focus(w);
            }
            Mode(auto) if self.preferences => self.draft.latex_auto = auto,
            Mode(auto) => {
                self.settings.latex_auto = auto;
                self.refresh_format(Format::Latex, false, cx);
                self.settings.save()?;
            }
            ApplySettings => {
                let interval = self
                    .interval_input
                    .read(cx)
                    .value()
                    .parse::<u16>()
                    .ok()
                    .filter(|n| (1..=3600).contains(n));
                if self.draft.autosave && interval.is_none() {
                    self.category = preferences::Category::Editor;
                    self.interval_input.read(cx).focus_handle(cx).focus(w);
                    anyhow::bail!("请输入 1 到 3600 秒");
                }
                if let Some(n) = interval {
                    self.draft.save_interval = n;
                }
                let Some(delay) = self
                    .delay_input
                    .read(cx)
                    .value()
                    .parse::<u16>()
                    .ok()
                    .filter(|v| (1..=3600).contains(v))
                else {
                    self.category = preferences::Category::Latex;
                    self.delay_input.read(cx).focus_handle(cx).focus(w);
                    anyhow::bail!("请输入 1 到 3600 秒");
                };
                self.draft.delay = delay;
                let key_edits = self.read_ai_settings(cx)?;
                self.draft.save()?;
                self.install_draft(w, cx);
                self.apply_ai_keys(key_edits, w, cx);
            }
            Clean => {
                anyhow::ensure!(
                    !self
                        .documents()
                        .any(|d| d.busy && d.format == Format::Latex),
                    "请等待排版结束"
                );
                self.timer = None;
                self.queued = false;
                let path = self
                    .project
                    .target(self.path.as_deref())
                    .ok_or_else(|| anyhow::anyhow!("未保存的文稿使用系统临时目录"))?;
                let _guard = TEX_WORK
                    .try_lock()
                    .map_err(|_| anyhow::anyhow!("请等待排版结束"))?;
                self.status = latex_build::clean(path)?.into();
            }
            NewMenu | Templates(_) => {
                self.preferences = false;
                self.new_menu = true;
                self.nav.publishers = None;
                self.nav.templates = if let Templates(format) = cmd {
                    Some(format)
                } else {
                    None
                };
            }
            FromTemplate(format, index) => {
                let text = templates::source(format, index, &self.fonts);
                self.load(None, format, text, w, cx);
            }
            Engines(x) => self.nav.engines = Some((x, engine::installed())),
            SetEngine(name) => {
                if self.format == Format::Latex && self.latex_engine != name {
                    self.latex_engine = name;
                    self.invalidate();
                    self.images.clear();
                    if self.settings.latex_auto {
                        self.build(cx);
                    } else {
                        self.schedule(cx);
                    }
                }
            }
            New(f) => {
                self.load(None, f, String::new(), w, cx);
            }
            Open => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter(self.tr("文稿"), &["tex", "typ", "md", "markdown"])
                    .pick_files()
                {
                    for file in path {
                        self.open(file, w, cx)?;
                    }
                }
            }
            Save(as_new) => self.save(as_new, None, cx)?,
            Build => {
                self.preferences = false;
                if self.nav.restore.is_none() {
                    self.panels[2] = true;
                }
                self.build(cx);
            }
            Export => {
                let markdown = self.format == Format::Markdown;
                if markdown {
                    anyhow::ensure!(
                        !self.editor.read(cx).is_composing(),
                        "请先完成输入法选词，再导出 PDF"
                    );
                    anyhow::ensure!(!self.exporting, "正在导出 PDF…");
                }
                let stem = self
                    .project
                    .target(self.path.as_deref())
                    .and_then(Path::file_stem)
                    .and_then(|s| s.to_str())
                    .unwrap_or(self.tr("文稿"));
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
                    if markdown {
                        let text = self.editor.read(cx).value().to_string();
                        let style = markdown::Style::new(&self.settings, &self.fonts);
                        let id = self.id;
                        self.exporting = true;
                        self.status = "正在导出 PDF…".into();
                        let job = cx.background_executor().spawn(async move {
                            write_atomic(&path, &markdown::pdf(&text, &style)?)
                        });
                        cx.spawn(async move |this, cx| {
                            let result = job.await;
                            let _ = this.update(cx, |app, cx| {
                                app.for_document(id, |app, _| {
                                    app.exporting = false;
                                    app.status = match result {
                                        Ok(()) => "PDF 已导出".into(),
                                        Err(e) => format!("{} · {e:#}", app.tr("PDF 导出失败")),
                                    };
                                });
                                cx.notify();
                            });
                        })
                        .detach();
                    } else {
                        let out = self
                            .preview
                            .as_ref()
                            .ok_or_else(|| anyhow::anyhow!("请先编译预览"))?;
                        write_atomic(&path, &out.pdf)?;
                        self.status = "PDF 已导出".into();
                    }
                }
            }
            Category(page) => {
                self.category = page;
                self.font_list = None;
                self.settings_focus.focus(w);
            }
            Preferences => {
                self.preferences = !self.preferences;
                if self.preferences {
                    self.draft = self.settings.clone();
                    self.ai_form.reset(&self.settings.ai, w, cx);
                    let detected = self
                        .settings
                        .typst_cli
                        .clone()
                        .or_else(system_typst::detect);
                    if detected != self.typst_path || self.typst_version.is_empty() {
                        self.typst_version = detected
                            .as_deref()
                            .and_then(|p| system_typst::version(p).ok())
                            .unwrap_or_default();
                        self.typst_path = detected;
                    }
                    self.interval_input.update(cx, |e, cx| {
                        e.set_value(self.settings.save_interval.to_string(), w, cx)
                    });
                    self.delay_input.update(cx, |input, cx| {
                        input.set_value(self.settings.delay.to_string(), w, cx)
                    });
                    self.math_open = false;
                    self.settings_focus.focus(w);
                    self.distributions = engine::distributions();
                } else {
                    self.focus_work_area(w, cx);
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
                if !self.images.is_empty() {
                    self.page = self
                        .page
                        .saturating_add_signed(d as isize)
                        .min(self.images.len() - 1);
                    self.linked.go = Some(self.page);
                }
            }
            Zoom(d) => self.zoom = (self.zoom + d).clamp(50, 220),
            MarkdownTemplate(t) => {
                self.draft.markdown_template = t;
                self.draft.markdown.clear();
                self.draft.markdown_latin.clear();
                self.font_list = None;
            }
            Theme(_) | Size(..) | Font(..) => {
                let s = &mut self.draft;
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
                            Family::Latin => &mut s.markdown_latin,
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
                    Size(Family::Markdown | Family::Latin, d) => {
                        s.markdown_size = s.markdown_size.saturating_add_signed(d).clamp(8, 40)
                    }
                    _ => unreachable!(),
                }
            }
        }
        if matches!(
            cmd,
            Folder | Refresh | Master(_) | Save(_) | CommitName | Tab(sidebar::Tab::Library)
        ) {
            self.refresh_library(cx);
        }
        Ok(())
    }
}

fn bind_workspace_keys(cx: &mut App) {
    let modifier = if cfg!(target_os = "macos") {
        "cmd"
    } else {
        "ctrl"
    };
    // On macOS the native menu owns these equivalents, including user remappings.
    // GPUI's headless test platform has no AppKit menu.
    #[cfg(any(not(target_os = "macos"), test))]
    cx.bind_keys([
        KeyBinding::new(&format!("{modifier}-n"), NewDocument, None),
        KeyBinding::new(&format!("{modifier}-w"), CloseDocument, None),
        KeyBinding::new(&format!("{modifier}-s"), Save, None),
        KeyBinding::new(&format!("{modifier}-shift-s"), SaveAs, None),
        KeyBinding::new(&format!("{modifier}-o"), Open, None),
        KeyBinding::new(&format!("{modifier}-,"), Preferences, None),
    ]);
    cx.bind_keys([
        KeyBinding::new(&format!("{modifier}-shift-f"), ProjectFind, None),
        KeyBinding::new(&format!("{modifier}-shift-j"), RevealPdf, None),
        KeyBinding::new(&format!("{modifier}-k"), CommandPalette, None),
        KeyBinding::new(&format!("{modifier}-shift-i"), ToggleAssistant, None),
        KeyBinding::new(&format!("{modifier}-shift-p"), CommandPalette, None),
        KeyBinding::new(&format!("{modifier}-b"), ToggleBold, None),
        KeyBinding::new(&format!("{modifier}-i"), ToggleItalic, None),
        KeyBinding::new(&format!("{modifier}-/"), ToggleComment, None),
        KeyBinding::new(&format!("{modifier}-shift-e"), ExportPdf, None),
        KeyBinding::new(&format!("{modifier}-="), ZoomIn, None),
        KeyBinding::new(&format!("{modifier}--"), ZoomOut, None),
        KeyBinding::new(&format!("{modifier}-0"), ResetZoomAction, None),
        KeyBinding::new("f8", FocusWriting, None),
        KeyBinding::new(&format!("{modifier}-l"), GoToLine, None),
        KeyBinding::new("ctrl-tab", NextDocument, None),
        KeyBinding::new("ctrl-shift-tab", PreviousDocument, None),
        KeyBinding::new(&format!("{modifier}-enter"), Build, None),
    ]);
}

fn main() {
    Application::new().with_assets(icons::Assets).run(|cx| {
        gpui_component::init(cx);
        bind_workspace_keys(cx);
        let bounds = Bounds::centered(None, size(px(1260.), px(820.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(940.), px(580.))),
                app_id: Some("aurora-tex".into()),
                titlebar: Some(TitlebarOptions {
                    title: Some("AuroraTex".into()),
                    appears_transparent: true,
                    traffic_light_position: None,
                }),
                #[cfg(target_os = "linux")]
                window_decorations: Some(WindowDecorations::Client),
                #[cfg(target_os = "macos")]
                window_background: WindowBackgroundAppearance::Opaque,
                #[cfg(any(target_os = "linux", target_os = "windows"))]
                window_background: WindowBackgroundAppearance::Transparent,
                ..Default::default()
            },
            |w, cx| {
                w.set_window_title("AuroraTex");
                let view = cx.new(|cx| Workspace::new(w, cx));
                view.update(cx, |app, cx| {
                    #[cfg(target_os = "macos")]
                    mac_buttons::install(w, cx);
                    if let Err(e) = app.start_recovery(w, cx) {
                        app.set_status(format!("{} · {e}", app.tr("恢复草稿不可用")));
                    }
                });
                let weak = view.downgrade();
                #[cfg(target_os = "macos")]
                {
                    macos::register_actions(w.window_handle(), weak.clone(), cx);
                    macos::menus(view.read(cx).settings.english, cx);
                }
                w.on_window_should_close(cx, move |_, cx| {
                    weak.upgrade().is_none_or(|v| {
                        let app = v.read(cx);
                        app.confirm_exit(cx)
                    })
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
                .code_editor("text")
                .source_colors(|s| super::syntax::colors(super::Format::Markdown, s))
        });
        cx.update(|w, cx| {
            input.update(cx, |state, cx| {
                state.replace_text_in_range(None, "A🌊", w, cx);
                state.replace_and_mark_text_in_range(None, "zhong", None, w, cx);
                state.replace_and_mark_text_in_range(None, "zhongwen", None, w, cx);
                state.replace_text_in_range(None, "中文", w, cx);
                assert_eq!(state.value().as_str(), "A🌊中文");
                state.replace_and_mark_text_in_range(None, "中文", Some(1..2), w, cx);
                assert_eq!(state.selected_text_range(false, w, cx).unwrap().range, 6..7);
                state.replace_and_mark_text_in_range(None, "x", None, w, cx);
                assert_eq!(state.marked_text_range(w, cx), Some(5..6));
                state.replace_and_mark_text_in_range(None, "", None, w, cx);
                assert_eq!(state.value().as_str(), "A🌊中文");
            })
        });
    }
    #[gpui::test]
    fn wayland_preedit_anchor(cx: &mut TestAppContext) {
        use super::{Root, Workspace};
        cx.update(gpui_component::init);
        let mut view = None;
        let (_, cx) = cx.add_window_view(|w, cx| {
            let app = cx.new(|cx| Workspace::with_markdown(w, cx));
            view = Some(app.clone());
            Root::new(app, w, cx)
        });
        let view = view.unwrap();
        cx.update(|w, cx| {
            let editor = view.read(cx).editor.clone();
            editor.update(cx, |s, cx| {
                s.replace_text_in_range(None, "A🌊", w, cx);
                s.replace_and_mark_text_in_range(None, "zhong", None, w, cx);
            });
        });
        cx.run_until_parked();
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                let dir = tempfile::tempdir().unwrap();
                let path = dir.path().join("preedit.md");
                fs::write(&path, "原文").unwrap();
                app.path = Some(path.clone());
                assert!(app.save(false, None, cx).is_err());
                assert_eq!(fs::read_to_string(path).unwrap(), "原文");
                app.editor.update(cx, |s, cx| {
                    let start = s.marked_text_range(w, cx).unwrap().start;
                    // GPUI's Wayland backend asks for the start of the preedit.
                    let bounds = s
                        .bounds_for_range(start..start, Default::default(), w, cx)
                        .unwrap();
                    assert!(bounds.size.width >= gpui::px(1.));
                    assert!(bounds.size.height > gpui::px(0.));
                });
            })
        });
    }
    #[gpui::test]
    fn workspace_preview(cx: &mut TestAppContext) {
        use super::{Command, Format, Root, Workspace};
        cx.update(gpui_component::init);
        let mut workspace = None;
        let (_, cx) = cx.add_window_view(|w, cx| {
            let view = cx.new(|cx| Workspace::with_markdown(w, cx));
            workspace = Some(view.clone());
            Root::new(view, w, cx)
        });
        let view = workspace.unwrap();
        let pane = cx.debug_bounds("paper-scroll").unwrap();
        let first = cx.debug_bounds("md-block-0").unwrap();
        assert!(pane.contains(&first.center()));
        assert!(cx.debug_bounds("page-box").is_none());
        assert!(cx.debug_bounds("page-number").is_none());
        assert!(cx.debug_bounds("icon-tabler/player-play").is_none());
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                assert!(app.images.is_empty() && app.preview.is_none() && !app.busy);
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
            let v = cx.new(|cx| Workspace::with_markdown(w, cx));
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
        advance(cx, 0);
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                assert!(app.timer.is_none() && app.preview.is_none() && !app.busy);
                assert!(!app.flow.anchors().is_empty());
                app.load(None, Format::Typst, "= Example".into(), w, cx);
            })
        });
        advance(cx, 0);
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
