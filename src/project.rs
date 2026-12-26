use crate::Format;
use anyhow::{ensure, Context, Result};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Default)]
pub struct Project {
    pub folder: Option<PathBuf>,
    pub bibs: Vec<PathBuf>,
    pub files: Vec<PathBuf>,
    pub master: Option<PathBuf>,
}
impl Project {
    pub fn scan(folder: PathBuf) -> Result<Self> {
        let folder = folder.canonicalize()?;
        let mut dirs = vec![folder.clone()];
        let mut bibs = vec![];
        let mut files = vec![];
        while let Some(dir) = dirs.pop() {
            for entry in fs::read_dir(dir)? {
                let entry = entry?;
                let kind = entry.file_type()?;
                let name = entry.file_name();
                if name.to_string_lossy().starts_with('.') {
                    continue;
                }
                let path = entry.path();
                if kind.is_dir()
                    && !matches!(
                        name.to_str(),
                        Some("build" | "target" | "node_modules" | "@eaDir")
                    )
                {
                    dirs.push(path);
                } else if kind.is_file()
                    && path
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("bib"))
                {
                    bibs.push(path);
                } else if kind.is_file() && Format::detect(&path).is_some() {
                    files.push(path);
                }
            }
        }
        files.sort();
        bibs.sort();
        Ok(Self {
            folder: Some(folder),
            files,
            bibs,
            master: None,
        })
    }
    pub fn refresh(&mut self) -> Result<()> {
        if let Some(folder) = &self.folder {
            let mut next = Self::scan(folder.clone())?;
            next.master = self.master.clone().filter(|p| next.files.contains(p));
            *self = next;
        }
        Ok(())
    }
    pub fn target<'a>(&'a self, path: Option<&'a Path>) -> Option<&'a Path> {
        let active = path?;
        if let Some(main) = self.master.as_deref() {
            if Format::detect(active) == Some(Format::Latex)
                && self
                    .folder
                    .as_ref()
                    .is_some_and(|root| active.starts_with(root))
            {
                return Some(main);
            }
        }
        Some(active)
    }
}

pub fn filename(name: &str, format: Format) -> Result<String> {
    let name = name.trim();
    ensure!(
        !name.is_empty() && !name.contains(['/', '\\', ':', '\0']) && name != "." && name != "..",
        "请输入有效文件名"
    );
    let name = if Path::new(name).extension().is_none() {
        format!("{name}.{}", format.info().1)
    } else {
        name.to_owned()
    };
    ensure!(
        Format::detect(Path::new(&name)) == Some(format),
        "请保留原文件类型 .{}",
        format.info().1
    );
    Ok(name)
}
pub fn rename(old: &Path, name: &str) -> Result<PathBuf> {
    let new = old.with_file_name(name);
    if old == new {
        return Ok(new);
    }
    // A hard link reserves the new name atomically without replacing another file.
    ensure!(old.symlink_metadata()?.is_file(), "只能重命名普通文件");
    fs::hard_link(old, &new).context("无法改名，请检查重名文件和目录权限")?;
    if let Err(err) = fs::remove_file(old) {
        let _ = fs::remove_file(&new);
        return Err(err.into());
    }
    Ok(new)
}

pub struct Heading {
    pub line: usize,
    pub depth: usize,
    pub title: String,
}
pub fn headings(format: Format, text: &str) -> Vec<Heading> {
    use pulldown_cmark::{Event, Parser, Tag, TagEnd};
    let mut result = vec![];
    if format == Format::Markdown {
        let starts: Vec<_> = text.match_indices('\n').map(|(i, _)| i).collect();
        let mut item = None;
        for (event, range) in Parser::new(text).into_offset_iter() {
            match event {
                Event::Start(Tag::Heading { level, .. }) => {
                    item = Some(Heading {
                        line: starts.partition_point(|i| *i < range.start),
                        depth: level as usize - 1,
                        title: String::new(),
                    })
                }
                Event::Text(t) | Event::Code(t) => {
                    if let Some(h) = &mut item {
                        h.title.push_str(&t);
                    }
                }
                Event::End(TagEnd::Heading(_)) => {
                    if let Some(h) = item.take() {
                        result.push(h);
                    }
                }
                _ => {}
            }
        }
        return result;
    }
    let mut literal = false;
    for (line, raw) in text.lines().enumerate() {
        let s = raw.trim();
        if format == Format::Typst {
            if s.starts_with("```") {
                literal = !literal;
                continue;
            }
            let n = s.bytes().take_while(|b| *b == b'=').count();
            if !literal && n > 0 && s[n..].starts_with(char::is_whitespace) {
                result.push(Heading {
                    line,
                    depth: n - 1,
                    title: s[n..].trim().into(),
                });
            }
        } else {
            if s.starts_with(r"\begin{verbatim}") || s.starts_with(r"\begin{lstlisting}") {
                literal = true;
            }
            if s.starts_with(r"\end{verbatim}") || s.starts_with(r"\end{lstlisting}") {
                literal = false;
            }
            if literal {
                continue;
            }
            for (depth, cmd) in [
                "part",
                "chapter",
                "section",
                "subsection",
                "subsubsection",
                "paragraph",
            ]
            .iter()
            .enumerate()
            {
                let Some(rest) = s.strip_prefix('\\').and_then(|s| s.strip_prefix(cmd)) else {
                    continue;
                };
                let mut rest = rest.trim_start_matches('*').trim_start();
                if rest.starts_with('[') {
                    rest = rest.split_once(']').map_or("", |(_, s)| s.trim_start());
                }
                if let Some(title) = rest.strip_prefix('{') {
                    let mut braces = 0;
                    let end = title
                        .char_indices()
                        .find_map(|(i, c)| {
                            match c {
                                '{' => braces += 1,
                                '}' if braces == 0 => return Some(i),
                                '}' => braces -= 1,
                                _ => {}
                            }
                            None
                        })
                        .unwrap_or(title.len());
                    result.push(Heading {
                        line,
                        depth,
                        title: title[..end].to_owned(),
                    });
                    break;
                }
            }
        }
    }
    if let Some(min) = result.iter().map(|h| h.depth).min() {
        for h in &mut result {
            h.depth -= min;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn outlines() {
        for (f, s) in [
            (Format::Markdown, "# **摘要**\n\n## 结果\n```\n# 跳过\n```"),
            (Format::Typst, "= 摘要\n\n== 结果\n```\n= 跳过\n```"),
            (
                Format::Latex,
                "\\section*{摘要}\n% \\section{忽略}\n\\subsection[短]{结果}",
            ),
        ] {
            let h = headings(f, s);
            assert_eq!(h.len(), 2);
            assert_eq!(h[0].title, "摘要");
            assert_eq!((h[1].line, h[1].depth, h[1].title.as_str()), (2, 1, "结果"));
        }
    }
    #[test]
    fn files() -> Result<()> {
        let d = tempfile::tempdir()?;
        let dir = d.path().canonicalize()?;
        fs::create_dir(dir.join("章节"))?;
        fs::create_dir(dir.join("build"))?;
        fs::write(dir.join("build/skip.tex"), "")?;
        let a = dir.join("main.tex");
        let b = dir.join("章节/一.tex");
        fs::write(&a, "main")?;
        fs::write(&b, "chapter")?;
        let mut p = Project::scan(dir.clone())?;
        assert_eq!(p.files.len(), 2);
        p.master = Some(a.clone());
        assert_eq!(p.target(Some(&b)), Some(a.as_path()));
        assert!(filename("../x", Format::Latex).is_err());
        fs::write(dir.join("other.tex"), "other")?;
        assert!(rename(&a, "other.tex").is_err());
        let new = rename(&a, &filename("新论文", Format::Latex)?)?;
        assert_eq!(fs::read_to_string(new)?, "main");
        assert!(!a.exists());
        Ok(())
    }
}
