//! Short-lived insert dialogs. Only confirmation can change the document.
use super::*;
use crate::library::doi::Lookup;
use gpui_component::scroll::Scrollbar;
use std::ops::Range;

pub(super) const SIZE_ERROR: &str = "请输入 1–50 行、1–20 列。";

pub(super) fn valid_size(rows: usize, cols: usize) -> bool {
    (1..=50).contains(&rows) && (1..=20).contains(&cols)
}

const CELL_GAP: f32 = 4.;

// The scroll container tracks whole rows. Reveal only the focused column on Tab.
fn reveal_cell(scroll: &ScrollHandle, index: usize, cols: usize) {
    let Some(row) = scroll.bounds_for_item(index / cols) else {
        return;
    };
    let view = scroll.bounds();
    let step = (row.size.width + px(CELL_GAP)) / cols as f32;
    let left = row.left() + step * (index % cols) as f32;
    let right = left + step - px(CELL_GAP);
    let offset = scroll.offset();
    scroll.set_offset(point(
        offset.x.max(view.left() - left).min(view.right() - right),
        offset
            .y
            .max(view.top() - row.top())
            .min(view.bottom() - row.bottom()),
    ));
}

pub struct Insertion {
    doc: usize,
    source: SharedString,
    range: Range<usize>,
    pub object: Object,
    pub error: Option<String>,
}

pub enum Object {
    Table {
        cols: usize,
        cells: Vec<Entity<InputState>>,
        scroll: ScrollHandle,
        _focus: Vec<Subscription>,
        header: bool,
        caption: Entity<InputState>,
    },
    Image {
        file: PathBuf,
        width: usize,
        caption: Entity<InputState>,
    },
    Doi(Lookup),
}

// Keep byte offsets intact so preamble edits can be made in the original source.
pub(crate) fn latex_code(source: &str) -> String {
    let mut result = String::with_capacity(source.len());
    for line in source.split_inclusive('\n') {
        let mut escaped = false;
        let stop = line
            .bytes()
            .position(|c| {
                let comment = c == b'%' && !escaped;
                escaped = c == b'\\' && !escaped;
                comment
            })
            .unwrap_or(line.len());
        result.push_str(&line[..stop]);
        if stop < line.len() {
            let tail = &line[stop..];
            result.push_str(&" ".repeat(tail.trim_end_matches('\n').len()));
            if tail.ends_with('\n') {
                result.push('\n');
            }
        }
    }
    result
}

pub(crate) fn has_package(code: &str, name: &str) -> bool {
    static PACKAGES: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"\\(?:usepackage|RequirePackage)\s*(?:\[[^\]]*\]\s*)?\{([^{}]+)\}")
            .unwrap()
    });
    let preamble = code
        .split_once(r"\begin{document}")
        .map_or(code, |(s, _)| s);
    PACKAGES
        .captures_iter(preamble)
        .any(|c| c[1].split(',').any(|p| p.trim() == name))
}

pub(super) fn document_body(code: &str) -> Range<usize> {
    let begin = r"\begin{document}";
    let Some(start) = code.find(begin).map(|i| i + begin.len()) else {
        return 0..code.len();
    };
    let end = code[start..]
        .find(r"\end{document}")
        .map_or(code.len(), |n| start + n);
    start..end
}

pub(super) fn body_range(body: &Range<usize>, range: Range<usize>) -> anyhow::Result<Range<usize>> {
    if range.is_empty() {
        let pos = range.start.clamp(body.start, body.end);
        return Ok(pos..pos);
    }
    anyhow::ensure!(
        range.start >= body.start && range.end <= body.end,
        "请在正文中选择插入位置。"
    );
    Ok(range)
}

fn literal(format: Format, text: &str) -> String {
    match format {
        Format::Latex => library::doi::tex_text(text),
        Format::Typst
            if !text.is_empty()
                && text.trim() == text
                && text.chars().all(|c| c.is_alphanumeric() || c == ' ') =>
        {
            text.to_owned()
        }
        Format::Typst => format!("#text({})", serde_json::to_string(text).unwrap()),
        Format::Markdown => text.replace('|', r"\|"),
    }
}

fn table(
    format: Format,
    cols: usize,
    cells: &[String],
    header: bool,
    booktabs: bool,
    caption: &str,
) -> String {
    let caption = if caption.is_empty() {
        String::new()
    } else {
        literal(format, caption)
    };
    let mut text = match format {
        Format::Latex => format!(
            "\\begin{{table}}[htbp]\n  \\centering\n{}  \\begin{{tabular}}{{{}}}\n    {}\n",
            if caption.is_empty() {
                String::new()
            } else {
                format!("  \\caption{{{caption}}}\n")
            },
            "l".repeat(cols),
            if booktabs { r"\toprule" } else { r"\hline" }
        ),
        Format::Typst => format!("#table(\n  columns: {cols},\n"),
        Format::Markdown => String::new(),
    };
    for (r, row) in cells.chunks(cols).enumerate() {
        let head = r == 0 && header;
        let parts = row
            .iter()
            .map(|cell| {
                let label = literal(format, cell);
                match format {
                    Format::Latex if head => format!("\\textbf{{{label}}}"),
                    Format::Typst if head => format!("[*{label}*]"),
                    Format::Typst => format!("[{label}]"),
                    _ => label,
                }
            })
            .collect::<Vec<_>>();
        match format {
            Format::Latex => {
                text.push_str(&format!("    {} {}\n", parts.join(" & "), r"\\"));
                if head && cells.len() > cols {
                    text.push_str(if booktabs {
                        "    \\midrule\n"
                    } else {
                        "    \\hline\n"
                    });
                }
            }
            Format::Typst => text.push_str(&format!("  {},\n", parts.join(", "))),
            Format::Markdown => {
                text.push_str(&format!("| {} |\n", parts.join(" | ")));
                if r == 0 {
                    text.push_str(&format!("|{}\n", " --- |".repeat(cols)));
                }
            }
        }
    }
    match format {
        Format::Latex => text.push_str(&format!(
            "    {}\n  \\end{{tabular}}\n\\end{{table}}\n",
            if booktabs { r"\bottomrule" } else { r"\hline" }
        )),
        Format::Typst if !caption.is_empty() => {
            text = format!(
                "#figure(\n  {},\n  caption: [{caption}],\n)\n",
                text[1..].replace('\n', "\n  ") + ")"
            );
        }
        Format::Typst => text.push_str(")\n"),
        Format::Markdown => {}
    }
    text
}

fn image_path(format: Format, doc: Option<&Path>, file: &Path) -> Option<String> {
    let base = doc.and_then(Path::parent);
    let path = base.map_or_else(|| file.to_owned(), |dir| relative_path(dir, file));
    let shown = path.to_string_lossy().replace('\\', "/");
    let outside = format == Format::Typst && !base.is_some_and(|dir| file.starts_with(dir));
    let unsafe_tex =
        format == Format::Latex && shown.contains(['#', '%', '{', '}', '~', '^', '"', '\n']);
    (!outside && !unsafe_tex).then_some(shown)
}

fn portable_path(format: Format, doc: Option<&Path>, file: &Path) -> anyhow::Result<String> {
    if let Some(path) = image_path(format, doc, file) {
        return Ok(path);
    }
    let dir = doc
        .and_then(Path::parent)
        .ok_or_else(|| anyhow::anyhow!("请先保存文稿。"))?;
    let ext = file
        .extension()
        .and_then(|s| s.to_str())
        .filter(|s| s.chars().all(|ch| ch.is_ascii_alphanumeric()))
        .ok_or_else(|| anyhow::anyhow!("无法识别图片格式。"))?;
    // A unique, non-overwriting sibling keeps the file inside Typst's sandbox.
    let mut tmp = tempfile::Builder::new()
        .prefix("figure-")
        .suffix(&format!(".{ext}"))
        .tempfile_in(dir)?;
    std::io::copy(&mut fs::File::open(file)?, &mut tmp)?;
    let (_, saved) = tmp.keep()?;
    Ok(saved.file_name().unwrap().to_string_lossy().into_owned())
}

fn image_source(format: Format, shown: &str, width: usize, caption: &str) -> String {
    let label = literal(format, caption);
    match format {
        Format::Markdown => format!(
            "![{}](<{}>)\n",
            label.replace(']', r"\]"),
            shown.replace('>', "%3E")
        ),
        Format::Typst => {
            let path = serde_json::to_string(shown).unwrap();
            let caption = if caption.is_empty() {
                String::new()
            } else {
                format!(", caption: [{label}]")
            };
            format!("#figure(image({path}, width: {width}%){caption})\n")
        }
        Format::Latex => {
            let caption = if caption.is_empty() {
                String::new()
            } else {
                format!("  \\caption{{{label}}}\n")
            };
            format!("\\begin{{figure}}[htbp]\n  \\centering\n  \\includegraphics[width={:.2}\\linewidth]{{{shown}}}\n{caption}\\end{{figure}}\n",width as f32/100.)
        }
    }
}

impl Workspace {
    pub fn start_insert(&mut self, object: Object, cx: &App) {
        self.panels[1] = true;
        self.preferences = false;
        self.table_picker = None;
        self.insertion = Some(Insertion {
            doc: self.id,
            source: self.editor.read(cx).value(),
            range: self.editor.read(cx).selected_byte_range(),
            object,
            error: None,
        });
    }

    pub fn open_table(
        &mut self,
        rows: usize,
        cols: usize,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(valid_size(rows, cols), "{}", self.tr(SIZE_ERROR));
        let editor = self.editor.read(cx);
        let source = editor.value();
        let text = &source[editor.selected_byte_range()];
        let mut values = vec![String::new(); rows * cols];
        for (r, line) in text.lines().enumerate() {
            for (c, cell) in line.split('\t').enumerate() {
                anyhow::ensure!(
                    r < rows && c < cols,
                    "{}",
                    self.tr("所选数据超出表格范围，请选择更大的表格。")
                );
                values[r * cols + c] = cell.to_owned();
            }
        }
        let cells = values
            .into_iter()
            .map(|s| cx.new(|cx| InputState::new(w, cx).default_value(s)))
            .collect::<Vec<_>>();
        let scroll = ScrollHandle::new();
        let focus = cells
            .iter()
            .enumerate()
            .map(|(index, cell)| {
                let scroll = scroll.clone();
                cx.subscribe(cell, move |_, _, event: &InputEvent, cx| {
                    if matches!(event, InputEvent::Focus) {
                        reveal_cell(&scroll, index, cols);
                        cx.notify();
                    }
                })
            })
            .collect();
        cells[0].read(cx).focus_handle(cx).focus(w);
        let caption = cx.new(|cx| InputState::new(w, cx).placeholder(self.tr("表题（可选）")));
        self.start_insert(
            Object::Table {
                caption,
                cols,
                cells,
                scroll,
                _focus: focus,
                header: true,
            },
            cx,
        );
        Ok(())
    }

    pub fn insert_image_dialog(
        &mut self,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> anyhow::Result<()> {
        let extensions: &[&str] = match self.format {
            Format::Latex => &["png", "jpg", "jpeg", "pdf"],
            Format::Typst => &["png", "jpg", "jpeg", "svg", "webp", "gif"],
            Format::Markdown => &["png", "jpg", "jpeg", "svg", "webp", "gif", "pdf"],
        };
        if self.format == Format::Typst && self.path.is_none() {
            self.save(false, None, cx)?;
            if self.path.is_none() {
                return Ok(());
            }
        }
        if let Some(file) = rfd::FileDialog::new()
            .add_filter(self.tr("图片"), extensions)
            .pick_file()
        {
            let caption = cx.new(|cx| InputState::new(w, cx).placeholder(self.tr("图注（可选）")));
            caption.read(cx).focus_handle(cx).focus(w);
            self.start_insert(
                Object::Image {
                    file: file.canonicalize()?,
                    width: 80,
                    caption,
                },
                cx,
            );
        }
        Ok(())
    }

    fn commit_insert(&mut self, w: &mut Window, cx: &mut Context<Self>) -> anyhow::Result<()> {
        let Some(d) = &self.insertion else {
            return Ok(());
        };
        let e = self.editor.read(cx);
        anyhow::ensure!(
            d.doc == self.id && e.value() == d.source && !e.is_composing(),
            "{}",
            self.tr("文稿已变化，请重新插入。")
        );
        let mut source = d.source.to_string();
        let code = (self.format == Format::Latex).then(|| latex_code(&source));
        let mut range = if let Some(code) = &code {
            body_range(&document_body(code), d.range.clone())?
        } else {
            d.range.clone()
        };
        let mut extra = 0;
        let replacement = match &d.object {
            Object::Table {
                cols,
                cells,
                header,
                caption,
                ..
            } => {
                anyhow::ensure!(
                    !caption.read(cx).is_composing()
                        && !cells.iter().any(|cell| cell.read(cx).is_composing()),
                    "{}",
                    self.tr("请先完成输入法选词。")
                );
                let values = cells
                    .iter()
                    .map(|e| e.read(cx).value().to_string())
                    .collect::<Vec<_>>();
                table(
                    self.format,
                    *cols,
                    &values,
                    *header,
                    code.as_ref().is_some_and(|s| has_package(s, "booktabs")),
                    caption.read(cx).value().trim(),
                )
            }
            Object::Image {
                file,
                width,
                caption,
            } => {
                anyhow::ensure!(
                    !caption.read(cx).is_composing(),
                    "{}",
                    self.tr("请先完成输入法选词。")
                );
                range.start = range.end;
                let base = self.project.target(self.path.as_deref());
                let path = portable_path(self.format, base, file)?;
                image_source(self.format, &path, *width, caption.read(cx).value().trim())
            }
            Object::Doi(lookup) => {
                let (text, cursor) = lookup.commit(self, &source, range.clone(), cx)?;
                self.replace_insert(text, cursor, w, cx);
                self.refresh_library(cx);
                return Ok(());
            }
        };
        let mut snippet = String::new();
        if range.start > 0 && !source[..range.start].ends_with('\n') {
            snippet.push('\n');
        }
        snippet.push_str(&replacement);
        if source.contains("\r\n") {
            snippet = snippet.replace('\n', "\r\n");
        }
        source.replace_range(range.clone(), &snippet);
        if let Some(code) =
            code.filter(|s| matches!(d.object, Object::Image { .. }) && !has_package(s, "graphicx"))
        {
            if let Some(i) = code.find(r"\begin{document}") {
                let package = if source.contains("\r\n") {
                    "\\usepackage{graphicx}\r\n"
                } else {
                    "\\usepackage{graphicx}\n"
                };
                source.insert_str(i, package);
                extra = package.len();
            }
        }
        self.replace_insert(source, range.start + snippet.len() + extra, w, cx);
        Ok(())
    }

    fn replace_insert(
        &mut self,
        source: String,
        cursor: usize,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.editor.update(cx, |e, cx| {
            e.replace_document(&source, w, cx);
            e.select_bytes(cursor..cursor, w, cx);
        });
        self.dismiss(w, cx);
    }

    pub fn object_panel(&self, d: &Insertion, cx: &Context<Self>) -> Div {
        let title = match d.object {
            Object::Table { .. } => "插入表格",
            Object::Image { .. } => "插入图片",
            Object::Doi(_) => "通过 DOI 引用",
        };
        let mut body = column().p_4().gap_3().tab_group().child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .child(self.tr(title)),
        );
        let mut ready = true;
        let mut action = "插入";
        match &d.object {
            Object::Table {
                cols,
                cells,
                header,
                caption,
                scroll,
                ..
            } => {
                let line = self.line();
                let top = row()
                    .child(format!("{} × {}", cells.len() / cols, cols))
                    .child(spacer())
                    .when(self.format != Format::Markdown, |v| {
                        v.child(
                            row()
                                .id("table-header")
                                .cursor_pointer()
                                .text_sm()
                                .child(glyph(
                                    if *header {
                                        "tabler/circle-check"
                                    } else {
                                        "tabler/circle-x"
                                    },
                                    16.,
                                    self.settings.header_accent(),
                                ))
                                .child(self.tr("首行为表头"))
                                .on_click(cx.listener(|app, _, _, cx| {
                                    if let Some(Insertion {
                                        object: Object::Table { header, .. },
                                        ..
                                    }) = &mut app.insertion
                                    {
                                        *header = !*header;
                                        cx.notify();
                                    }
                                })),
                        )
                    });
                body = body
                    .child(top)
                    .child(
                        div()
                            .relative()
                            .w_full()
                            .child(
                                column()
                                    .id("table-data")
                                    .debug_selector(|| "table-data".into())
                                    .max_h(px(228.))
                                    .overflow_scroll()
                                    .track_scroll(scroll)
                                    .gap_1()
                                    .children(cells.chunks(*cols).enumerate().map(|(r, cells)| {
                                        row()
                                            .flex_shrink_0()
                                            .w_full()
                                            .min_w(px(90. * *cols as f32))
                                            .gap(px(CELL_GAP))
                                            .rounded_md()
                                            .when(r == 0 && *header, |v| {
                                                v.bg(self.tint()).font_weight(FontWeight::SEMIBOLD)
                                            })
                                            .children(cells.iter().enumerate().map(|(c, cell)| {
                                                div()
                                                    .debug_selector(move || {
                                                        format!("table-input-{r}-{c}")
                                                    })
                                                    .flex_1()
                                                    .min_w_0()
                                                    .border_1()
                                                    .border_color(line)
                                                    .rounded_md()
                                                    .child(
                                                        Input::new(cell)
                                                            .tab_index((r * cols + c) as isize),
                                                    )
                                            }))
                                    })),
                            )
                            .child(Scrollbar::new(scroll)),
                    )
                    .when(self.format != Format::Markdown, |v| {
                        v.child(Input::new(caption).tab_index(cells.len() as isize))
                    })
                    .child(
                        div()
                            .text_xs()
                            .text_color(self.muted_ink())
                            .child(self.tr("Tab 切换单元格，Esc 取消")),
                    );
            }
            Object::Image {
                file,
                width,
                caption,
            } => {
                body = body.child(
                    div().truncate().text_sm().child(
                        file.file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .into_owned(),
                    ),
                );
                if file.extension().is_some_and(|ext| {
                    ext.eq_ignore_ascii_case("png")
                        || ext.eq_ignore_ascii_case("jpg")
                        || ext.eq_ignore_ascii_case("jpeg")
                }) {
                    body = body.child(
                        row().h(px(140.)).justify_center().child(
                            img(file.clone())
                                .object_fit(ObjectFit::Contain)
                                .h_full()
                                .w(relative(*width as f32 / 100.)),
                        ),
                    );
                }
                if self.format != Format::Markdown {
                    body = body.child(row().child(self.tr("图片宽度")).children(
                        [25, 50, 75, 80, 100].into_iter().map(|n| {
                            row()
                                .id(("fig-width", n))
                                .px_2()
                                .py_1()
                                .text_sm()
                                .rounded_md()
                                .cursor_pointer()
                                .when(n == *width, |v| {
                                    v.bg(self.tint()).text_color(self.settings.header_accent())
                                })
                                .child(format!("{n}%"))
                                .on_click(cx.listener(move |app, _, _, cx| {
                                    if let Some(Insertion {
                                        object: Object::Image { width, .. },
                                        ..
                                    }) = &mut app.insertion
                                    {
                                        *width = n;
                                        cx.notify();
                                    }
                                }))
                        }),
                    ));
                }
                if image_path(self.format, self.project.target(self.path.as_deref()), file)
                    .is_none()
                {
                    body = body.child(
                        div()
                            .text_sm()
                            .child(self.tr("插入时将复制图片到文稿目录。")),
                    );
                }
                body = body.child(Input::new(caption));
            }
            Object::Doi(lookup) => {
                ready = lookup.ready();
                action = "保存并引用";
                body = body.child(self.doi_panel(lookup, cx));
            }
        }
        if let Some(error) = &d.error {
            body = body.child(
                div()
                    .text_sm()
                    .text_color(rgb(0xcd492f))
                    .child(error.clone()),
            );
        }
        body.child(
            row()
                .child(spacer())
                .child(
                    self.button("obj-cancel", "取消", Command::InsertMenu, false, cx)
                        .text_sm(),
                )
                .child(
                    row()
                        .id("insert-apply")
                        .debug_selector(|| "insert-apply".into())
                        .px_3()
                        .py_1()
                        .rounded_md()
                        .bg(self.settings.header_accent())
                        .text_color(rgb(if self.settings.dark() {
                            0x182534
                        } else {
                            0xffffff
                        }))
                        .child(self.tr(action))
                        .when_else(
                            ready,
                            |v| {
                                v.cursor_pointer().on_click(cx.listener(|app, _, w, cx| {
                                    if let Err(error) = app.commit_insert(w, cx) {
                                        let message = app.tr(&format!("{error:#}")).to_owned();
                                        if let Some(d) = &mut app.insertion {
                                            d.error = Some(message);
                                        }
                                    }
                                    cx.notify();
                                }))
                            },
                            |v| v.opacity(0.45),
                        ),
                ),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::prelude::v1::test;
    use gpui::{px, size, TestAppContext};

    #[test]
    fn detects_preamble_and_body_ignoring_comments() {
        let source="% 忽略 \\begin{document}\n\\usepackage{amsmath, graphicx} % \\usepackage{booktabs}\n\\begin{document}\nText \\% % \\end{document}\n\\end{document}\n";
        let code = latex_code(source);
        assert_eq!(code.len(), source.len());
        assert!(has_package(&code, "graphicx"));
        assert!(!has_package(&code, "booktabs"));
        let end = source.len();
        let at = body_range(&document_body(&code), end..end).unwrap().start;
        assert!(source[at..].starts_with("\\end{document}\n"));
        assert!(body_range(&document_body(&code), 0..end).is_err());
    }

    #[test]
    fn tables_and_images_preserve_literal_values() {
        let cells = ["A & B".into(), "50%".into(), "#$".into(), "x_y".into()];
        let tex = table(Format::Latex, 2, &cells, true, false, "Table_1");
        assert!(tex.contains(r"\caption{Table\_1}"));
        assert!(tex.contains(r"\textbf{A \& B} & \textbf{50\%}"));
        assert!(tex.contains(r"\#\$ & x\_y"));
        assert!(tex.contains(r"\hline"));
        let caption = image_source(Format::Latex, "plots/a.png", 75, "a_b");
        assert!(caption.contains(r"width=0.75\linewidth"));
        assert!(caption.contains(r"\caption{a\_b}"));
        assert_eq!(
            table(Format::Markdown, 1, &["a|b".into()], true, false, ""),
            "| a\\|b |\n| --- |\n"
        );
    }

    #[test]
    #[ignore = "requires TeX and Poppler"]
    fn latex_compiles_table_and_image_with_special_characters() {
        let dir = tempfile::tempdir().unwrap();
        let main = dir.path().join("main.tex");
        let file = dir.path().join("figure#1.png");
        fs::copy(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/markdown/clear.png"),
            &file,
        )
        .unwrap();
        assert!(image_path(Format::Latex, Some(&main), &file).is_none());
        let shown = portable_path(Format::Latex, Some(&main), &file).unwrap();
        assert!(!shown.contains('#') && file.exists());
        let table = table(
            Format::Latex,
            2,
            &["A".into(), "B".into(), "a&b".into(), "50%".into()],
            true,
            false,
            "a_b",
        );
        let image = image_source(Format::Latex, &shown, 25, "A & B");
        let source=format!("\\documentclass{{article}}\n\\usepackage{{graphicx}}\n\\begin{{document}}\n{table}{image}\\end{{document}}");
        fs::write(&main, &source).unwrap();
        engine::compile(Format::Latex, source, Some(main), None).unwrap();
    }

    #[test]
    fn typst_compiles_imported_image_and_table() {
        let dir = tempfile::tempdir().unwrap();
        let doc = dir.path().join("main.typ");
        let svg = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/tabler/photo.svg");
        let shown = portable_path(Format::Typst, Some(&doc), &svg).unwrap();
        assert!(shown.starts_with("figure-"));
        let inside = dir.path().join(&shown);
        assert_eq!(fs::read(&inside).unwrap(), fs::read(svg).unwrap());
        assert_eq!(
            portable_path(Format::Typst, Some(&doc), &inside).unwrap(),
            shown
        );
        let text = table(
            Format::Typst,
            2,
            &["#x".into(), "]".into(), "*测试*".into(), "50%".into()],
            true,
            false,
            "Example #1",
        ) + &image_source(Format::Typst, &shown, 50, "Figure [1] #foo");
        engine::compile(Format::Typst, text, Some(doc), None).unwrap();
    }

    #[gpui::test]
    fn custom_table_size_and_keyboard_navigation(cx: &mut TestAppContext) {
        cx.update(gpui_component::init);
        cx.update(crate::bind_workspace_keys);
        let mut view = None;
        let (_, cx) = cx.add_window_view(|w, cx| {
            let app = cx.new(|cx| {
                let mut app = Workspace::new(w, cx);
                app.load(None, Format::Typst, "".into(), w, cx);
                app
            });
            view = Some(app.clone());
            Root::new(app, w, cx)
        });
        let view = view.unwrap();
        // The test window starts inactive, so activate it to exercise focus events.
        cx.deactivate_window();
        cx.run_until_parked();
        cx.update(|w, _| w.activate_window());
        cx.run_until_parked();
        cx.simulate_resize(size(px(940.), px(580.)));
        cx.update(|w, cx| view.update(cx, |app, cx| app.handle(Command::InsertMenu, w, cx)));
        cx.run_until_parked();
        let rows = cx.debug_bounds("table-rows").unwrap();
        let cols = cx.debug_bounds("table-cols").unwrap();
        let next = cx.debug_bounds("table-next").unwrap();
        assert!(
            rows.right() < cols.left() && cols.right() < next.left() && next.bottom() < px(580.)
        );
        let mut bottom = px(0.);
        for target in [
            "ins-inline-0",
            "ins-h-0",
            "align-0",
            "numbers-0",
            "bullets-0",
        ] {
            let bounds = cx.debug_bounds(target).unwrap();
            assert!(
                bounds.left() > next.right() && bounds.top() > bottom && bounds.bottom() < px(580.),
                "{target} {bounds:?}"
            );
            bottom = bounds.bottom();
        }
        cx.simulate_click(rows.center(), Default::default());
        cx.run_until_parked();
        cx.update(|_, cx| {
            assert_eq!(
                view.read(cx).table_picker.as_ref().unwrap().fields[0]
                    .read(cx)
                    .selected_byte_range(),
                0..1
            )
        });
        cx.simulate_input("0");
        cx.simulate_click(next.center(), Default::default());
        cx.simulate_keystrokes("enter");
        cx.update(|_, cx| assert_eq!(view.read(cx).table_picker.as_ref().unwrap().size(cx), None));
        cx.simulate_keystrokes("backspace");
        cx.simulate_input("8");
        cx.simulate_keystrokes("tab");
        cx.simulate_input("9");
        let grid = cx.debug_bounds("table-2-2").unwrap();
        cx.simulate_mouse_move(grid.center(), None, Default::default());
        cx.run_until_parked();
        cx.update(|_, cx| {
            assert_eq!(
                view.read(cx).table_picker.as_ref().unwrap().size(cx),
                Some((8, 9))
            )
        });
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        cx.update(|w, cx| {
            let app = view.read(cx);
            assert!(app.editor.read(cx).value().is_empty());
            let Object::Table { cols, cells, .. } = &app.insertion.as_ref().unwrap().object else {
                panic!("expected table")
            };
            assert_eq!((*cols, cells.len()), (9, 72));
            cells[70].read(cx).focus_handle(cx).focus(w);
        });
        cx.run_until_parked();
        cx.simulate_keystrokes("tab");
        cx.simulate_input("Done");
        cx.run_until_parked();
        let viewport = cx.debug_bounds("table-data").unwrap();
        let last = cx.debug_bounds("table-input-7-8").unwrap();
        assert!(
            viewport.contains(&last.center()),
            "{last:?} outside {viewport:?}"
        );
        let apply = cx.debug_bounds("insert-apply").unwrap();
        assert!(apply.bottom() < px(580.));
        cx.simulate_click(apply.center(), Default::default());
        cx.run_until_parked();
        cx.update(|_, cx| {
            let text = view.read(cx).editor.read(cx).value();
            assert!(
                text.contains("columns: 9,") && text.contains("[Done]"),
                "{text}"
            );
        });
    }

    #[gpui::test]
    fn menu_formats_selection_and_confirms_table_once(cx: &mut TestAppContext) {
        let dir = tempfile::tempdir().unwrap();
        let doc = dir.path().join("paper.typ");
        let old = "One\tTwo\nThree\tFour";
        fs::write(&doc, old).unwrap();
        cx.update(gpui_component::init);
        let mut view = None;
        let (_, cx) = cx.add_window_view(|w, cx| {
            let app = cx.new(|cx| Workspace::new(w, cx));
            view = Some(app.clone());
            Root::new(app, w, cx)
        });
        let view = view.unwrap();
        cx.simulate_resize(size(px(940.), px(580.)));
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                app.open(doc.clone(), w, cx).unwrap();
                app.editor
                    .update(cx, |e, cx| e.select_bytes(0..old.len(), w, cx));
            })
        });
        for target in [
            "numbers-2",
            "bullets-3",
            "bullets-3",
            "table-2-2",
            "insert-apply",
        ] {
            if target != "insert-apply" {
                cx.update(|w, cx| {
                    view.update(cx, |app, cx| app.handle(Command::InsertMenu, w, cx))
                });
            }
            cx.run_until_parked();
            if target == "table-2-2" {
                cx.update(|_, cx| {
                    assert_eq!(
                        view.read(cx).table_picker.as_ref().unwrap().size(cx),
                        Some((2, 2))
                    )
                });
            }
            let bounds = cx
                .debug_bounds(target)
                .unwrap_or_else(|| panic!("missing {target}"));
            assert!(
                bounds.bottom() < px(580.) && bounds.size.width > px(10.),
                "{target}: {bounds:?}"
            );
            cx.simulate_click(bounds.center(), Default::default());
            cx.run_until_parked();
            let value = cx.update(|_, cx| view.read(cx).editor.read(cx).value().to_string());
            match target {
                "numbers-2" => assert!(value.contains("numbering: \"a)\""), "{value}"),
                "bullets-3" if value != old => assert!(
                    value.contains("marker: [–]") && !value.contains("numbering:"),
                    "{value}"
                ),
                "insert-apply" => assert!(
                    value.contains("#table(") && value.contains("Four"),
                    "{value}"
                ),
                _ => assert_eq!(value, old),
            }
        }
        cx.simulate_keystrokes(if cfg!(target_os = "macos") {
            "cmd-z"
        } else {
            "ctrl-z"
        });
        cx.update(|_, cx| assert_eq!(view.read(cx).editor.read(cx).value().as_str(), old));
    }
}
