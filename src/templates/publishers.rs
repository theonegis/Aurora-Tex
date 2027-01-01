//! Official sources are fetched only on request. Keep the author page next
//! to each archive so a revised package can also be imported manually.
use super::*;
use archive::Package;

struct Publisher {
    name: &'static str,
    variant: &'static str,
    guide: &'static str,
    url: &'static str,
    preferred: &'static str,
    prefix: &'static str,
}

const ELSEVIER: &str =
    "https://www.elsevier.com/researcher/author/policies-and-guidelines/latex-instructions";
const IEEE: &str = "https://ctan.org/pkg/ieeetran";
const IEEETRAN: &str = "https://ctan.math.illinois.edu/macros/latex/contrib/IEEEtran.zip";
const REVTEX: &str = "https://ctan.math.illinois.edu/macros/latex/contrib/revtex.zip";
const MDPI: &str = "https://www.mdpi.com/authors/latex";
const LIST: &[Publisher] = &[
    Publisher {
        name: "Springer Nature",
        variant: "sn-jnl",
        guide: "https://support.springernature.com/en/support/solutions/articles/6000250920-latex-template-package-for-article-book-submissions",
        url: "https://media.springernature.com/full/springer-cms/rest/v1/content/18782940/data/Download+the+journal+article+template+package",
        preferred: "sn-article.tex",
        prefix: "springer-",
    },
    Publisher {
        name: "Elsevier",
        variant: "elsarticle",
        guide: ELSEVIER,
        url: "https://assets.ctfassets.net/o78em1y1w4i4/4MpsJHO0MOJ2xZuwGTAbOZ/7bc64af36477c5d6cfce335a1f872363/elsarticle.zip",
        preferred: "elsarticle-template-num.tex",
        prefix: "elsevier-",
    },
    Publisher {
        name: "Elsevier",
        variant: "CAS · SC / DC",
        guide: ELSEVIER,
        url: "https://assets.ctfassets.net/o78em1y1w4i4/5uFmLZJTPDMAUjFnHRpjj8/6f19a979146eb93263763d87a894ab0d/els-cas-templates.zip",
        preferred: "cas-sc-template.tex",
        prefix: "cas-",
    },
    Publisher {
        name: "IEEE",
        variant: "Journal · IEEEtran",
        guide: IEEE,
        url: IEEETRAN,
        preferred: "bare_jrnl.tex",
        prefix: "ieee-journal-",
    },
    Publisher {
        name: "IEEE",
        variant: "Conference · IEEEtran",
        guide: IEEE,
        url: IEEETRAN,
        preferred: "bare_conf.tex",
        prefix: "ieee-conf-",
    },
    Publisher {
        name: "ACM",
        variant: "acmart · SIGCONF",
        guide: "https://www.acm.org/publications/proceedings-template",
        url: "https://www.acm.org/binaries/content/assets/publications/consolidated-tex-template/acmart-primary.zip",
        preferred: "sample-sigconf.tex",
        prefix: "acm-",
    },
    Publisher {
        name: "Wiley",
        variant: "Wiley PDF Design",
        guide: "https://authors.wiley.com/author-resources/Journal-Authors/Prepare/latex-template.html",
        url: "https://authors.wiley.com/asset/WileyDesign.zip",
        preferred: "optimal-design-layout.tex",
        prefix: "wiley-",
    },
    Publisher {
        name: "Oxford Academic",
        variant: "OUP Authoring",
        guide: "https://academic.oup.com/pages/for-authors/journals/preparing-and-submitting-your-manuscript",
        url: "https://static.primary.prod.gcms.the-infra.com/static/site/journals/document/oup-authoring-template.zip?node=4c3c87f7779f35b71ae8",
        preferred: "oup-authoring-template.tex",
        prefix: "oup-",
    },
    Publisher {
        name: "Frontiers",
        variant: "Harvard / Vancouver",
        guide: "https://www.frontiersin.org/guidelines/author-guidelines",
        url: "https://www.frontiersin.org/design/zip/Frontiers_LaTeX_Templates.zip",
        preferred: "frontiers.tex",
        prefix: "frontiers-",
    },
    Publisher {
        name: "APS",
        variant: "Physical Review · REVTeX",
        guide: "https://journals.aps.org/revtex",
        url: REVTEX,
        preferred: "apssamp.tex",
        prefix: "aps-",
    },
    Publisher {
        name: "AIP Publishing",
        variant: "REVTeX 4.2",
        guide: "https://ctan.org/pkg/revtex",
        url: REVTEX,
        preferred: "aipsamp.tex",
        prefix: "aip-",
    },
    Publisher {
        name: "Copernicus",
        variant: "Manuscript",
        guide: "https://publications.copernicus.org/for_authors/manuscript_preparation.html",
        url: "https://publications.copernicus.org/Copernicus_LaTeX_Package.zip",
        preferred: "template.tex",
        prefix: "copernicus-",
    },
    Publisher {
        name: "MDPI",
        variant: "ACS",
        guide: MDPI,
        url: "https://res.mdpi.com/data/MDPI_template_ACS.zip",
        preferred: "template_acs",
        prefix: "mdpi-acs-",
    },
    Publisher {
        name: "PLOS",
        variant: "PLOS ONE",
        guide: "https://journals.plos.org/plosone/s/latex",
        url: "https://journals.plos.org/plosone/s/file?id=1457%2FPLOS_latex_template.zip",
        preferred: "plos_latex_template.tex",
        prefix: "plos-",
    },
    Publisher {
        name: "AGU",
        variant: "AGU Journal · 2025",
        guide: "https://www.agu.org/publications/authors/journals/submission-checklists",
        url: "https://codeload.github.com/AGU-Publications/agujournal2025-latex-template/zip/refs/heads/main",
        preferred: "agujournaltemplate.tex",
        prefix: "agu-",
    },
];

#[derive(Default)]
pub struct Gallery {
    selected: Option<usize>,
    task: Option<Task<()>>,
    package: Option<Package>,
    main: usize,
    error: Option<String>,
}

enum Source {
    Local(PathBuf),
    InstalledAcm,
    Publisher(&'static str),
}

impl Workspace {
    fn get_package(&mut self, source: Source, cx: &mut Context<Self>) {
        let Some(g) = self.nav.publishers.as_mut() else {
            return;
        };
        if g.task.is_some() {
            return;
        }
        let publisher = g.selected.map(|i| &LIST[i]);
        g.error = None;
        g.package = None;
        g.main = 0;
        g.task = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async_compat::Compat::new(async move {
                    let bytes = match source {
                        Source::InstalledAcm => return Package::installed_acm(),
                        Source::Local(path) => archive::local(&path)?,
                        Source::Publisher(url) => archive::fetch(url).await?,
                    };
                    Package::read(&bytes, publisher.map_or("", |p| p.preferred))
                }))
                .await;
            let _ = this.update(cx, |app, cx| {
                let message = result
                    .as_ref()
                    .err()
                    .map(|e| app.tr(&e.to_string()).to_owned());
                if let Some(g) = app.nav.publishers.as_mut() {
                    g.package = result.ok();
                    g.task = None;
                    g.error = message;
                    cx.notify();
                }
            });
        }));
        cx.notify();
    }

    fn create_paper(
        &mut self,
        parent: &Path,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> anyhow::Result<()> {
        let Some(g) = &self.nav.publishers else {
            return Ok(());
        };
        let Some(package) = &g.package else {
            return Ok(());
        };
        let prefix = g.selected.map_or("paper-", |i| LIST[i].prefix);
        let (project, text) = package.create(parent, prefix, g.main)?;
        self.dismiss(w, cx);
        self.project = project;
        self.search.clear();
        self.tab = Tab::Files;
        self.panels[0] = true;
        self.panels[1] = true;
        // Do not auto-compile a freshly imported third-party project.
        let id = self.next_id;
        self.next_id += 1;
        let mut doc = Document::new(
            id,
            self.project.master.clone(),
            Format::Latex,
            text,
            w,
            &self.settings,
            cx,
        );
        doc.status = self.tr("已创建模板项目，检查源码后请手动编译。").into();
        self.activate_new(doc, w, cx);
        Ok(())
    }

    pub(super) fn publisher_panel(&self, mut panel: Div, g: &Gallery, cx: &Context<Self>) -> Div {
        let accent = self.settings.header_accent();
        let hover = self.hover_fill();
        let lang = self.settings.english as usize;
        let action = |id: &'static str, label: &'static str| {
            row()
                .id(id)
                .debug_selector(move || id.to_string())
                .px_2()
                .h(px(31.))
                .rounded_md()
                .cursor_pointer()
                .text_xs()
                .bg(self.well())
                .text_color(accent)
                .hover(move |v| v.bg(hover))
                .child(self.tr(label))
        };
        let mut bar = row()
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.tr("出版商模板")),
            )
            .child(spacer());
        if g.package.is_some() || g.selected.is_some() {
            bar = bar.child(action("publisher-back", "返回列表").on_click(cx.listener(
                |app, _, _, cx| {
                    app.nav.publishers = Some(Default::default());
                    cx.notify();
                },
            )));
        }
        if g.task.is_none() && g.package.is_none() {
            bar = bar.child(action("publisher-local", "导入 ZIP").on_click(cx.listener(
                |app, _, _, cx| {
                    if let Some(file) = rfd::FileDialog::new()
                        .add_filter("ZIP", &["zip"])
                        .pick_file()
                    {
                        app.get_package(Source::Local(file), cx);
                    }
                },
            )));
        }
        panel = panel.child(bar);
        if let Some(index) = g.selected {
            let p = &LIST[index];
            panel = panel.child(
                row()
                    .child(div().font_weight(FontWeight::SEMIBOLD).child(p.name))
                    .child(div().text_color(self.muted_ink()).child(p.variant))
                    .child(spacer())
                    .child(
                        action("publisher-source", "模板说明 ↗")
                            .on_click(move |_, _, cx| cx.open_url(p.guide)),
                    ),
            );
        }
        if let Some(error) = &g.error {
            panel = panel.child(
                div()
                    .text_sm()
                    .text_color(rgb(0xd45340))
                    .child(error.clone()),
            );
        }
        if let Some(package) = &g.package {
            let mut list = column()
                .gap_1()
                .id("publisher-mains")
                .max_h(px(188.))
                .overflow_y_scroll();
            for (i, path) in package.mains.iter().enumerate() {
                list = list.child(
                    row()
                        .id(("main-file", i))
                        .debug_selector(move || format!("publisher-main-{i}"))
                        .flex_shrink_0()
                        .h(px(32.))
                        .px_2()
                        .rounded_md()
                        .text_xs()
                        .cursor_pointer()
                        .when_else(
                            i == g.main,
                            |v| v.bg(self.tint()).text_color(accent),
                            |v| v.hover(move |v| v.bg(hover)),
                        )
                        .child(glyph(
                            if i == g.main {
                                "tabler/circle-check"
                            } else {
                                "tabler/file"
                            },
                            15.,
                            self.icon_ink(),
                        ))
                        .child(div().truncate().child(path.display().to_string()))
                        .on_click(cx.listener(move |app, _, _, cx| {
                            if let Some(g) = &mut app.nav.publishers {
                                g.main = i;
                                g.error = None;
                            }
                            cx.notify();
                        })),
                );
            }
            return panel
                .child(
                    div()
                        .text_xs()
                        .text_color(self.muted_ink())
                        .child(self.tr("选择主文件")),
                )
                .child(list)
                .child(div().text_xs().text_color(self.muted_ink()).child(
                    self.tr("将在所选位置创建独立项目，并切换文件侧栏。请先核对源码再编译。"),
                ))
                .child(
                    row().child(spacer()).child(
                        action("publisher-create", "选择位置并创建")
                            .bg(self.tint())
                            .on_click(cx.listener(|app, _, w, cx| {
                                if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                                    if let Err(e) = app.create_paper(&folder, w, cx) {
                                        let msg = format!("{} · {e}", app.tr("无法创建项目"));
                                        if let Some(g) = &mut app.nav.publishers {
                                            g.error = Some(msg);
                                        }
                                    }
                                    cx.notify();
                                }
                            })),
                    ),
                );
        }
        if g.task.is_some() {
            return panel.child(div().p_4().text_sm().child(self.tr("正在读取模板包…")));
        }
        if let Some(index) = g.selected {
            let p = &LIST[index];
            let host = p.url.split('/').nth(2).unwrap_or_default();
            let mut controls = row().child(spacer());
            if p.prefix == "acm-" {
                controls = controls.child(action("publisher-acm", "使用本机 TeX Live").on_click(
                    cx.listener(|app, _, _, cx| {
                        app.get_package(Source::InstalledAcm, cx);
                    }),
                ));
            }
            return panel
                .child(
                    div()
                        .text_sm()
                        .child(format!("{} · {host}", self.tr("下载来源"))),
                )
                .child(
                    div().text_xs().text_color(self.muted_ink()).child(
                        self.tr("请以目标期刊或会议的投稿指南为准。也可导入从官网下载的 ZIP。"),
                    ),
                )
                .child(
                    controls.child(
                        action("publisher-fetch", "获取模板")
                            .bg(self.tint())
                            .on_click(cx.listener(move |app, _, _, cx| {
                                app.get_package(Source::Publisher(p.url), cx)
                            })),
                    ),
                );
        }
        for (i, group) in LIST.chunks(3).enumerate() {
            let mut cards = row().gap_2();
            for (j, p) in group.iter().enumerate() {
                let index = i * 3 + j;
                cards = cards.child(
                    column()
                        .id(("publisher", index))
                        .debug_selector(move || format!("publisher-{index}"))
                        .flex_1()
                        .min_w_0()
                        .px_2()
                        .h(px(52.))
                        .justify_center()
                        .rounded_md()
                        .cursor_pointer()
                        .border_1()
                        .border_color(self.line())
                        .bg(self.well())
                        .hover(move |v| v.bg(hover).border_color(accent))
                        .child(
                            div()
                                .truncate()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(p.name),
                        )
                        .child(
                            div()
                                .truncate()
                                .text_xs()
                                .text_color(self.muted_ink())
                                .child(p.variant),
                        )
                        .on_click(cx.listener(move |app, _, _, cx| {
                            app.nav.publishers = Some(Gallery {
                                selected: Some(index),
                                ..Default::default()
                            });
                            cx.notify();
                        })),
                );
            }
            panel = panel.child(cards);
        }
        panel.child(div().text_xs().text_color(self.muted_ink()).child(
            [
                "按需获取出版商或 CTAN 发布的模板。",
                "Get templates on demand from publishers or CTAN.",
            ][lang],
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::prelude::v1::test;
    use gpui::{px, size, TestAppContext};

    #[test]
    #[ignore = "requires official archives or network access, and the TeX Live acmart documentation"]
    fn official_sources() {
        let parent = tempfile::tempdir().unwrap();
        let mut cache = std::collections::HashMap::new();
        let mut failed = vec![];
        for p in LIST {
            let result = (|| -> anyhow::Result<()> {
                let package = if p.prefix == "acm-" {
                    Package::installed_acm()?
                } else {
                    if !cache.contains_key(p.url) {
                        let bytes =
                            if let Some(root) = std::env::var_os("AURORATEX_TEMPLATE_FIXTURES") {
                                archive::local(
                                    &PathBuf::from(root)
                                        .join(format!("{}.zip", p.prefix.trim_end_matches('-'))),
                                )?
                            } else {
                                futures_lite::future::block_on(async_compat::Compat::new(
                                    archive::fetch(p.url),
                                ))?
                            };
                        cache.insert(p.url, bytes);
                    }
                    Package::read(&cache[p.url], p.preferred)?
                };
                let (project, source) = package.create(parent.path(), p.prefix, 0)?;
                let main = project.master.unwrap();
                println!("{} {} -> {}", p.name, p.variant, main.display());
                anyhow::ensure!(
                    main.file_name()
                        .unwrap()
                        .to_string_lossy()
                        .to_ascii_lowercase()
                        .starts_with(p.preferred),
                    "unexpected main file"
                );
                anyhow::ensure!(source.contains(r"\documentclass"));
                // Compile only explicitly selected, locally reviewed fixtures.
                if std::env::var_os("AURORATEX_TEMPLATE_FIXTURES").is_some()
                    && std::env::var("AURORATEX_COMPILE_TEMPLATES").as_deref() == Ok("1")
                {
                    let out = engine::project(&main, &[(main.clone(), source)], None)
                        .map_err(|e| anyhow::anyhow!("{e:?}"))?;
                    anyhow::ensure!(out.pdf.starts_with(b"%PDF"));
                    println!("{} {} ({})", p.name, out.engine, out.pages.len());
                }
                Ok(())
            })();
            if let Err(e) = result {
                failed.push(format!("{}: {e:#}", p.prefix));
            }
        }
        assert!(failed.is_empty(), "{failed:?}");
    }

    #[gpui::test]
    fn gallery_opens_real_project_without_auto_build(cx: &mut TestAppContext) {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("official.zip");
        let zip = archive::tests::example(&[
            ("a.tex", b"\\documentclass{article}"),
            ("b.tex", b"\\documentclass{book}"),
            ("fig/test.png", b"data"),
        ]);
        fs::write(&file, zip).unwrap();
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
                app.settings.latex_auto = true;
                app.handle(Command::NewMenu, w, cx);
            })
        });
        for target in [
            "new-tex",
            "publisher-gallery",
            "publisher-14",
            "publisher-back",
            "publisher-1",
        ] {
            cx.run_until_parked();
            let bounds = cx
                .debug_bounds(target)
                .unwrap_or_else(|| panic!("missing {target}"));
            assert!(
                bounds.bottom() < px(580.) && bounds.right() < px(940.),
                "{target} {bounds:?}"
            );
            cx.simulate_click(bounds.center(), Default::default());
        }
        cx.run_until_parked();
        assert!(cx.debug_bounds("publisher-fetch").is_some());
        cx.simulate_keystrokes("escape");
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                assert!(app.nav.publishers.is_none() && app.active.is_none());
                assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
                app.handle(Command::NewMenu, w, cx);
                app.handle(Command::Templates(Format::Latex), w, cx);
                app.nav.publishers = Some(Gallery::default());
            })
        });
        cx.update(|_, cx| view.update(cx, |app, cx| app.get_package(Source::Local(file), cx)));
        cx.run_until_parked();
        let button = cx.debug_bounds("publisher-main-1").unwrap();
        cx.simulate_click(button.center(), Default::default());
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                assert!(app.active.is_none());
                app.create_paper(dir.path(), w, cx).unwrap();
                assert!(app.path.as_ref().unwrap().ends_with("b.tex"));
                assert_eq!(app.path, app.project.master);
                assert!(app
                    .project
                    .folder
                    .as_ref()
                    .unwrap()
                    .join("fig/test.png")
                    .is_file());
                assert!(!app.busy && !app.popup_open() && app.timer.is_none());
                assert_eq!(
                    app.editor.read(cx).value().as_str(),
                    r"\documentclass{book}"
                );
            })
        });
    }
}
