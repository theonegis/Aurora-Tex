use anyhow::{anyhow, Context, Result};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Format {
    Markdown,
    Typst,
    Latex,
}
impl Format {
    pub fn detect(path: &Path) -> Option<Self> {
        match path.extension()?.to_str()?.to_lowercase().as_str() {
            "md" | "markdown" => Some(Self::Markdown),
            "typ" => Some(Self::Typst),
            "tex" => Some(Self::Latex),
            _ => None,
        }
    }
    pub fn info(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Markdown => ("Markdown", "md", include_str!("../examples/note.md")),
            Self::Typst => ("Typst", "typ", include_str!("../examples/paper.typ")),
            Self::Latex => ("LaTeX", "tex", include_str!("../examples/paper.tex")),
        }
    }
}

// PNG IHDR carries the actual raster dimensions for each individual page.
pub fn aspect(png: &[u8]) -> f32 {
    if png.len() < 24 || !png.starts_with(b"\x89PNG\r\n\x1a\n") {
        return 1.;
    }
    let width = u32::from_be_bytes(png[16..20].try_into().unwrap());
    let height = u32::from_be_bytes(png[20..24].try_into().unwrap());
    height as f32 / width.max(1) as f32
}
pub struct Output {
    pub anchors: Vec<crate::anchors::Anchor>,
    pub warnings: Vec<crate::issues::Issue>,
    pub pdf: Vec<u8>,
    pub pages: Vec<Vec<u8>>,
    pub layout: Option<typst_layout::PagedDocument>,
    pub engine: String,
}

#[cfg(test)]
fn build(format: Format, source: String, path: Option<PathBuf>) -> Result<Output> {
    compile(format, source, path, None)
}
pub fn compile(
    format: Format,
    source: String,
    path: Option<PathBuf>,
    preferred: Option<&str>,
) -> Result<Output> {
    let temp = tempfile::tempdir()?;
    let root = path
        .as_deref()
        .and_then(Path::parent)
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(temp.path());
    if format == Format::Latex {
        let work = path
            .as_deref()
            .map(crate::latex_build::prepare)
            .transpose()?;
        return latex(
            &source,
            root,
            work.as_deref().unwrap_or(temp.path()),
            path.as_deref(),
            None,
            preferred,
        );
    }
    anyhow::ensure!(
        format == Format::Typst,
        "Use Markdown export for .md documents"
    );
    let (doc, warnings, source) = crate::typeset::typeset(source, root)?;
    let anchors = crate::anchors::layout(&doc, &source);
    let pdf = typst_pdf::pdf(&doc, &Default::default()).map_err(|e| anyhow!("{e:?}"))?;
    let mut pages = Vec::new();
    for page in doc.pages() {
        let size = page.frame.size();
        let scale = (1560.0 / size.x.to_pt().max(size.y.to_pt()).max(1.0)).min(2.5);
        pages.push(crate::preview::render_typst(page, scale)?);
    }
    Ok(Output {
        layout: Some(doc),
        anchors,
        warnings,
        pdf,
        pages,
        engine: format!("内置 {}", format.info().0),
    })
}

fn paths() -> Vec<PathBuf> {
    let mut dirs = env::split_paths(&env::var_os("PATH").unwrap_or_default())
        .filter(|p| p.is_absolute())
        .collect::<Vec<_>>();
    #[cfg(unix)]
    if let Some(home) = dirs::home_dir() {
        dirs.push(home.join(".local/bin"));
    }
    #[cfg(unix)]
    dirs.extend(
        [
            "/Library/TeX/texbin",
            "/opt/homebrew/bin",
            "/usr/local/bin",
            "/usr/bin",
            "/usr/local/texlive/bin",
        ]
        .map(PathBuf::from),
    );
    #[cfg(windows)]
    for base in ["ProgramFiles", "LOCALAPPDATA"]
        .into_iter()
        .filter_map(env::var_os)
    {
        dirs.push(PathBuf::from(base).join("MiKTeX/miktex/bin/x64"));
    }
    #[cfg(unix)]
    if let Ok(years) = fs::read_dir("/usr/local/texlive") {
        let mut bins = years
            .flatten()
            .flat_map(|y| {
                fs::read_dir(y.path().join("bin"))
                    .into_iter()
                    .flatten()
                    .flatten()
            })
            .map(|d| d.path())
            .collect::<Vec<_>>();
        bins.sort();
        dirs.extend(bins.into_iter().rev());
    }
    dirs
}
pub fn find(name: &str) -> Option<PathBuf> {
    paths()
        .into_iter()
        .map(|dir| dir.join(format!("{name}{}", env::consts::EXE_SUFFIX)))
        .find(|p| p.is_file())
}
pub fn installed() -> Vec<&'static str> {
    ["xelatex", "lualatex", "pdflatex"]
        .into_iter()
        .filter(|s| find(s).is_some())
        .collect()
}
pub fn distributions() -> Vec<(PathBuf, PathBuf, Vec<&'static str>)> {
    let mut found = Vec::<(PathBuf, PathBuf, Vec<&'static str>)>::new();
    for dir in paths() {
        let engines = ["xelatex", "lualatex", "pdflatex"]
            .into_iter()
            .filter(|name| {
                dir.join(format!("{name}{}", env::consts::EXE_SUFFIX))
                    .is_file()
            })
            .collect::<Vec<_>>();
        if engines.is_empty() {
            continue;
        }
        let bin = dir.canonicalize().unwrap_or(dir);
        if found.iter().any(|(_, b, _)| b == &bin) {
            continue;
        }
        let root = bin
            .ancestors()
            .find(|p| p.join("texmf-dist").is_dir() || p.join("miktex/config").is_dir())
            .unwrap_or(&bin);
        let root = if bin == Path::new("/usr/bin")
            && Path::new("/usr/share/texlive/texmf-dist").is_dir()
        {
            Path::new("/usr/share/texlive")
        } else {
            root
        };
        found.push((root.to_owned(), bin, engines));
    }
    found
}
fn select<'a>(source: &str, available: &[&'a str], preferred: Option<&str>) -> Result<&'a str> {
    let requested = preferred.or_else(|| {
        source.lines().take(15).find_map(|line| {
            let (key, val) = line.split_once('=')?;
            key.split_whitespace()
                .collect::<String>()
                .eq_ignore_ascii_case("%!texprogram")
                .then_some(val.trim())
        })
    });
    if let Some(name) = requested {
        return available
            .iter()
            .copied()
            .find(|s| s.eq_ignore_ascii_case(name))
            .with_context(|| format!("找不到指定引擎 {name}"));
    }
    // These publisher templates use pdfTeX-specific commands. Keep the
    // explicit engine choice and % !TeX program directive above authoritative.
    if available.contains(&"pdflatex") {
        let mut plos = false;
        for line in source.lines().map(str::trim_start) {
            if line.starts_with(r"\begin{document}") {
                break;
            }
            if line.starts_with(r"\documentclass")
                && line
                    .split('%')
                    .next()
                    .unwrap_or("")
                    .contains("{copernicus}")
            {
                return Ok("pdflatex");
            }
            if line.starts_with(r"\DisableLigatures") {
                plos = true;
            }
        }
        if plos
            && source
                .lines()
                .any(|line| line.trim_start().starts_with(r"\bibliographystyle{plos"))
        {
            return Ok("pdflatex");
        }
    }
    available
        .first()
        .copied()
        .context("请安装 TeX Live、MacTeX 或 MiKTeX")
}
// TeX searches the overlay first and falls back to the real project for siblings.
// Editing a chapter never writes its buffer to the original file.
pub fn project(
    main: &Path,
    buffers: &[(PathBuf, String)],
    preferred: Option<&str>,
) -> Result<Output> {
    let root = main.parent().context("主文件路径无效")?;
    let source = match buffers.iter().find(|(p, _)| p == main) {
        Some((_, text)) => text.clone(),
        None => fs::read_to_string(main)
            .with_context(|| format!("读取主文件失败 {}", main.display()))?,
    };
    let work = crate::latex_build::prepare(main)?;
    let overlay = tempfile::tempdir_in(&work)?;
    for (path, text) in buffers {
        if path == main {
            continue;
        }
        let relative = path
            .strip_prefix(root)
            .context("子文件需要位于主文件目录或其下级目录中")?;
        anyhow::ensure!(
            relative
                .components()
                .all(|p| matches!(p, std::path::Component::Normal(_))),
            "子文件路径无效"
        );
        let copy = overlay.path().join(relative);
        fs::create_dir_all(copy.parent().unwrap())?;
        fs::write(&copy, text)?;
    }
    latex(
        &source,
        root,
        &work,
        Some(main),
        Some(overlay.path()),
        preferred,
    )
}
// Use actual build products, including those emitted by a master document.
fn run_bibliography(
    work: &Path,
    root: &Path,
    warnings: &mut Vec<crate::issues::Issue>,
) -> Result<Option<&'static str>> {
    let aux = fs::read_to_string(work.join("aurora.aux")).unwrap_or_default();
    let (exe, label) = if work.join("aurora.bcf").is_file() {
        ("biber", "Biber")
    } else if aux.lines().any(|l| l.starts_with(r"\bibdata{"))
        && aux
            .lines()
            .any(|l| l.starts_with(r"\citation{") || l.starts_with(r"\@input{"))
    {
        ("bibtex", "BibTeX")
    } else {
        return Ok(None);
    };
    let mut command = Command::new(find(exe).with_context(|| format!("未检测到 {label}"))?);
    command.env("PATH", env::join_paths(paths())?);
    if exe == "biber" {
        command
            .current_dir(root)
            .arg("--output-directory")
            .arg(work)
            .arg(work.join("aurora.bcf"));
    } else {
        command.current_dir(work).arg("aurora");
        for key in ["BIBINPUTS", "BSTINPUTS"] {
            let mut search = root.as_os_str().to_owned();
            search.push(if cfg!(windows) { ";" } else { ":" });
            // Springer Nature and other publishers ship BibTeX styles in bst/.
            if key == "BSTINPUTS" && root.join("bst").is_dir() {
                search.push(root.join("bst"));
                search.push(if cfg!(windows) { ";" } else { ":" });
            }
            search.push(env::var_os(key).unwrap_or_default());
            command.env(key, search);
        }
    }
    let result = command
        .output()
        .with_context(|| format!("启动 {label} 失败"))?;
    if !result.status.success() || !work.join("aurora.bbl").is_file() {
        let log = format!(
            "{}\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        // The Wiley Chicago style currently defines five label functions twice.
        // Keep BibTeX's completed output only for this specific diagnostic and
        // show the original errors to the author. Other failures remain fatal.
        if exe == "bibtex"
            && result.status.code() == Some(2)
            && wiley_duplicate_labels(&log)
            && fs::read_to_string(work.join("aurora.bbl"))
                .is_ok_and(|s| s.trim_end().ends_with(r"\end{thebibliography}"))
        {
            warnings.push(crate::issues::Issue {
                path: None,
                line: None,
                summary: "Wiley 文献样式重复定义".into(),
                hint: "BibTeX 已生成文献列表，请核对引用和排序。".into(),
                detail: log,
            });
            return Ok(Some(label));
        }
        let detail = log
            .lines()
            .find(|s| s.contains("ERROR") || s.contains("couldn't") || s.contains("not found"))
            .or_else(|| log.lines().rev().find(|s| !s.trim().is_empty()))
            .unwrap_or("No .bbl output");
        anyhow::bail!("{label} · {detail}");
    }
    Ok(Some(label))
}

fn wiley_duplicate_labels(log: &str) -> bool {
    log.lines()
        .any(|s| s == "The style file: wileyNJD-Chicago.bst")
        && log.trim_end().ends_with("(There were 5 error messages)")
        && [
            "format.lab.names",
            "author.key.label",
            "author.editor.key.label",
            "author.key.organization.label",
            "editor.key.organization.label",
        ]
        .iter()
        .all(|name| {
            let line = format!("{name} is already a type \"wizard-defined\" function name");
            log.lines().any(|s| s == line)
        })
}

fn latex(
    source: &str,
    root: &Path,
    tmp: &Path,
    main: Option<&Path>,
    overlay: Option<&Path>,
    preferred: Option<&str>,
) -> Result<Output> {
    let engine = select(source, &installed(), preferred)?;
    let input = tmp.join("aurora.tex");
    fs::write(&input, source)?;
    let mut warnings = vec![];
    let mut backend = None;
    let mut bib_warnings = vec![];
    for pass in 0..3 {
        if pass == 2 && backend.is_none() {
            break;
        }
        let mut command = Command::new(find(engine).context("引擎已移除")?);
        if let Some(dir) = overlay {
            let mut search = env::join_paths([dir, root])?;
            search.push(if cfg!(windows) { ";" } else { ":" });
            search.push(env::var_os("TEXINPUTS").unwrap_or_default());
            command.env("TEXINPUTS", search);
        }
        let output = command
            .current_dir(root)
            .env("max_print_line", "10000")
            .env("PATH", env::join_paths(paths())?)
            .args([
                "-synctex=-1",
                "-no-shell-escape",
                "-halt-on-error",
                "-interaction=nonstopmode",
                "-file-line-error",
            ])
            .arg(format!("-output-directory={}", tmp.display()))
            .arg(&input)
            .output()?;
        let log = String::from_utf8_lossy(&output.stdout);
        warnings.clear();
        for line in log
            .lines()
            .filter(|l| {
                l.contains(" Warning:") || l.starts_with("Overfull") || l.starts_with("Underfull")
            })
            .take(30)
        {
            let n = line
                .split("on input line ")
                .nth(1)
                .and_then(|s| s.trim_end_matches('.').parse::<usize>().ok())
                .and_then(|v| v.checked_sub(1));
            warnings.push(crate::issues::Issue::warning(
                main.map(Path::to_owned),
                n,
                line.into(),
            ));
        }
        if !output.status.success() {
            return Err(crate::issues::latex(&log, root, main, overlay).into());
        }
        if pass == 0 {
            backend = run_bibliography(tmp, root, &mut bib_warnings).map_err(|err| {
                crate::issues::Issues(vec![crate::issues::Issue {
                    path: main.map(Path::to_owned),
                    line: None,
                    summary: "参考文献处理失败".into(),
                    hint: "请检查文献库路径、引用键和文献工具版本。".into(),
                    detail: format!("{err:#}"),
                }])
            })?;
        }
    }
    warnings.splice(..0, bib_warnings);
    let file = tmp.join("aurora.pdf");
    let pdf = fs::read(&file)?;
    let mut pages = vec![];
    if let Some(renderer) = find("pdftocairo").or_else(|| find("pdftoppm")) {
        let status = Command::new(renderer)
            .args(["-png", "-scale-to", "1560"])
            .arg(file)
            .arg(tmp.join("preview"))
            .status()?;
        if status.success() {
            let mut images = fs::read_dir(tmp)?
                .flatten()
                .map(|e| e.path())
                .filter(|p| {
                    p.file_name()
                        .and_then(|v| v.to_str())
                        .is_some_and(crate::latex_build::is_preview)
                })
                .collect::<Vec<_>>();
            images.sort_by_key(|p| {
                p.file_stem()
                    .unwrap()
                    .to_string_lossy()
                    .split('-')
                    .next_back()
                    .unwrap()
                    .parse::<usize>()
                    .unwrap_or(0)
            });
            for image in images {
                pages.push(fs::read(image)?);
            }
        }
    }
    Ok(Output {
        layout: None,
        anchors: crate::anchors::synctex(tmp, main, overlay, pages.len()),
        warnings,
        pdf,
        pages,
        engine: backend.map_or_else(|| engine.to_string(), |name| format!("{engine} + {name}")),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires TeX and Poppler"]
    fn saved_build() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("论文 1.tex");
        let source = Format::Latex.info().2;
        fs::write(&path, source).unwrap();
        let out = build(Format::Latex, source.into(), Some(path.clone())).unwrap();
        assert!(!out.anchors.is_empty());
        assert_eq!(out.pages.len(), 1);
        let wide = source.replace(
            r"\begin{document}",
            r"\usepackage[paperwidth=20cm,paperheight=10cm]{geometry}
\begin{document}",
        );
        let landscape = build(Format::Latex, wide, Some(path.clone())).unwrap();
        assert!((aspect(&landscape.pages[0]) - 0.5).abs() < 0.003);
        assert!(dir
            .path()
            .join("build/auroratex-论文 1.tex/aurora.pdf")
            .exists());
        crate::latex_build::clean(&path).unwrap();
        assert!(!dir.path().join("build").exists());
        assert_eq!(fs::read_to_string(path).unwrap(), source);
    }
    #[test]
    fn wiley_diagnostic_must_match_the_known_duplicate_definitions() {
        let mut log = String::from("The style file: wileyNJD-Chicago.bst\n");
        for name in [
            "format.lab.names",
            "author.key.label",
            "author.editor.key.label",
            "author.key.organization.label",
            "editor.key.organization.label",
        ] {
            log.push_str(&format!(
                "{name} is already a type \"wizard-defined\" function name\n"
            ));
        }
        log.push_str("(There were 5 error messages)\n");
        assert!(wiley_duplicate_labels(&log));
        for changed in [
            log.replace("wileyNJD-Chicago", "other"),
            log.replace("5 error", "6 error"),
            log.replace("author.key.label", "unknown.function"),
        ] {
            assert!(!wiley_duplicate_labels(&changed));
        }
    }

    #[test]
    fn publisher_engine_does_not_override_author_choice() {
        let engines = ["xelatex", "pdflatex"];
        for sample in [r"\documentclass[manuscript]{copernicus}", "\\DisableLigatures[f]{encoding = *, family = * }\n\\begin{document}\n\\bibliographystyle{plos2025}"]{
            assert_eq!(select(sample,&engines,None).unwrap(),"pdflatex");
            assert_eq!(select(sample,&engines,Some("xelatex")).unwrap(),"xelatex");
            assert_eq!(select(&format!("% !TeX program = xelatex\n{sample}"),&engines,None).unwrap(),"xelatex");
            assert_eq!(select(sample,&["xelatex"],None).unwrap(),"xelatex");
        }
        assert_eq!(
            select(r"% \documentclass{copernicus}", &engines, None).unwrap(),
            "xelatex"
        );
    }

    #[test]
    fn detection() {
        assert_eq!(
            Format::detect(Path::new("论文.MARKDOWN")),
            Some(Format::Markdown)
        );
        assert_eq!(Format::detect(Path::new("论文.typ")), Some(Format::Typst));
        assert_eq!(Format::detect(Path::new("论文.tex")), Some(Format::Latex));
        assert_eq!(
            select("% !TeX program = lualatex", &["xelatex", "lualatex"], None).unwrap(),
            "lualatex"
        );
        assert!(select("% !TeX program = sh", &["xelatex"], None).is_err());
        assert!(select("", &["xelatex"], Some("sh")).is_err());
        assert_eq!(
            select(
                "% !TeX program = xelatex",
                &["xelatex", "lualatex"],
                Some("lualatex")
            )
            .unwrap(),
            "lualatex"
        );
    }
    #[test]
    #[ignore = "requires TeX engines and Poppler"]
    fn toolbar_engine_override() {
        let engines = installed();
        assert!(!engines.is_empty());
        let temp = tempfile::tempdir().unwrap();
        let main = temp.path().join("main.tex");
        let source = r"% !TeX program = xelatex
\documentclass{article}
\begin{document}
Engine selection
\end{document}";
        fs::write(&main, source).unwrap();
        for name in engines {
            let single = compile(Format::Latex, source.into(), None, Some(name)).unwrap();
            assert_eq!(single.engine, name);
            assert_eq!(single.pages.len(), 1);
            let multi = project(&main, &[(main.clone(), source.into())], Some(name)).unwrap();
            assert_eq!(multi.engine, name);
            assert_eq!(multi.pages.len(), 1);
            assert_eq!(fs::read_to_string(&main).unwrap(), source);
        }
    }

    fn check(f: Format, s: &str) {
        let out = build(f, s.into(), None).unwrap();
        assert!(out.pdf.starts_with(b"%PDF"));
        assert!(out.pages[0].starts_with(b"\x89PNG"));
    }
    #[test]
    fn page_sizes() {
        let typ = build(
            Format::Typst,
            "#set page(width: 20cm,height: 10cm)\nWide".into(),
            None,
        )
        .unwrap();
        assert!(typ.anchors.iter().any(|a| a.line == 1));

        assert!((aspect(&typ.pages[0]) - 0.5).abs() < 0.003);
    }
    #[test]
    fn builtin() {
        check(Format::Typst, Format::Typst.info().2);
        assert!(build(Format::Typst, "#unknown()".into(), None).is_err());
    }
    #[test]
    #[ignore = "requires XeLaTeX, ctex and Poppler"]
    fn chinese_tex() {
        check(Format::Latex, Format::Latex.info().2);
    }

    #[test]
    #[ignore = "requires CJK fonts, XeLaTeX, ctex and pdftotext"]
    fn chinese_pdf_text() {
        let temp = tempfile::tempdir().unwrap();
        let pdf = temp.path().join("中文.pdf");
        for (format, expected) in [
            (Format::Markdown, "极光笔记"),
            (Format::Typst, "湖泊观测"),
            (Format::Latex, "湖泊观测"),
        ] {
            let bytes = if format == Format::Markdown {
                crate::markdown::pdf(
                    format.info().2,
                    &crate::markdown::Style::new(&Default::default(), &[]),
                )
                .unwrap()
            } else {
                build(format, format.info().2.into(), None).unwrap().pdf
            };
            fs::write(&pdf, bytes).unwrap();
            let text = Command::new(find("pdftotext").unwrap())
                .arg(&pdf)
                .arg("-")
                .output()
                .unwrap();
            assert!(text.status.success());
            let compact: String = String::from_utf8(text.stdout)
                .unwrap()
                .split_whitespace()
                .collect();
            assert!(compact.contains(expected), "{format:?}: {compact}");
        }
    }
    #[test]
    fn typst_relative_include() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("引言.typ"), "= 引言").unwrap();
        let output = build(
            Format::Typst,
            r#"#include "引言.typ"
#pagebreak()
第二页"#
                .into(),
            Some(dir.path().join("主文.typ")),
        )
        .unwrap();
        assert_eq!(output.pages.len(), 2);
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }
}

#[cfg(test)]
mod projects {
    use super::*;
    #[test]
    #[ignore = "requires TeX and Poppler"]
    fn chapter_overlay() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().canonicalize().unwrap();
        let main = root.join("main.tex");
        let sub = root.join("chapters/intro.tex");
        fs::create_dir(root.join("chapters")).unwrap();
        fs::write(
            &main,
            r"\documentclass{article}
\begin{document}
\input{chapters/intro}
\end{document}",
        )
        .unwrap();
        fs::write(&sub, "original").unwrap();
        let chapter =
            |main: &Path, sub: &Path, text: &str| project(main, &[(sub.into(), text.into())], None);
        let error = chapter(&main, &sub, "line one\n\\badcommand")
            .err()
            .expect("must compile unsaved edits");
        let item = &error
            .downcast_ref::<crate::issues::Issues>()
            .expect("structured error")
            .0[0];
        assert_eq!(item.line, Some(1), "{item:?}");
        assert_eq!(item.path.as_deref(), Some(sub.as_path()));
        let out = chapter(&main, &sub, "first\\newpage second").unwrap();
        assert_eq!(out.pages.len(), 2);
        assert!(
            out.anchors.iter().any(|a| a.file.as_ref() == Some(&sub)),
            "{:?}",
            out.anchors
        );
        assert_eq!(fs::read_to_string(sub).unwrap(), "original");
    }
    #[test]
    fn typst_error() {
        let e = build(Format::Typst, "hello\n#missing()".into(), None)
            .err()
            .unwrap();
        let issues = e.downcast_ref::<crate::issues::Issues>().unwrap();
        assert_eq!(issues.0[0].line, Some(1));
    }
}

#[test]
#[ignore = "requires XeLaTeX, BibTeX, Biber and Poppler"]
fn bibliography_backends() {
    let dir = tempfile::tempdir().unwrap();
    let main = dir.path().join("main.tex");
    fs::create_dir(dir.path().join("refs")).unwrap();
    fs::write(dir.path().join("refs/library.bib"),"@book{tan2026, author={Tan, Zhenyu}, title={Aurora Research}, publisher={Aurora}, year={2026}}").unwrap();
    for (backend, setup, print) in [
        (
            "BibTeX",
            "",
            r"\bibliographystyle{plain}\bibliography{refs/library}",
        ),
        (
            "Biber",
            r"\usepackage[backend=biber]{biblatex}
\addbibresource{refs/library.bib}",
            r"\printbibliography",
        ),
    ] {
        let text=format!("\\documentclass{{article}}\n{setup}\n\\begin{{document}}\nStudy \\cite{{tan2026}}.\n{print}\n\\end{{document}}");
        fs::write(&main, &text).unwrap();
        let output = build(Format::Latex, text, Some(main.clone())).unwrap();
        assert!(output.engine.ends_with(backend));
        let pdf = dir.path().join("result.pdf");
        fs::write(&pdf, output.pdf).unwrap();
        let out = Command::new(find("pdftotext").unwrap())
            .arg(&pdf)
            .arg("-")
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(
            text.contains("Aurora Research") && !text.contains("[?]"),
            "{text}"
        );
        assert_eq!(
            crate::latex_build::clean(&main).unwrap(),
            "已清理当前文稿的编译目录"
        );
    }
}
