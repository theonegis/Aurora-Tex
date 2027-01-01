//! DOI metadata is untrusted text. Fetch JSON from fixed registries only and
//! emit our own field allowlist. Never include the source or AI credentials.
use super::*;
use crate::writing::objects::{has_package, latex_code, Insertion, Object};
use anyhow::{ensure, Result};
use serde_json::Value;
use std::{ops::Range, path::Component};

const INVALID: &str = "请输入有效的 DOI 或 doi.org 链接。";
const NETWORK: &str = "查询失败，请检查网络或稍后重试。";
const BAD: &str = "未得到匹配的文献元数据。";
const PATH_ERROR: &str = "请使用文稿目录内的本地 .bib 文件。";

fn normalize(input: &str) -> Option<String> {
    let lower = input.trim().to_ascii_lowercase();
    let doi = [
        "https://doi.org/",
        "http://doi.org/",
        "https://dx.doi.org/",
        "http://dx.doi.org/",
        "doi:",
    ]
    .iter()
    .find_map(|prefix| lower.strip_prefix(prefix))
    .unwrap_or(&lower)
    .trim();
    let (prefix, rest) = doi.strip_prefix("10.")?.split_once('/')?;
    ((4..=9).contains(&prefix.len())
        && prefix.bytes().all(|b| b.is_ascii_digit())
        && !rest.is_empty()
        && doi.len() <= 512
        && rest
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-._;()/:+".contains(&b))
        && !rest.split('/').any(|p| matches!(p, "." | "..")))
    .then(|| doi.to_owned())
}

pub fn tex_text(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '#' | '%' | '&' | '$' | '_' | '{' | '}' => {
                out.push('\\');
                out.push(c);
            }
            '\\' => out.push_str(r"\textbackslash{}"),
            '^' => out.push_str(r"\textasciicircum{}"),
            '~' => out.push_str(r"\textasciitilde{}"),
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

#[derive(Debug)]
struct Record {
    doi: String,
    title: String,
    authors: Vec<String>,
    year: String,
    kind: &'static str,
    fields: Vec<(&'static str, String)>,
}

impl Record {
    fn parse(json: &Value, doi: &str, datacite: bool) -> Option<Self> {
        let data = if datacite {
            &json["data"]["attributes"]
        } else {
            &json["message"]
        };
        let val = |v: &Value| {
            v.as_str()
                .unwrap_or("")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        };
        if normalize(data[if datacite { "doi" } else { "DOI" }].as_str()?)? != doi {
            return None;
        }
        let title = if datacite {
            val(&data["titles"][0]["title"])
        } else {
            val(&data["title"][0])
        };
        if title.is_empty() {
            return None;
        }
        let year = if datacite {
            data["publicationYear"].as_u64()
        } else {
            ["issued", "published-print", "published-online", "published"]
                .iter()
                .find_map(|k| data[*k]["date-parts"][0][0].as_u64())
        }
        .map(|y| y.to_string())
        .unwrap_or_default();
        let authors = data[if datacite { "creators" } else { "author" }]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|p| {
                let family = val(&p[if datacite { "familyName" } else { "family" }]);
                let given = val(&p[if datacite { "givenName" } else { "given" }]);
                let name = if family.is_empty() {
                    val(&p["name"])
                } else if given.is_empty() {
                    family
                } else {
                    format!("{family}, {given}")
                };
                (!name.is_empty()).then_some(name)
            })
            .collect();
        let (kind, container) = match data["type"].as_str() {
            Some("journal-article") => ("article", "journal"),
            Some("proceedings-article") => ("inproceedings", "booktitle"),
            Some("book-chapter") => ("incollection", "booktitle"),
            Some("book" | "monograph") => ("book", "series"),
            _ => ("misc", "howpublished"),
        };
        let fields = vec![
            (container, val(&data["container-title"][0])),
            ("publisher", val(&data["publisher"])),
            ("volume", val(&data["volume"])),
            ("number", val(&data["issue"])),
            ("pages", val(&data["page"])),
        ];
        Some(Self {
            doi: doi.to_owned(),
            title,
            authors,
            year,
            kind,
            fields,
        })
    }

    fn bib(&self, existing: &str) -> Result<(String, Option<String>)> {
        let db = Bibliography::parse(existing)
            .map_err(|_| anyhow::anyhow!("已有 .bib 无法解析，已停止写入。"))?;
        for e in db.iter() {
            if e.get("doi")
                .and_then(|field| normalize(&field.format_verbatim()))
                .as_deref()
                == Some(&self.doi)
            {
                ensure!(
                    e.key
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || b"_-.:".contains(&c)),
                    "引用键包含不支持的字符。"
                );
                return Ok((e.key.clone(), None));
            }
        }
        let mut base = self
            .authors
            .first()
            .map(|x| x.split(',').next().unwrap_or(""))
            .unwrap_or("")
            .chars()
            .filter(|ch| ch.is_ascii_alphabetic())
            .take(25)
            .collect::<String>();
        if base.is_empty() {
            base.push_str("ref");
        }
        base.push_str(&self.year);
        let mut key = base.clone();
        for n in 2.. {
            if db.get(&key).is_none() {
                break;
            }
            key = format!("{base}_{n}");
        }
        let mut bib = format!(
            "@{}{{{},\n  title = {{{{{}}}}},\n",
            self.kind,
            key,
            tex_text(&self.title)
        );
        let authors = self.authors.join(" and ");
        for (field, value) in [("author", &authors), ("year", &self.year)]
            .into_iter()
            .chain(self.fields.iter().map(|(k, v)| (*k, v)))
        {
            if !value.is_empty() {
                bib.push_str(&format!("  {field} = {{{}}},\n", tex_text(value)));
            }
        }
        bib.push_str(&format!("  doi = {{{}}}\n}}\n", self.doi));
        let combined = if existing.is_empty() {
            bib
        } else {
            format!("{existing}\n\n{bib}")
        };
        ensure!(
            Bibliography::parse(&combined).is_ok_and(|b| b.get(&key).is_some()),
            "生成的 BibTeX 无效，已停止写入。"
        );
        Ok((key, Some(combined)))
    }
}

async fn fetch(doi: &str) -> Result<Record, &'static str> {
    let client = reqwest::Client::builder()
        .user_agent("AuroraTex/1.0 (DOI metadata)")
        .redirect_policy(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(12))
        .build()
        .map_err(|_| NETWORK)?;
    for (registry, datacite) in [
        ("https://api.crossref.org/works/", false),
        ("https://api.datacite.org/dois/", true),
    ] {
        let mut res = client
            .get(format!("{registry}{doi}"))
            .send()
            .await
            .map_err(|_| NETWORK)?;
        match res.status().as_u16() {
            404 => continue,
            200 => {}
            429 => return Err("查询过于频繁，请稍后重试。"),
            _ => return Err(NETWORK),
        }
        let mut bytes = vec![];
        while let Some(buf) = res.chunk().await.map_err(|_| NETWORK)? {
            if bytes.len() + buf.len() > 4 * 1024 * 1024 {
                return Err(BAD);
            }
            bytes.extend_from_slice(&buf);
        }
        let data = serde_json::from_slice(&bytes).map_err(|_| BAD)?;
        return Record::parse(&data, doi, datacite).ok_or(BAD);
    }
    Err("找不到该 DOI，请核对后重试。")
}

fn resource(format: Format, source: &str) -> Option<String> {
    let code = match format {
        Format::Latex => latex_code(source),
        Format::Typst => source
            .lines()
            .map(|s| s.split("//").next().unwrap_or(""))
            .collect::<Vec<_>>()
            .join("\n"),
        Format::Markdown => return None,
    };
    let name = super::bibliography_names(format, &code).next()?.to_string();
    Some(if format == Format::Latex && !name.ends_with(".bib") {
        format!("{name}.bib")
    } else {
        name
    })
}
fn bib_target(root: &Path, name: &str) -> Result<PathBuf> {
    ensure!(
        name.ends_with(".bib")
            && Path::new(name)
                .components()
                .all(|c| matches!(c, Component::Normal(_) | Component::CurDir)),
        PATH_ERROR
    );
    let path = root.join(name);
    ensure!(
        path.parent()
            .unwrap()
            .canonicalize()?
            .starts_with(root.canonicalize()?),
        PATH_ERROR
    );
    if let Ok(meta) = fs::symlink_metadata(&path) {
        ensure!(meta.is_file() && meta.len() <= 16 * 1024 * 1024, PATH_ERROR);
    }
    Ok(path)
}

fn link(
    format: Format,
    source: &str,
    range: Range<usize>,
    key: &str,
    chapter: bool,
) -> Result<(String, usize)> {
    let citation = match format {
        Format::Latex => format!("\\cite{{{key}}}"),
        Format::Typst => format!("#cite(<{key}>)"),
        Format::Markdown => format!("[@{key}]"),
    };
    let mut cursor = range.start + citation.len();
    let mut out = source.to_owned();
    out.replace_range(range, &citation);
    if chapter {
        return Ok((out, cursor));
    }
    let linked = resource(format, source).is_some();
    match format {
        Format::Typst if !linked => {
            ensure!(
                !source.contains("#bibliography"),
                "请检查已有的参考文献声明。"
            );
            out.push_str("\n\n#bibliography(\"references.bib\")\n");
        }
        Format::Latex => {
            let code = latex_code(source);
            let biblatex = has_package(&code, "biblatex") || code.contains(r"\addbibresource");
            if biblatex && !linked {
                let at = code
                    .find(r"\begin{document}")
                    .ok_or_else(|| anyhow::anyhow!("请先补全 LaTeX 文稿结构。"))?;
                let line = "\\addbibresource{references.bib}\n";
                out.insert_str(at, line);
                if at <= cursor {
                    cursor += line.len();
                }
            }
            let mut footer = String::new();
            if biblatex && !code.contains(r"\printbibliography") {
                footer.push_str("\n\\printbibliography\n");
            }
            if !biblatex && !linked {
                if !code.contains(r"\bibliographystyle") {
                    footer.push_str("\n\\bibliographystyle{plain}\n");
                }
                footer.push_str("\n\\bibliography{references}\n");
            }
            if !footer.is_empty() {
                let at = latex_code(&out)
                    .find(r"\end{document}")
                    .unwrap_or(out.len());
                out.insert_str(at, &footer);
                if at < cursor {
                    cursor += footer.len();
                }
            }
        }
        _ => {}
    }
    Ok((out, cursor))
}

pub struct Lookup {
    input: Entity<InputState>,
    task: Option<Task<()>>,
    record: Option<Record>,
    path: PathBuf,
    chapter: bool,
    _events: Subscription,
}
impl Lookup {
    pub fn ready(&self) -> bool {
        self.record.is_some()
    }
    pub fn commit(
        &self,
        app: &Workspace,
        source: &str,
        mut range: Range<usize>,
        cx: &App,
    ) -> Result<(String, usize)> {
        let record = self.record.as_ref().ok_or_else(|| anyhow::anyhow!(BAD))?;
        ensure!(
            normalize(&self.input.read(cx).value()).as_deref() == Some(&record.doi),
            INVALID
        );
        let dir = app
            .project
            .target(app.path.as_deref())
            .and_then(Path::parent)
            .ok_or_else(|| anyhow::anyhow!(PATH_ERROR))?;
        let name = self
            .path
            .strip_prefix(dir)?
            .to_str()
            .ok_or_else(|| anyhow::anyhow!(PATH_ERROR))?;
        let file = bib_target(dir, name)?;
        ensure!(!self.input.read(cx).is_composing(), "请先完成输入法选词。");
        let existing = if file.try_exists()? {
            Some(fs::read_to_string(&file)?)
        } else {
            None
        };
        let (key, updated) = record.bib(existing.as_deref().unwrap_or(""))?;
        if normalize(&source[range.clone()]).as_deref() != Some(&record.doi) {
            range.start = range.end;
        }
        let result = link(app.format, source, range, &key, self.chapter)?;
        if let Some(updated) = updated {
            if let Some(old) = existing {
                recovery::save_unchanged(&file, &old, &updated)?;
            } else {
                let mut tmp = tempfile::NamedTempFile::new_in(file.parent().unwrap())?;
                tmp.write_all(updated.as_bytes())?;
                tmp.persist_noclobber(&file)?;
            }
        }
        Ok(result)
    }
}

impl Workspace {
    pub fn open_doi(&mut self, w: &mut Window, cx: &mut Context<Self>) -> Result<()> {
        if self.path.is_none() {
            self.save(false, None, cx)?;
        }
        let Some(file) = self.project.target(self.path.as_deref()) else {
            return Ok(());
        };
        let chapter = self.path.as_deref() != Some(file);
        let editor = self.editor.read(cx);
        let source = editor.value();
        let name = if chapter {
            let main = if let Some(doc) = self.documents().find(|d| d.path.as_deref() == Some(file))
            {
                doc.editor.read(cx).value().to_string()
            } else {
                fs::read_to_string(file)?
            };
            resource(self.format, &main)
                .ok_or_else(|| anyhow::anyhow!("请先在主文件中添加参考文献。"))?
        } else {
            resource(self.format, &source).unwrap_or_else(|| "references.bib".to_string())
        };
        let path = bib_target(file.parent().unwrap(), &name)?;
        let initial = normalize(&source[editor.selected_byte_range()]).unwrap_or_default();
        let input = cx.new(|cx| {
            InputState::new(w, cx)
                .placeholder("10.… / https://doi.org/…")
                .default_value(initial)
        });
        let events = cx.subscribe(&input, |app, _, event: &InputEvent, cx| match event {
            InputEvent::Change => {
                if let Some(Insertion {
                    object: Object::Doi(d),
                    error,
                    ..
                }) = &mut app.insertion
                {
                    d.record = None;
                    d.task = None;
                    *error = None;
                    cx.notify();
                }
            }
            InputEvent::PressEnter { .. } => app.query_doi(cx),
            _ => {}
        });
        input.read(cx).focus_handle(cx).focus(w);
        self.start_insert(
            Object::Doi(Lookup {
                input,
                task: None,
                record: None,
                path,
                chapter,
                _events: events,
            }),
            cx,
        );
        Ok(())
    }
    fn query_doi(&mut self, cx: &mut Context<Self>) {
        let invalid = self.tr(INVALID);
        let Some(Insertion {
            object: Object::Doi(d),
            error,
            ..
        }) = &mut self.insertion
        else {
            return;
        };
        d.record = None;
        *error = None;
        if d.task.is_some() {
            return;
        }
        let Some(doi) = normalize(&d.input.read(cx).value()) else {
            *error = Some(invalid.to_owned());
            cx.notify();
            return;
        };
        d.task = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async_compat::Compat::new(async move { fetch(&doi).await }))
                .await;
            let _ = this.update(cx, |app, cx| {
                let err = result.as_ref().err().map(|s| app.tr(s).to_owned());
                if let Some(Insertion {
                    object: Object::Doi(d),
                    error,
                    ..
                }) = &mut app.insertion
                {
                    d.task = None;
                    d.record = result.ok();
                    *error = err;
                    cx.notify();
                }
            });
        }));
        cx.notify();
    }

    pub fn doi_panel(&self, d: &Lookup, cx: &Context<Self>) -> Div {
        let mut body = column()
            .gap_2()
            .child(
                row()
                    .child(div().flex_1().min_w_0().child(Input::new(&d.input)))
                    .child(
                        row()
                            .id("query-doi")
                            .debug_selector(|| "query-doi".into())
                            .cursor_pointer()
                            .rounded_md()
                            .px_3()
                            .py_1()
                            .bg(self.tint())
                            .text_color(self.settings.header_accent())
                            .child(self.tr(if d.task.is_some() {
                                "查询中…"
                            } else {
                                "查询"
                            }))
                            .on_click(cx.listener(|app, _, _, cx| app.query_doi(cx))),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(self.muted_ink())
                    .child(self.tr("只向 Crossref 或 DataCite 查询 DOI，不发送文稿。")),
            )
            .child(div().text_sm().child(d.path.display().to_string()));
        if let Some(r) = &d.record {
            body = body.child(
                column()
                    .gap_1()
                    .p_3()
                    .bg(self.well())
                    .rounded_md()
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(r.title.clone()),
                    )
                    .child(div().text_sm().truncate().child(r.authors.join(" · ")))
                    .child(div().text_sm().child(format!("{}   {}", r.year, r.doi))),
            );
        }
        body
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::prelude::v1::test;
    use gpui::{px, size, TestAppContext};
    fn sample() -> Record {
        Record::parse(&serde_json::json!({"message":{
            "DOI":"10.1234/ABC","title":["R&D at 20%"],"author":[{"family":"Jones","given":"Amy"}],
            "issued":{"date-parts":[[2025]]},"type":"journal-article","container-title":["Example Journal"]
        }}),"10.1234/abc",false).unwrap()
    }

    #[test]
    fn metadata_is_safe_unique_and_reusable() {
        for input in [
            " doi:10.1234/ABC ",
            "https://doi.org/10.1234/abc",
            "10.1234/abc",
        ] {
            assert_eq!(normalize(input).as_deref(), Some("10.1234/abc"));
        }
        for value in [
            "https://evil.example/10.1234/abc",
            "10.1234/../../x",
            "10.1234/title?key=x",
            "10.1234/x}",
        ] {
            assert!(normalize(value).is_none());
        }
        let record = sample();
        let (key, first) = record.bib("@misc{Jones2025, title={Old}}").unwrap();
        assert_eq!(key, "Jones2025_2");
        let first = first.unwrap();
        assert!(first.contains(r"R\&D at 20\%"));
        assert_eq!(record.bib(&first).unwrap(), (key, None));
        assert!(record.bib("@broken{").is_err());
        assert!(!tex_text(r"\input{secrets}").contains(r"\input{"));
        let data = serde_json::json!({"data":{"attributes":{"doi":"10.1234/abc","titles":[{"title":"Dataset"}],"publicationYear":2020,"creators":[{"name":"Lab"}]}}});
        let data = Record::parse(&data, "10.1234/abc", true).unwrap();
        assert_eq!(data.year, "2020");
        assert_eq!(data.authors, ["Lab"]);
    }
    #[test]
    fn bibliography_links_once_and_protects_paths() {
        assert_eq!(resource(Format::Typst,"// #bibliography(\"ignore.bib\")\n#bibliography(\n  \"sub/lib.bib\", style: \"ieee\")").as_deref(),Some("sub/lib.bib"));
        assert_eq!(
            resource(
                Format::Latex,
                "Text % \\bibliography{old}\n\\bibliography{refs/first,second}"
            )
            .as_deref(),
            Some("refs/first.bib")
        );
        let dir = tempfile::tempdir().unwrap();
        assert!(bib_target(dir.path(), "../escape.bib").is_err());
        assert!(bib_target(dir.path(), "manuscript.tex").is_err());
        for (format,source,footer) in [(Format::Typst,"Notes",r#"#bibliography("references.bib")"#),
            (Format::Latex,"\\documentclass{article}\n\\begin{document}\nNotes\n\\end{document}",r"\bibliography{references}"),
            (Format::Latex,"\\documentclass{article}\n\\usepackage{biblatex}\n\\begin{document}\nNotes\n\\end{document}",r"\printbibliography")]{
            let i=source.find("Notes").unwrap()+5;
            let (updated,pos)=link(format,source,i..i,"test2025",false).unwrap();
            assert_eq!(resource(format,&updated).as_deref(),Some("references.bib"));
            let (twice,_)=link(format,&updated,pos..pos,"test2025",false).unwrap();
            assert_eq!(twice.matches(footer).count(),1);
            assert_eq!(twice.matches("test2025").count(),2);
        }
    }

    #[test]
    #[ignore = "requires XeLaTeX, BibTeX, Biber and Poppler"]
    fn generated_citation_and_bib_compile() {
        let record = sample();
        let (key, bib) = record.bib("").unwrap();
        let dir = tempfile::tempdir().unwrap();
        let main = dir.path().join("article.tex");
        fs::write(dir.path().join("references.bib"), bib.unwrap()).unwrap();
        for (pre, backend) in [
            ("% biblatex", "BibTeX"),
            (r"\usepackage[backend=biber]{biblatex}", "Biber"),
        ] {
            let source=format!("\\documentclass{{article}}\n{pre}\n\\begin{{document}}\nResearch.\n\\end{{document}}");
            let at = source.find("Research").unwrap() + 8;
            let (source, offset) = link(Format::Latex, &source, at..at, &key, false).unwrap();
            assert!(source[..offset].ends_with(r"\cite{Jones2025}"));
            fs::write(&main, &source).unwrap();
            let out = engine::compile(Format::Latex, source, Some(main.clone()), None).unwrap();
            assert!(out.engine.ends_with(backend));
        }
    }
    #[gpui::test]
    fn confirm_saves_bib_and_inserts_citation(cx: &mut TestAppContext) {
        let dir = tempfile::tempdir().unwrap();
        let doc = dir.path().join("paper.typ");
        let bib = dir.path().join("references.bib");
        let old = "Results 10.1234/ABC";
        fs::write(&doc, old).unwrap();
        cx.update(gpui_component::init);
        let mut view = None;
        let (_, cx) = cx.add_window_view(|w, cx| {
            let app = cx.new(|cx| Workspace::new(w, cx));
            view = Some(app.clone());
            Root::new(app, w, cx)
        });
        let view = view.unwrap();
        cx.simulate_resize(size(px(950.), px(660.)));
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                app.open(doc.clone(), w, cx).unwrap();
                app.editor
                    .update(cx, |e, cx| e.select_bytes(8..old.len(), w, cx));
                app.handle(Command::InsertDoi, w, cx);
                let Object::Doi(d) = &mut app.insertion.as_mut().unwrap().object else {
                    panic!()
                };
                assert_eq!(d.input.read(cx).value().as_str(), "10.1234/abc");
                d.record = Some(sample());
            })
        });
        cx.run_until_parked();
        assert!(!bib.exists());
        let apply = cx.debug_bounds("insert-apply").unwrap();
        cx.simulate_click(apply.center(), Default::default());
        cx.run_until_parked();
        let source = cx.update(|_, cx| view.read(cx).editor.read(cx).value().to_string());
        assert_eq!(
            source,
            "Results #cite(<Jones2025>)\n\n#bibliography(\"references.bib\")\n"
        );
        assert!(fs::read_to_string(&bib).unwrap().contains("10.1234/abc"));
        assert_eq!(fs::read_to_string(&doc).unwrap(), old);
        engine::compile(Format::Typst, source, Some(doc), None).unwrap();
    }

    #[test]
    #[ignore = "queries public DOI metadata registries"]
    fn public_doi_lookup() {
        let r =
            futures_lite::future::block_on(async_compat::Compat::new(fetch("10.1038/nature12373")))
                .unwrap();
        assert!(!r.authors.is_empty());
        assert!(r.bib("").unwrap().1.is_some());
    }
}
