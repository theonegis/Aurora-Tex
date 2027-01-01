//! Inspect a publisher archive in memory. No paths are materialized until the
//! author has selected the main file and the destination parent.
use super::*;
use anyhow::{ensure, Context as _, Result};
use std::io::{Cursor, Read};
use std::path::Component;

const ZIP_LIMIT: usize = 24 * 1024 * 1024;
const EXPANDED_LIMIT: usize = 80 * 1024 * 1024;
pub const TOO_LARGE: &str = "模板包过大或文件过多。";
pub const INVALID: &str = "模板包无效，请从出版商官网下载 ZIP 后导入。";
pub const NETWORK: &str = "下载失败，请重试或从官网下载 ZIP 后导入。";
pub const NO_MAIN: &str = "没有找到包含文档类声明的 UTF-8 主文件。";

pub struct Package {
    files: Vec<(PathBuf, Vec<u8>)>,
    pub mains: Vec<PathBuf>,
}

impl Package {
    pub fn read(bytes: &[u8], preferred: &str) -> Result<Self> {
        ensure!(bytes.len() <= ZIP_LIMIT, TOO_LARGE);
        let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).context(INVALID)?;
        ensure!(zip.len() <= 1024, TOO_LARGE);
        let mut remaining = EXPANDED_LIMIT;

        let mut files = Vec::new();
        for i in 0..zip.len() {
            let mut entry = zip.by_index(i).context(INVALID)?;
            let name = entry.name();
            ensure!(
                !entry.is_symlink() && !name.contains(['\\', ':', '\0']) && name.len() <= 512,
                INVALID
            );
            let path = Path::new(name);
            ensure!(
                path.components()
                    .all(|c| matches!(c, Component::Normal(_) | Component::CurDir)),
                INVALID
            );
            let hidden = path.components().any(|part| match part {
                Component::Normal(name) => {
                    name == "__MACOSX" || name.to_string_lossy().starts_with('.')
                }
                _ => false,
            });
            if entry.is_dir() || hidden {
                continue;
            }
            ensure!(entry.is_file() && path.file_name().is_some(), INVALID);
            let path = path.to_owned();
            ensure!(entry.size() <= remaining as u64, TOO_LARGE);
            let mut data = vec![];
            (&mut entry)
                .take(remaining as u64 + 1)
                .read_to_end(&mut data)
                .context(INVALID)?;
            ensure!(data.len() <= remaining, TOO_LARGE);
            ensure!(data.len() as u64 == entry.size(), INVALID);
            remaining -= data.len();
            // The publisher distributes sn-article with Windows-1252 smart quotes.
            if path.ends_with("sn-article.tex") && std::str::from_utf8(&data).is_err() {
                data = encoding_rs::WINDOWS_1252
                    .decode(&data)
                    .0
                    .into_owned()
                    .into_bytes();
            }
            files.push((path, data));
        }
        Self::from_files(files, preferred)
    }

    // TeX Live can install the publisher's example files compressed or plain.
    pub fn installed_acm() -> Result<Self> {
        const MISSING: &str = "未找到本机 acmart 样例，请导入官方 ZIP。";
        let kpse = engine::find("kpsewhich").context(MISSING)?;
        let dir = ["sample-sigconf.tex", "sample-sigconf.tex.gz"]
            .iter()
            .find_map(|name| {
                let out = std::process::Command::new(&kpse)
                    .args(["-format=TeX system documentation", name])
                    .output()
                    .ok()?;
                let path = PathBuf::from(std::str::from_utf8(&out.stdout).ok()?.trim());
                (out.status.success() && path.is_absolute() && path.is_file())
                    .then(|| path.parent().unwrap().to_owned())
            })
            .context(MISSING)?;
        let mut files = Vec::new();
        let mut left = EXPANDED_LIMIT;
        for entry in fs::read_dir(dir).context(MISSING)? {
            let entry = entry.context(MISSING)?;
            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };
            let plain = name.strip_suffix(".gz").unwrap_or(name);
            if !entry.file_type()?.is_file()
                || !matches!(
                    plain,
                    "sample-sigconf.tex"
                        | "sample-manuscript.tex"
                        | "sample-acmsmall.tex"
                        | "sample-base.bib"
                        | "software.bib"
                        | "abbrev.bib"
                        | "sample-franklin.png"
                        | "sampleteaser.pdf"
                )
            {
                continue;
            }
            let file = fs::File::open(entry.path())?;
            let reader: Box<dyn Read> = if plain == name {
                Box::new(file)
            } else {
                Box::new(flate2::read::GzDecoder::new(file))
            };
            let mut data = vec![];
            reader.take(left as u64 + 1).read_to_end(&mut data)?;
            ensure!(data.len() <= left, TOO_LARGE);
            left -= data.len();
            files.push((PathBuf::from(plain), data));
        }
        Self::from_files(files, "sample-sigconf.tex")
    }

    fn from_files(files: Vec<(PathBuf, Vec<u8>)>, preferred: &str) -> Result<Self> {
        let mut mains = Vec::new();
        for (path, data) in &files {
            if Format::detect(path) == Some(Format::Latex)
                && std::str::from_utf8(data).is_ok_and(|src| {
                    src.trim_start_matches('\u{FEFF}')
                        .lines()
                        .any(|line| line.trim_start().starts_with(r"\documentclass"))
                })
            {
                mains.push(path.clone());
            }
        }
        ensure!(!mains.is_empty(), NO_MAIN);
        mains.sort_by_key(|path| {
            let name = path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .to_ascii_lowercase();
            (
                !name.starts_with(preferred),
                name.contains("guide") || name.contains("doc"),
                path.components().count(),
                name,
            )
        });
        Ok(Self { files, mains })
    }

    pub fn create(
        &self,
        parent: &Path,
        prefix: &str,
        selected: usize,
    ) -> Result<(project::Project, String)> {
        let main = self.mains.get(selected).context(NO_MAIN)?;
        let dir = tempfile::Builder::new().prefix(prefix).tempdir_in(parent)?;
        for (relative, data) in &self.files {
            let path = dir.path().join(relative);
            fs::create_dir_all(path.parent().context(INVALID)?)?;
            fs::File::create_new(path)?.write_all(data)?;
        }
        let file = dir.path().join(main).canonicalize()?;
        let source = fs::read_to_string(&file)?;
        // The AGU example explicitly references wiley.bib but ships without it.
        // Start with an empty database rather than fabricating sample citations.
        if main.ends_with("agujournaltemplate.tex") && source.contains(r"\bibliography{wiley}") {
            let bib = file.with_file_name("wiley.bib");
            if !bib.try_exists()? {
                fs::File::create_new(bib)?;
            }
        }
        let mut project = project::Project::scan(dir.path().to_owned())?;
        project.master = Some(file);
        // Until all files are ready, an error cleans up just this new directory.
        let _ = dir.keep();
        Ok((project, source))
    }
}

pub async fn fetch(url: &'static str) -> Result<Vec<u8>> {
    let client = reqwest::Client::builder()
        .user_agent("AuroraTex/1.0 (LaTeX templates)")
        .timeout(Duration::from_secs(40))
        .https_only(true)
        .redirect_policy(reqwest::redirect::Policy::limited(5))
        .build()
        .context(NETWORK)?;
    let mut response = client
        .get(url)
        .send()
        .await
        .context(NETWORK)?
        .error_for_status()
        .context(NETWORK)?;
    ensure!(
        response.content_length().unwrap_or(0) <= ZIP_LIMIT as u64,
        TOO_LARGE
    );
    let mut bytes = vec![];
    while let Some(chunk) = response.chunk().await.context(NETWORK)? {
        ensure!(bytes.len() + chunk.len() <= ZIP_LIMIT, TOO_LARGE);
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

pub fn local(path: &Path) -> Result<Vec<u8>> {
    let mut bytes = vec![];
    fs::File::open(path)
        .context(INVALID)?
        .take(ZIP_LIMIT as u64 + 1)
        .read_to_end(&mut bytes)
        .context(INVALID)?;
    Ok(bytes)
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use core::prelude::v1::test;

    pub(crate) fn example(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut z = zip::ZipWriter::new(Cursor::new(vec![]));
        for (name, contents) in files {
            z.start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            z.write_all(contents).unwrap();
        }
        z.finish().unwrap().into_inner()
    }
    #[test]
    fn bad_paths_and_missing_mains_are_rejected() {
        for bad in [
            "../outside.tex",
            "/abs.tex",
            "foo/../../bar.tex",
            "a\\test.tex",
            "C:/name.tex",
        ] {
            let bytes = example(&[(bad, b"\\documentclass{book}")]);
            assert!(Package::read(&bytes, "").is_err(), "{bad}");
        }
        assert!(Package::read(
            &example(&[("test.tex", b"% \\documentclass{book}"), ("test.cls", b"")]),
            ""
        )
        .is_err());
        assert!(Package::read(b"<html>Access denied</html>", "").is_err());
    }
    #[test]
    fn keeps_resources_and_creates_distinct_projects() {
        let dir = tempfile::tempdir().unwrap();
        let zip = example(&[
            ("doc.tex", b"\\documentclass{article}"),
            (
                "sn/sn-article.tex",
                b"% \x93Numbered\x94\n\\documentclass{sn-jnl}",
            ),
            ("sn/bst/test.bst", b"test"),
        ]);
        let pkg = Package::read(&zip, "sn-article.tex").unwrap();
        assert_eq!(pkg.mains.len(), 2);
        let (first, text) = pkg.create(dir.path(), "paper-", 0).unwrap();
        let (second, _) = pkg.create(dir.path(), "paper-", 1).unwrap();
        assert!(text.contains("“Numbered”"));
        assert_ne!(first.folder, second.folder);
        assert!(first.master.unwrap().ends_with("sn/sn-article.tex"));
        assert!(second.master.unwrap().ends_with("doc.tex"));
        assert_eq!(
            fs::read(first.folder.unwrap().join("sn/bst/test.bst")).unwrap(),
            b"test"
        );
    }
}
