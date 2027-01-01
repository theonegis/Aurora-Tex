//! Writing helpers: cross-format inline formatting, structured snippets, visual table grid,
//! floating selection toolbar, command palette, word statistics, and tab/file utilities.
pub mod objects;
mod paragraph;
use super::*;
use crate::{
    header::glyph,
    view::{column, row, spacer},
};
use gpui::prelude::FluentBuilder;
use gpui_component::{tooltip::Tooltip, Sizable};
use paragraph::{Marker, ALIGNMENTS, BULLETS, NUMBERS};

pub struct TablePicker {
    fields: [Entity<InputState>; 2],
    hover: Option<(usize, usize)>,
    error: Option<String>,
    _events: Vec<Subscription>,
}

impl TablePicker {
    fn size(&self, cx: &App) -> Option<(usize, usize)> {
        let [rows, cols] = self
            .fields
            .each_ref()
            .map(|f| f.read(cx).value().parse::<usize>().unwrap_or(0));
        objects::valid_size(rows, cols).then_some((rows, cols))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InlineFormat {
    Bold,
    Italic,
    Code,
    Math,
    Link,
    Comment,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BlockSnippet {
    Heading(u8),
    MathBlock,
    CodeBlock,
    Quote,
    List(Marker),
    Align(paragraph::Alignment),
    CrossRef,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WordStats {
    pub chars: usize,
    pub chars_no_space: usize,
    pub cjk: usize,
    pub latin_words: usize,
    pub words: usize,
    pub lines: usize,
    pub paragraphs: usize,
    pub reading_minutes: usize,
}

pub struct PaletteState {
    pub query: Entity<InputState>,
    pub _sub: Subscription,
}

#[derive(Clone, Copy)]
pub struct TabMenu {
    pub doc_id: usize,
    pub position: Point<Pixels>,
}

fn is_cjk(c: char) -> bool {
    matches!(
        c as u32,
        0x3040..=0x30FF // Hiragana & Katakana
            | 0x3400..=0x4DBF // CJK Extension A
            | 0x4E00..=0x9FFF // CJK Unified Ideographs
            | 0xAC00..=0xD7AF // Hangul Syllables
            | 0xF900..=0xFAFF // CJK Compatibility Ideographs
            | 0x20000..=0x2A6DF // CJK Extension B
    )
}

pub fn count_words(text: &str) -> WordStats {
    let mut chars = 0;
    let mut chars_no_space = 0;
    let mut cjk = 0;
    let mut latin_words = 0;
    let mut in_word = false;
    for ch in text.chars() {
        chars += 1;
        if !ch.is_whitespace() {
            chars_no_space += 1;
        }
        if is_cjk(ch) {
            cjk += 1;
            if in_word {
                in_word = false;
            }
        } else if ch.is_alphanumeric() || ch == '_' {
            if !in_word {
                latin_words += 1;
                in_word = true;
            }
        } else {
            in_word = false;
        }
    }
    let words: usize = cjk + latin_words;
    let lines = if text.is_empty() {
        0
    } else {
        text.lines().count()
    };
    let paragraphs = text
        .split("\n\n")
        .filter(|block| !block.trim().is_empty())
        .count();
    let reading_minutes = if words == 0 { 0 } else { words.div_ceil(300) };
    WordStats {
        chars,
        chars_no_space,
        cjk,
        latin_words,
        words,
        lines,
        paragraphs,
        reading_minutes,
    }
}

pub fn format_inline(format: Format, kind: InlineFormat, selected: &str) -> (String, usize, usize) {
    if kind == InlineFormat::Comment {
        let out = toggle_comment(format, selected);
        let len = out.len();
        return (out, 0, len);
    }
    let (prefix, suffix) = match (format, kind) {
        (Format::Markdown, InlineFormat::Bold) => ("**", "**"),
        (Format::Typst, InlineFormat::Bold) => ("*", "*"),
        (Format::Latex, InlineFormat::Bold) => (r"\textbf{", "}"),

        (Format::Markdown, InlineFormat::Italic) => ("*", "*"),
        (Format::Typst, InlineFormat::Italic) => ("_", "_"),
        (Format::Latex, InlineFormat::Italic) => (r"\emph{", "}"),

        (Format::Markdown | Format::Typst, InlineFormat::Code) => ("`", "`"),
        (Format::Latex, InlineFormat::Code) => (r"\texttt{", "}"),

        (_, InlineFormat::Math) => ("$", "$"),

        (Format::Markdown, InlineFormat::Link) => ("[", "](https://)"),
        (Format::Typst, InlineFormat::Link) => ("#link(\"https://\")[", "]"),
        (Format::Latex, InlineFormat::Link) => (r"\href{https://}{", "}"),

        (_, InlineFormat::Comment) => unreachable!(),
    };
    let mut out = String::with_capacity(prefix.len() + selected.len() + suffix.len());
    out.push_str(prefix);
    out.push_str(selected);
    out.push_str(suffix);
    (out, prefix.len(), prefix.len() + selected.len())
}

fn toggle_comment(format: Format, text: &str) -> String {
    match format {
        Format::Latex | Format::Typst => {
            let marker = if format == Format::Latex { "% " } else { "// " };
            let bare = marker.trim_end();
            let lines: Vec<&str> = text.split('\n').collect();
            let all_commented = lines
                .iter()
                .all(|l| l.trim().is_empty() || l.trim_start().starts_with(bare));
            lines
                .into_iter()
                .map(|line| {
                    if all_commented {
                        if let Some(pos) = line.find(bare) {
                            let rest = &line[pos + bare.len()..];
                            let trimmed = rest.strip_prefix(' ').unwrap_or(rest);
                            format!("{}{}", &line[..pos], trimmed)
                        } else {
                            line.to_string()
                        }
                    } else if line.trim().is_empty() {
                        line.to_string()
                    } else {
                        format!("{marker}{line}")
                    }
                })
                .collect::<Vec<_>>()
                .join("\n")
        }
        Format::Markdown => {
            let trimmed = text.trim();
            if trimmed.starts_with("<!--") && trimmed.ends_with("-->") {
                trimmed[4..trimmed.len() - 3].trim().to_string()
            } else {
                format!("<!-- {text} -->")
            }
        }
    }
}

fn relative_path(base_dir: &Path, target: &Path) -> PathBuf {
    let base_parts: Vec<_> = base_dir.components().collect();
    let target_parts: Vec<_> = target.components().collect();
    let mut common = 0;
    while common < base_parts.len()
        && common < target_parts.len()
        && base_parts[common] == target_parts[common]
    {
        common += 1;
    }
    if common == 0 {
        return target.to_path_buf();
    }
    let mut rel = PathBuf::new();
    for _ in common..base_parts.len() {
        rel.push("..");
    }
    for part in &target_parts[common..] {
        rel.push(part);
    }
    rel
}

pub fn block_snippet(format: Format, kind: BlockSnippet) -> &'static str {
    match (format, kind) {
        (Format::Markdown, BlockSnippet::Heading(1)) => "# 标题\n",
        (Format::Markdown, BlockSnippet::Heading(2)) => "## 小节标题\n",
        (Format::Markdown, BlockSnippet::Heading(_)) => "### 子标题\n",
        (Format::Typst, BlockSnippet::Heading(1)) => "= 标题\n",
        (Format::Typst, BlockSnippet::Heading(2)) => "== 小节标题\n",
        (Format::Typst, BlockSnippet::Heading(_)) => "=== 子标题\n",
        (Format::Latex, BlockSnippet::Heading(1)) => "\\section{标题}\n",
        (Format::Latex, BlockSnippet::Heading(2)) => "\\subsection{小节标题}\n",
        (Format::Latex, BlockSnippet::Heading(_)) => "\\subsubsection{子标题}\n",

        (Format::Markdown, BlockSnippet::MathBlock) => "$$\nE = mc^2\n$$\n",
        (Format::Typst, BlockSnippet::MathBlock) => "$ E = m c^2 $\n",
        (Format::Latex, BlockSnippet::MathBlock) => {
            "\\begin{equation}\n  E = mc^2\n\\end{equation}\n"
        }

        (Format::Markdown, BlockSnippet::CodeBlock) => "```\n代码内容\n```\n",
        (Format::Typst, BlockSnippet::CodeBlock) => "```text\n代码内容\n```\n",
        (Format::Latex, BlockSnippet::CodeBlock) => {
            "\\begin{verbatim}\n代码内容\n\\end{verbatim}\n"
        }

        (Format::Markdown, BlockSnippet::Quote) => "> 引用内容\n",
        (Format::Typst, BlockSnippet::Quote) => "#quote(block: true)[\n  引用内容\n]\n",
        (Format::Latex, BlockSnippet::Quote) => "\\begin{quote}\n  引用内容\n\\end{quote}\n",

        (_, BlockSnippet::List(_) | BlockSnippet::Align(_)) => unreachable!(),
        (Format::Markdown, BlockSnippet::CrossRef) => "[@label]",
        (Format::Typst, BlockSnippet::CrossRef) => "@label",
        (Format::Latex, BlockSnippet::CrossRef) => r"\ref{label}",
    }
}

pub fn reveal_in_file_manager(path: &Path) -> anyhow::Result<()> {
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .args(["-R"])
            .arg(path)
            .spawn()?;
        Ok(())
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(format!("/select,{}", path.display()))
            .spawn()?;
        Ok(())
    }
    #[cfg(target_os = "linux")]
    {
        let dir = if path.is_dir() {
            path
        } else {
            path.parent().unwrap_or(path)
        };
        std::process::Command::new("xdg-open").arg(dir).spawn()?;
        Ok(())
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        let _ = path;
        anyhow::bail!("当前平台暂不支持打开文件管理器")
    }
}

fn launch_external(path: &Path) -> anyhow::Result<()> {
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open").arg(path).spawn()?;
        Ok(())
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/c", "start", ""])
            .arg(path)
            .spawn()?;
        Ok(())
    }
    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open").arg(path).spawn()?;
        Ok(())
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        let _ = path;
        anyhow::bail!("当前平台暂不支持外部打开")
    }
}

#[derive(Clone)]
struct PaletteEntry {
    label: String,
    hint: String,
    icon: &'static str,
    cmd: Command,
}

impl Workspace {
    pub fn apply_inline(&mut self, kind: InlineFormat, w: &mut Window, cx: &mut Context<Self>) {
        self.panels[1] = true;
        self.preferences = false;
        let format = self.format;
        self.editor.update(cx, |e, cx| {
            let range = e.selected_byte_range();
            let value = e.value();
            let selected = value.get(range.clone()).unwrap_or("");
            let (replacement, sel_start, sel_end) = format_inline(format, kind, selected);
            let start = range.start;
            e.replace(replacement, w, cx);
            if sel_start <= sel_end {
                e.select_bytes((start + sel_start)..(start + sel_end), w, cx);
            }
            e.focus(w, cx);
        });
    }

    pub fn insert_text_snippet(&mut self, text: String, w: &mut Window, cx: &mut Context<Self>) {
        self.panels[1] = true;
        self.preferences = false;
        self.editor.update(cx, |e, cx| {
            e.replace(text, w, cx);
            e.focus(w, cx);
        });
    }

    pub fn open_external_pdf(&mut self, cx: &mut Context<Self>) -> anyhow::Result<()> {
        let dir = std::env::temp_dir().join("aurora-tex-preview");
        fs::create_dir_all(&dir)?;
        let out_path = dir.join(format!("preview-{}.pdf", self.id));
        if self.format == Format::Markdown {
            let text = self.editor.read(cx).value().to_string();
            let style = markdown::Style::new(&self.settings, &self.fonts);
            let bytes = markdown::pdf(&text, &style)?;
            write_atomic(&out_path, &bytes)?;
            launch_external(&out_path)?;
            self.status = "已在系统阅读器中打开 PDF".into();
        } else {
            let preview = self
                .preview
                .as_ref()
                .ok_or_else(|| anyhow::anyhow!("请先编译预览"))?;
            write_atomic(&out_path, &preview.pdf)?;
            launch_external(&out_path)?;
            self.status = "已在系统阅读器中打开 PDF".into();
        }
        Ok(())
    }

    pub fn create_project_file(
        &mut self,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> anyhow::Result<()> {
        let mut dialog = rfd::FileDialog::new()
            .add_filter(
                "LaTeX / Typst / Markdown / BibTeX",
                &["tex", "typ", "md", "bib"],
            )
            .set_file_name("chapter.tex");
        if let Some(root) = &self.project.folder {
            dialog = dialog.set_directory(root);
        }
        let Some(path) = dialog.save_file() else {
            return Ok(());
        };
        let initial = match Format::detect(&path) {
            Some(Format::Latex) => "% 新建章节\n\\section{标题}\n",
            Some(Format::Typst) => "= 标题\n",
            Some(Format::Markdown) => "# 标题\n",
            None => "",
        };
        write_atomic(&path, initial.as_bytes())?;
        self.project.refresh()?;
        if Format::detect(&path).is_some() {
            self.open(path, w, cx)?;
        } else {
            self.refresh_library(cx);
        }
        Ok(())
    }

    pub fn fit_page_zoom(&mut self, w: &Window) {
        let Some((_, aspect)) = self.images.get(self.page) else {
            self.zoom = 100;
            return;
        };
        let available_w = (self.preview_width(w) - 32.).max(80.);
        let available_h = (f32::from(self.paper_scroll.bounds().size.height) - 24.).max(80.);
        let fit_zoom = ((available_h / (*aspect).max(0.05) / available_w) * 100.)
            .round()
            .clamp(50., 220.) as i32;
        if (self.zoom - fit_zoom).abs() <= 2 {
            self.zoom = 100;
        } else {
            self.zoom = fit_zoom;
        }
    }

    pub fn open_palette(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let query = cx.new(|cx| {
            InputState::new(w, cx)
                .placeholder(self.tr("输入命令、文档或章节标题…"))
                .validate(|s, _| !s.contains(['\r', '\n']))
        });
        let sub = cx.subscribe_in(&query, w, |app, _, event: &InputEvent, w, cx| match event {
            InputEvent::Change => cx.notify(),
            InputEvent::PressEnter { .. } => app.handle(Command::PaletteSubmit, w, cx),
            _ => {}
        });
        query.read(cx).focus_handle(cx).focus(w);
        self.palette = Some(PaletteState { query, _sub: sub });
    }

    fn palette_entries(&self, query: &str) -> Vec<PaletteEntry> {
        use Command::*;
        let q = query.trim().to_lowercase();
        let mut items = Vec::new();
        let mut push = |label: &str, hint: &str, icon: &'static str, cmd: Command| {
            if !self.command_available(cmd) {
                return;
            }
            if q.is_empty() || label.to_lowercase().contains(&q) || hint.to_lowercase().contains(&q)
            {
                items.push(PaletteEntry {
                    label: label.to_string(),
                    hint: hint.to_string(),
                    icon,
                    cmd,
                });
            }
        };
        let mac = cfg!(target_os = "macos");
        push(
            self.tr("新建文稿"),
            if mac { "⌘N" } else { "Ctrl+N" },
            "tabler/file-plus",
            NewMenu,
        );
        push(
            self.tr("打开文件"),
            if mac { "⌘O" } else { "Ctrl+O" },
            "tabler/folder-open",
            Open,
        );
        if self.active.is_none() {
            push(self.tr("打开文件夹"), "", "tabler/folder-open", Folder);
        }
        push(
            self.tr("保存"),
            if mac { "⌘S" } else { "Ctrl+S" },
            "tabler/device-floppy",
            Save(false),
        );
        push(
            self.tr("导出 PDF"),
            if mac { "⇧⌘E" } else { "Ctrl+Shift+E" },
            "tabler/file-download",
            Export,
        );
        push(
            self.tr("系统阅读器打开 PDF"),
            "",
            "tabler/external-link",
            OpenExternalPdf,
        );
        push(
            self.tr("立即编译"),
            if mac { "⌘↵" } else { "Ctrl+Enter" },
            "tabler/player-play",
            Build,
        );
        push(
            self.tr("AI 写作"),
            if mac { "⇧⌘I" } else { "Ctrl+Shift+I" },
            "tabler/sparkles",
            Ai(ai::Action::Toggle),
        );
        push(
            self.tr("专注写作"),
            "F8",
            "tabler/arrows-maximize",
            FocusMode,
        );
        push(
            self.tr("交换编辑与预览位置"),
            "",
            "tabler/switch-horizontal",
            SwapPanes,
        );
        push(
            self.tr("适配整页 / 宽度"),
            "",
            "tabler/viewport-wide",
            FitPage,
        );
        push(self.tr("恢复 100%"), "", "tabler/search", ResetZoom);
        push(
            self.tr("插入表格"),
            "3×3",
            "tabler/table",
            InsertTable(3, 3),
        );
        push(self.tr("插入图片"), "", "tabler/photo", InsertImage);
        push(self.tr("通过 DOI 引用"), "", "tabler/book", InsertDoi);
        push(
            self.tr("文献库"),
            "",
            "tabler/book",
            Tab(crate::Tab::Library),
        );
        push(
            self.tr("无序列表"),
            "",
            "tabler/list-tree",
            InsertBlock(BlockSnippet::List(Marker::Disc)),
        );
        push(
            self.tr("有序列表"),
            "",
            "tabler/list-numbers",
            InsertBlock(BlockSnippet::List(Marker::Decimal)),
        );
        if self
            .active
            .as_ref()
            .is_some_and(|d| d.format != Format::Markdown)
        {
            for (style, label) in ALIGNMENTS {
                push(
                    self.tr(label),
                    "",
                    "tabler/article",
                    InsertBlock(BlockSnippet::Align(style)),
                );
            }
        }
        push(self.tr("公式与符号"), "", "tabler/math-function", Math);
        push(
            self.tr("可视化公式"),
            "",
            "tabler/math-function",
            VisualMath,
        );
        push(
            self.tr("加粗"),
            if mac { "⌘B" } else { "Ctrl+B" },
            "tabler/bold",
            FormatInline(InlineFormat::Bold),
        );
        push(
            self.tr("斜体"),
            if mac { "⌘I" } else { "Ctrl+I" },
            "tabler/italic",
            FormatInline(InlineFormat::Italic),
        );
        push(
            self.tr("切换注释"),
            if mac { "⌘/" } else { "Ctrl+/" },
            "tabler/message-code",
            FormatInline(InlineFormat::Comment),
        );
        push(self.tr("字数统计"), "", "tabler/info-circle", StatsPopover);
        push(
            self.tr("项目搜索"),
            if mac { "⇧⌘F" } else { "Ctrl+Shift+F" },
            "tabler/list-search",
            Tab(sidebar::Tab::Search),
        );
        push(
            self.tr("文献库"),
            "",
            "tabler/book",
            Tab(sidebar::Tab::Library),
        );
        push(
            self.tr("编译问题"),
            "",
            "tabler/alert-circle",
            Tab(sidebar::Tab::Issues),
        );
        push(self.tr("切换护眼纸张"), "", "tabler/moon", ToggleEyeCare);
        push(
            self.tr("设置"),
            if mac { "⌘," } else { "Ctrl+," },
            "tabler/settings",
            Preferences,
        );
        for doc in self.documents() {
            if doc.id != self.id {
                let name = doc.name(self);
                push(
                    &name,
                    self.tr("切换标签"),
                    "tabler/file-text",
                    SelectDoc(doc.id),
                );
            }
        }
        for h in self.active.iter().flat_map(|doc| &doc.headings) {
            push(
                &h.title,
                &format!("{} {}", self.tr("行"), h.line + 1),
                "tabler/list-tree",
                Jump(h.line),
            );
        }
        items.truncate(14);
        items
    }

    pub fn submit_palette(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(p) = &self.palette else { return };
        let query = p.query.read(cx).value().to_string();
        let Some(first) = self.palette_entries(&query).into_iter().next() else {
            return;
        };
        self.dismiss(w, cx);
        self.handle(first.cmd, w, cx);
    }

    pub fn selection_format_bar(&self, cx: &Context<Self>) -> Option<Stateful<Div>> {
        let range = self.editor.read(cx).selected_byte_range();
        if range.is_empty() {
            return None;
        }
        let value = self.editor.read(cx).value();
        let selected = value.get(range).unwrap_or("");
        if selected.is_empty() {
            return None;
        }
        let count = selected.chars().count();
        let hover = self.hover_fill();
        let press = self.active_fill();
        let dark = self.style_settings().dark();
        let mut bar = row()
            .id("selection-format-bar")
            .debug_selector(|| "selection-format-bar".into())
            // A click must reach this bar without moving the caret underneath it.
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, w, cx| {
                w.prevent_default();
                cx.stop_propagation();
            })
            .absolute()
            .top(px(8.))
            .right(px(14.))
            .h(px(32.))
            .px(px(5.))
            .gap(px(2.))
            .rounded(px(9.))
            .bg(self.elevated())
            .border_1()
            .border_color(rgba(if dark { 0xffffff22 } else { 0x00000018 }))
            .shadow_lg();
        for (i, (icon, tip, kind)) in [
            ("tabler/bold", "加粗", InlineFormat::Bold),
            ("tabler/italic", "斜体", InlineFormat::Italic),
            ("tabler/code", "行内代码", InlineFormat::Code),
            ("tabler/math-function", "行内公式", InlineFormat::Math),
            ("tabler/link", "超链接", InlineFormat::Link),
            ("tabler/message-code", "切换注释", InlineFormat::Comment),
        ]
        .into_iter()
        .enumerate()
        {
            let label = self.tr(tip);
            bar = bar.child(
                row()
                    .id(("fmt-bar", i))
                    .size(px(24.))
                    .rounded(px(6.))
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |v| v.bg(hover))
                    .active(move |v| v.bg(press))
                    .tooltip(move |w, cx| Tooltip::new(label).build(w, cx))
                    .child(glyph(icon, 16., self.icon_ink()))
                    .on_click(cx.listener(move |app, _, w, cx| {
                        app.handle(Command::FormatInline(kind), w, cx)
                    })),
            );
        }
        bar = bar
            .when(self.settings.ai.enabled, |bar| {
                bar.child(div().w(px(1.)).h(px(14.)).mx(px(3.)).bg(self.line()))
                    .child(
                        row()
                            .id("selection-ai")
                            .debug_selector(|| "selection-ai".into())
                            .size(px(24.))
                            .rounded(px(6.))
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |v| v.bg(hover))
                            .active(move |v| v.bg(press))
                            .tooltip({
                                let label = self.tr("AI 写作");
                                move |w, cx| Tooltip::new(label).build(w, cx)
                            })
                            .child(glyph("tabler/sparkles", 17., self.settings.header_accent()))
                            .on_click(cx.listener(|app, _, w, cx| {
                                app.handle(Command::Ai(ai::Action::Open), w, cx)
                            })),
                    )
            })
            .child(
                div()
                    .pr_1()
                    .text_xs()
                    .text_color(self.muted_ink())
                    .child(format!("{count}")),
            );
        Some(bar)
    }

    pub fn insert_open(&self) -> bool {
        self.table_picker.is_some() || self.insertion.is_some()
    }

    pub fn open_insert_menu(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let editor = self.editor.read(cx);
        let source = editor.value();
        let selection = &source[editor.selected_byte_range()];
        let (rows, cols) = if selection.contains(['\t', '\n']) {
            (
                selection.lines().count().max(1),
                selection
                    .lines()
                    .map(|line| line.split('\t').count())
                    .max()
                    .unwrap_or(1),
            )
        } else {
            (3, 3)
        };
        let mut events = Vec::new();
        let fields = [rows, cols].map(|value| {
            let field = cx.new(|cx| {
                InputState::new(w, cx)
                    .default_value(value.to_string())
                    .validate(|s, _| s.bytes().all(|b| b.is_ascii_digit()))
            });
            events.push(
                cx.subscribe_in(
                    &field,
                    w,
                    |app, field, event: &InputEvent, w, cx| match event {
                        InputEvent::Focus => field.update(cx, |input, cx| {
                            input.select_bytes(0..input.value().len(), w, cx)
                        }),
                        InputEvent::Change => {
                            if let Some(picker) = &mut app.table_picker {
                                picker.error = None;
                                picker.hover = None;
                            }
                            cx.notify();
                        }
                        InputEvent::PressEnter { .. } => app.submit_table_size(None, w, cx),
                        _ => {}
                    },
                ),
            );
            field
        });
        self.table_picker = Some(TablePicker {
            fields,
            hover: None,
            error: None,
            _events: events,
        });
        self.panels[1] = true;
        self.preferences = false;
    }

    fn submit_table_size(
        &mut self,
        grid: Option<(usize, usize)>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(picker) = &self.table_picker else {
            return;
        };
        let Some((rows, cols)) = grid.or_else(|| picker.size(cx)) else {
            return;
        };
        if let Err(err) = self.open_table(rows, cols, w, cx) {
            if let Some(picker) = &mut self.table_picker {
                picker.error = Some(err.to_string());
            }
        }
        cx.notify();
    }

    pub fn insert_panel(&self, picker: &TablePicker, cx: &Context<Self>) -> Div {
        let hover = self.hover_fill();
        let accent = self.style_settings().header_accent();
        let heading = |label| {
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(self.muted_ink())
                .child(self.tr(label))
        };
        let section = |label, controls: Div| column().gap_1().child(heading(label)).child(controls);

        let mut insert = column().flex_1().gap_1().child(heading("插入"));
        for (ri, pair) in [
            [
                ("tabler/math-function", "可视化公式", Command::VisualMath),
                (
                    "tabler/math-function",
                    "独立公式",
                    Command::InsertBlock(BlockSnippet::MathBlock),
                ),
            ],
            [
                ("tabler/photo", "插入图片", Command::InsertImage),
                (
                    "tabler/link",
                    "交叉引用",
                    Command::InsertBlock(BlockSnippet::CrossRef),
                ),
            ],
            [
                ("tabler/book", "参考文献", Command::Tab(Tab::Library)),
                ("tabler/link", "通过 DOI 引用", Command::InsertDoi),
            ],
            [
                (
                    "tabler/code",
                    "代码块",
                    Command::InsertBlock(BlockSnippet::CodeBlock),
                ),
                (
                    "tabler/blockquote",
                    "引用块",
                    Command::InsertBlock(BlockSnippet::Quote),
                ),
            ],
        ]
        .into_iter()
        .enumerate()
        {
            insert = insert.child(row().gap_1().children(pair.into_iter().enumerate().map(
                |(ci, (icon, label, cmd))| {
                    row()
                        .id(("ins-b", ri * 2 + ci))
                        .debug_selector(move || format!("insert-item-{ri}-{ci}"))
                        .flex_1()
                        .min_w_0()
                        .h(px(31.))
                        .px_2()
                        .gap(px(6.))
                        .rounded_md()
                        .bg(self.well())
                        .border_1()
                        .border_color(self.line())
                        .text_xs()
                        .cursor_pointer()
                        .hover(move |v| v.bg(hover))
                        .child(glyph(icon, 15., self.icon_ink()))
                        .child(div().truncate().child(self.tr(label)))
                        .on_click(cx.listener(move |app, _, w, cx| app.handle(cmd, w, cx)))
                },
            )));
        }

        let choice = |id: &'static str, i: usize, cmd| {
            row()
                .id((id, i))
                .debug_selector(move || format!("{id}-{i}"))
                .flex_1()
                .h(px(31.))
                .justify_center()
                .cursor_pointer()
                .hover(move |v| v.bg(hover))
                .on_click(cx.listener(move |app, _, w, cx| app.handle(cmd, w, cx)))
        };
        let inline = [
            ("tabler/bold", "加粗", InlineFormat::Bold),
            ("tabler/italic", "斜体", InlineFormat::Italic),
            ("tabler/code", "代码", InlineFormat::Code),
            ("tabler/math-function", "公式", InlineFormat::Math),
            ("tabler/link", "链接", InlineFormat::Link),
            ("tabler/message-code", "注释", InlineFormat::Comment),
        ];
        let inline_row = self.choice_grid(
            inline.len(),
            inline
                .into_iter()
                .enumerate()
                .map(|(i, (icon, tip, kind))| {
                    let tip = self.tr(tip);
                    choice("ins-inline", i, Command::FormatInline(kind))
                        .tooltip(move |w, cx| Tooltip::new(tip).build(w, cx))
                        .child(glyph(icon, 15., self.icon_ink()))
                }),
        );
        let headings = ["一级标题", "二级标题", "三级标题"];
        let h_row = self.choice_grid(
            headings.len(),
            headings.into_iter().enumerate().map(|(i, tip)| {
                let tip = self.tr(tip);
                choice(
                    "ins-h",
                    i,
                    Command::InsertBlock(BlockSnippet::Heading(i as u8 + 1)),
                )
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .tooltip(move |w, cx| Tooltip::new(tip).build(w, cx))
                .child(format!("H{}", i + 1))
            }),
        );
        let mut format = column()
            .flex_1()
            .gap_3()
            .child(section("文字格式", inline_row))
            .child(section("标题级别", h_row));
        if self.format == Format::Markdown {
            let lists = [("有序列表", Marker::Decimal), ("无序列表", Marker::Disc)];
            format = format.child(section(
                "列表",
                self.choice_grid(
                    2,
                    lists.into_iter().enumerate().map(|(i, (label, style))| {
                        choice(
                            "list-style",
                            i,
                            Command::InsertBlock(BlockSnippet::List(style)),
                        )
                        .text_xs()
                        .child(self.tr(label))
                    }),
                ),
            ));
        } else {
            let align = self.choice_grid(
                ALIGNMENTS.len(),
                ALIGNMENTS
                    .into_iter()
                    .enumerate()
                    .map(|(i, (style, label))| {
                        choice("align", i, Command::InsertBlock(BlockSnippet::Align(style)))
                            .text_xs()
                            .child(self.tr(label))
                    }),
            );
            format = format.child(section("段落对齐", align));
            for (id, label, choices) in [
                ("numbers", "有序列表", NUMBERS.as_slice()),
                ("bullets", "无序列表", BULLETS.as_slice()),
            ] {
                let styles = self.choice_grid(
                    choices.len(),
                    choices.iter().enumerate().map(|(i, &(style, label))| {
                        choice(id, i, Command::InsertBlock(BlockSnippet::List(style)))
                            .text_sm()
                            .child(label)
                    }),
                );
                format = format.child(section(label, styles));
            }
            format = format.justify_between();
        }

        let manual = picker.size(cx);
        let shown = picker.hover.or(manual);
        let mut grid = column().gap(px(3.));
        for r in 1..=5usize {
            let mut tr = row().gap(px(3.));
            for c in 1..=6usize {
                let lit = shown
                    .is_some_and(|(rows, cols)| rows <= 5 && cols <= 6 && r <= rows && c <= cols);
                tr = tr.child(
                    div()
                        .id(("tbl-cell", r * 10 + c))
                        .debug_selector(move || format!("table-{r}-{c}"))
                        .flex_1()
                        .h(px(20.))
                        .rounded(px(4.))
                        .border_1()
                        .border_color(if lit { accent } else { self.line() })
                        .bg(if lit { self.tint() } else { self.well() })
                        .cursor_pointer()
                        .on_hover(cx.listener(move |app, hovered, _, cx| {
                            if let Some(picker) = &mut app.table_picker {
                                if *hovered {
                                    picker.hover = Some((r, c));
                                } else if picker.hover == Some((r, c)) {
                                    picker.hover = None;
                                }
                                cx.notify();
                            }
                        }))
                        .on_click(cx.listener(move |app, _, w, cx| {
                            app.submit_table_size(Some((r, c)), w, cx)
                        })),
                );
            }
            grid = grid.child(tr);
        }
        let dimensions = row()
            .gap_2()
            .mt_1()
            .text_xs()
            .children(picker.fields.iter().enumerate().map(|(i, field)| {
                let name = if i == 0 { "table-rows" } else { "table-cols" };
                row()
                    .gap_1()
                    .min_w_0()
                    .flex_1()
                    .child(if self.style_settings().english {
                        ["Rows", "Cols"][i]
                    } else {
                        ["行数", "列数"][i]
                    })
                    .child(
                        div()
                            .debug_selector(move || name.into())
                            .min_w_0()
                            .flex_1()
                            .child(Input::new(field).small().tab_index(i as isize)),
                    )
            }))
            .child(
                row()
                    .id("table-next")
                    .debug_selector(|| "table-next".into())
                    .rounded_md()
                    .h(px(28.))
                    .px_2()
                    .bg(self.tint())
                    .text_color(accent)
                    .child(self.tr("下一步"))
                    .when_else(
                        manual.is_some(),
                        |v| {
                            v.cursor_pointer().hover(move |v| v.bg(hover)).on_click(
                                cx.listener(|app, _, w, cx| app.submit_table_size(None, w, cx)),
                            )
                        },
                        |v| v.opacity(0.45),
                    ),
            );
        insert = insert
            .child(
                row()
                    .mt_2()
                    .child(heading("插入表格"))
                    .child(spacer())
                    .when_some(shown, |v, (r, c)| {
                        v.child(
                            div()
                                .text_xs()
                                .text_color(accent)
                                .child(format!("{r} × {c}")),
                        )
                    }),
            )
            .child(grid)
            .child(dimensions);
        let error = picker
            .error
            .as_deref()
            .or_else(|| manual.is_none().then_some(self.tr(objects::SIZE_ERROR)));
        div()
            .flex()
            .tab_group()
            .p_3()
            .gap_4()
            .child(insert.when_some(error, |v, msg| {
                v.child(
                    div()
                        .text_xs()
                        .text_color(rgb(0xcd492f))
                        .child(msg.to_owned()),
                )
            }))
            .child(format)
    }

    pub fn palette_panel(&self, cx: &Context<Self>) -> Div {
        let Some(p) = &self.palette else {
            return column();
        };
        let query = p.query.read(cx).value().to_string();
        let entries = self.palette_entries(&query);
        let hover = self.hover_fill();
        let tint = self.tint();
        let mut list = column()
            .id("palette-list")
            .gap(px(2.))
            .max_h(px(340.))
            .overflow_y_scroll();
        if entries.is_empty() {
            list = list.child(
                div()
                    .py_6()
                    .text_center()
                    .text_sm()
                    .text_color(self.muted_ink())
                    .child(self.tr("没有匹配的命令")),
            );
        } else {
            for (i, entry) in entries.into_iter().enumerate() {
                let cmd = entry.cmd;
                list = list.child(
                    row()
                        .id(("pal-item", i))
                        .h(px(34.))
                        .px_2()
                        .gap_2()
                        .rounded(px(7.))
                        .cursor_pointer()
                        .when_else(i == 0, |v| v.bg(tint), |v| v.hover(move |v| v.bg(hover)))
                        .child(glyph(entry.icon, 16., self.icon_ink()))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_sm()
                                .child(entry.label),
                        )
                        .when(!entry.hint.is_empty(), |v| {
                            v.child(
                                div()
                                    .text_xs()
                                    .text_color(self.muted_ink())
                                    .child(entry.hint),
                            )
                        })
                        .on_click(cx.listener(move |app, _, w, cx| {
                            app.dismiss(w, cx);
                            app.handle(cmd, w, cx);
                        })),
                );
            }
        }
        column()
            .p_2()
            .gap_2()
            .child(
                row()
                    .px_2()
                    .h(px(36.))
                    .gap_2()
                    .rounded(px(8.))
                    .bg(self.well())
                    .border_1()
                    .border_color(self.line())
                    .child(glyph("tabler/prompt", 16., self.muted_ink()))
                    .child(div().flex_1().min_w_0().child(Input::new(&p.query))),
            )
            .child(list)
    }

    pub fn stats_popover(&self, cx: &Context<Self>) -> Div {
        let value = self.editor.read(cx).value();
        let all = count_words(&value);
        let sel_range = self.editor.read(cx).selected_byte_range();
        let selected = (!sel_range.is_empty())
            .then(|| value.get(sel_range))
            .flatten()
            .filter(|s| !s.is_empty())
            .map(count_words);

        let stat_row = |label: &'static str, num: String| {
            row()
                .justify_between()
                .text_xs()
                .child(div().text_color(self.muted_ink()).child(self.tr(label)))
                .child(div().font_weight(FontWeight::SEMIBOLD).child(num))
        };
        let mut body = column()
            .p_3()
            .gap_2()
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.tr("字数统计")),
            )
            .child(div().h(px(1.)).bg(self.line()));
        if let Some(sel) = selected {
            body = body
                .child(stat_row("已选字词", sel.words.to_string()))
                .child(stat_row("已选字符", sel.chars.to_string()))
                .child(div().h(px(1.)).bg(self.line()));
        }
        body.child(stat_row("总字词", all.words.to_string()))
            .child(stat_row("中文字数", all.cjk.to_string()))
            .child(stat_row("英文词数", all.latin_words.to_string()))
            .child(stat_row("字符数（含空格）", all.chars.to_string()))
            .child(stat_row(
                "字符数（不含空格）",
                all.chars_no_space.to_string(),
            ))
            .child(stat_row("段落数", all.paragraphs.to_string()))
            .child(stat_row("行数", all.lines.to_string()))
            .child(stat_row(
                "预计阅读",
                format!("{} {}", all.reading_minutes, self.tr("分钟")),
            ))
    }

    pub fn tab_context_menu(&self, menu: TabMenu, cx: &Context<Self>) -> Div {
        let doc = self.documents().find(|d| d.id == menu.doc_id);
        let has_path = doc.is_some_and(|d| d.path.is_some());
        let has_others = self.documents().count() > 1;
        let hover = self.hover_fill();
        let mut items = column().p_1().gap(px(2.)).min_w(px(176.));
        let rows: Vec<(&'static str, &'static str, bool, Command)> = vec![
            ("tabler/file-pencil", "重命名", true, Command::Rename),
            (
                "tabler/copy",
                "复制路径",
                has_path,
                Command::CopyDocPath(menu.doc_id),
            ),
            (
                "tabler/folder-open",
                "在访达中显示",
                has_path,
                Command::RevealDoc(menu.doc_id),
            ),
            ("tabler/x", "关闭标签", true, Command::CloseDoc(menu.doc_id)),
            (
                "tabler/trash",
                "关闭其他标签",
                has_others,
                Command::CloseOtherDocs(menu.doc_id),
            ),
            (
                "tabler/circle-x",
                "关闭所有标签",
                true,
                Command::CloseAllDocs,
            ),
        ];
        for (i, (icon, label, enabled, cmd)) in rows.into_iter().enumerate() {
            items = items.child(
                row()
                    .id(("tab-ctx", i))
                    .debug_selector(move || format!("tab-ctx-{i}"))
                    .h(px(30.))
                    .px_2()
                    .gap_2()
                    .rounded(px(6.))
                    .text_sm()
                    .when(!enabled, |v| v.opacity(0.4))
                    .when(enabled, |v| {
                        v.cursor_pointer()
                            .hover(move |v| v.bg(hover))
                            .on_click(cx.listener(move |app, _, w, cx| app.handle(cmd, w, cx)))
                    })
                    .child(glyph(icon, 15., self.icon_ink()))
                    .child(self.tr(label)),
            );
        }
        items
    }
}

#[cfg(test)]
mod tests {
    use super::{count_words, format_inline, relative_path, Format, InlineFormat};
    use std::path::Path;

    #[test]
    fn word_stats_mixed_script() {
        let s = count_words("你好 AuroraTex 世界!\n\nThis is a test.");
        assert_eq!(s.cjk, 4);
        assert_eq!(s.latin_words, 5);
        assert_eq!(s.words, 9);
        assert_eq!(s.paragraphs, 2);
        assert_eq!(s.lines, 3);
        assert_eq!(s.reading_minutes, 1);
    }

    #[test]
    fn inline_formatting_and_comments() {
        assert_eq!(
            format_inline(Format::Markdown, InlineFormat::Bold, "hi"),
            ("**hi**".into(), 2, 4)
        );
        assert_eq!(
            format_inline(Format::Typst, InlineFormat::Italic, "hi"),
            ("_hi_".into(), 1, 3)
        );
        assert_eq!(
            format_inline(Format::Latex, InlineFormat::Bold, "hi"),
            (r"\textbf{hi}".into(), 8, 10)
        );
        let commented = format_inline(Format::Latex, InlineFormat::Comment, "a\nb").0;
        assert_eq!(commented, "% a\n% b");
        let uncommented = format_inline(Format::Latex, InlineFormat::Comment, &commented).0;
        assert_eq!(uncommented, "a\nb");
        let md_comment = format_inline(Format::Markdown, InlineFormat::Comment, "note").0;
        assert_eq!(md_comment, "<!-- note -->");
        assert_eq!(
            format_inline(Format::Markdown, InlineFormat::Comment, &md_comment).0,
            "note"
        );
    }

    #[test]
    fn tables_and_relative_images() {
        let doc = Path::new("/tmp/paper/chapters/intro.tex");
        let img = Path::new("/tmp/paper/figures/plot.png");
        assert_eq!(
            relative_path(doc.parent().unwrap(), img),
            Path::new("../figures/plot.png")
        );
    }
}
