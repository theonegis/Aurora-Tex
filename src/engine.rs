use anyhow::{anyhow, bail, Context, Result};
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
    pub pdf: Vec<u8>,
    pub pages: Vec<Vec<u8>>,
    pub engine: String,
}

#[cfg(test)]
fn build(format: Format, source: String, path: Option<PathBuf>) -> Result<Output> {
    compile(format, source, path, ("", 11))
}
pub fn compile(
    format: Format,
    source: String,
    path: Option<PathBuf>,
    markdown: (&str, u8),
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
        return latex(&source, root, work.as_deref().unwrap_or(temp.path()));
    }
    let text = if format == Format::Markdown {
        crate::markdown::convert(&source, markdown.0, markdown.1)
    } else {
        source
    };
    let doc = crate::typeset::typeset(text, root)?;
    let pdf = typst_pdf::pdf(&doc, &Default::default()).map_err(|e| anyhow!("{e:?}"))?;
    let mut pages = Vec::new();
    for page in &doc.pages {
        let size = page.frame.size();
        let scale = (1560.0 / size.x.to_pt().max(size.y.to_pt()).max(1.0)).min(2.5);
        pages.push(typst_render::render(page, scale as f32).encode_png()?);
    }
    Ok(Output {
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
fn find(name: &str) -> Option<PathBuf> {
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
fn select<'a>(source: &str, available: &[&'a str]) -> Result<&'a str> {
    for line in source.lines().take(15) {
        if let Some((key, val)) = line.split_once('=') {
            if key
                .split_whitespace()
                .collect::<String>()
                .eq_ignore_ascii_case("%!texprogram")
            {
                return available
                    .iter()
                    .copied()
                    .find(|s| s.eq_ignore_ascii_case(val.trim()))
                    .with_context(|| format!("找不到指定引擎 {}", val.trim()));
            }
        }
    }
    available
        .first()
        .copied()
        .context("请安装 TeX Live、MacTeX 或 MiKTeX")
}
fn latex(source: &str, root: &Path, tmp: &Path) -> Result<Output> {
    let engine = select(source, &installed())?;
    let input = tmp.join("aurora.tex");
    fs::write(&input, source)?;
    for _ in 0..2 {
        let output = Command::new(find(engine).context("引擎已移除")?)
            .current_dir(root)
            .env("PATH", env::join_paths(paths())?)
            .args([
                "-no-shell-escape",
                "-halt-on-error",
                "-interaction=nonstopmode",
                "-file-line-error",
            ])
            .arg(format!("-output-directory={}", tmp.display()))
            .arg(&input)
            .output()?;
        if !output.status.success() {
            let log = String::from_utf8_lossy(&output.stdout);
            let lines = log.lines().collect::<Vec<_>>();
            bail!(
                "{engine} 编译失败\n{}\n{}",
                lines[lines.len().saturating_sub(14)..].join("\n"),
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }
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
        pdf,
        pages,
        engine: engine.into(),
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
    fn detection() {
        assert_eq!(
            Format::detect(Path::new("论文.MARKDOWN")),
            Some(Format::Markdown)
        );
        assert_eq!(Format::detect(Path::new("论文.typ")), Some(Format::Typst));
        assert_eq!(Format::detect(Path::new("论文.tex")), Some(Format::Latex));
        assert_eq!(
            select("% !TeX program = lualatex", &["xelatex", "lualatex"]).unwrap(),
            "lualatex"
        );
        assert!(select("% !TeX program = sh", &["xelatex"]).is_err());
    }
    fn check(f: Format, s: &str) {
        let out = build(f, s.into(), None).unwrap();
        assert!(out.pdf.starts_with(b"%PDF"));
        assert!(out.pages[0].starts_with(b"\x89PNG"));
    }
    #[test]
    fn markdown_typography() {
        let render = |font: &str, size| {
            compile(Format::Markdown, "AuroraTex".into(), None, (font, size))
                .unwrap()
                .pages
                .remove(0)
        };
        let original = render("Libertinus Serif", 11);
        assert!(
            original != render("New Computer Modern", 11),
            "font selection"
        );
        assert!(original != render("Libertinus Serif", 20), "point size");
    }
    #[test]
    fn page_sizes() {
        let md = compile(
            Format::Markdown,
            "# 标题".into(),
            None,
            ("Libertinus Serif", 16),
        )
        .unwrap();
        assert!((aspect(&md.pages[0]) - 297. / 210.).abs() < 0.003);
        let typ = build(
            Format::Typst,
            "#set page(width: 20cm,height: 10cm)\nWide".into(),
            None,
        )
        .unwrap();
        assert!((aspect(&typ.pages[0]) - 0.5).abs() < 0.003);
    }
    #[test]
    fn builtin() {
        for f in [Format::Markdown, Format::Typst] {
            check(f, f.info().2);
        }
        check(Format::Markdown,"# 标题\n\n1. **加粗** [链接](https://example.org)\n2. *斜体*\n\n|甲|乙|\n|---|---|\n|a|b|\n\n```\n#panic(\"x\")\n```\n\n\"] #panic(\"x\")");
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
            let output = build(format, format.info().2.into(), None).unwrap();
            fs::write(&pdf, output.pdf).unwrap();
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
