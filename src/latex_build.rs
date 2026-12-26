//! Each source owns one marked directory. Never recursively delete a project's build tree.
use anyhow::{ensure, Context, Result};
use std::{
    fs,
    path::{Path, PathBuf},
};
const MARKER: &str = ".auroratex-owner";
fn location(source: &Path) -> Result<(PathBuf, PathBuf, String)> {
    let base = source.parent().context("文稿路径无效")?.join("build");
    let name = source
        .file_name()
        .and_then(|s| s.to_str())
        .context("文件名无效")?;
    let work = base.join(format!("auroratex-{name}"));
    Ok((base, work, format!("AuroraTex v1\n{name}")))
}
fn directory(path: &Path) -> Result<()> {
    ensure!(
        path.symlink_metadata()?.is_dir(),
        "拒绝访问链接或非目录 {}",
        path.display()
    );
    Ok(())
}
fn owned(work: &Path, owner: &str) -> Result<()> {
    directory(work)?;
    let marker = work.join(MARKER);
    ensure!(
        marker.symlink_metadata().is_ok_and(|m| m.is_file())
            && fs::read_to_string(marker)? == owner,
        "目录未由 AuroraTex 创建，已保留 {}",
        work.display()
    );
    Ok(())
}
fn generated(name: &str) -> bool {
    matches!(
        name,
        "aurora.tex"
            | "aurora.synctex"
            | "aurora.synctex.gz"
            | "aurora.pdf"
            | "aurora.log"
            | "aurora.aux"
            | "aurora.out"
            | "aurora.toc"
            | "aurora.lof"
            | "aurora.lot"
            | "aurora.nav"
            | "aurora.snm"
            | "aurora.vrb"
            | "aurora.bcf"
            | "aurora.bbl"
            | "aurora.blg"
            | "aurora.bbl-SAVE-ERROR"
            | "aurora.bcf-SAVE-ERROR"
            | "aurora-blx.bib"
            | "aurora.run.xml"
            | "aurora.idx"
            | "aurora.fls"
            | "aurora.xdv"
    ) || is_preview(name)
}
pub fn is_preview(name: &str) -> bool {
    name.strip_prefix("preview-")
        .and_then(|s| s.strip_suffix(".png"))
        .is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
}
fn remove_outputs(work: &Path) -> Result<()> {
    for item in fs::read_dir(work)? {
        let entry = item?;
        if generated(&entry.file_name().to_string_lossy()) {
            ensure!(entry.file_type()?.is_file(), "临时目录中有异常文件");
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}
pub fn prepare(source: &Path) -> Result<PathBuf> {
    let (base, work, owner) = location(source)?;
    if !base.try_exists()? {
        fs::create_dir(&base)?;
    }
    directory(&base)?;
    if work.try_exists()? {
        owned(&work, &owner)?;
        remove_outputs(&work)?;
    } else {
        fs::create_dir(&work)?;
        fs::write(work.join(MARKER), owner)?;
    }
    Ok(work)
}
pub fn clean(source: &Path) -> Result<&'static str> {
    let (base, work, owner) = location(source)?;
    if !base.try_exists()? {
        return Ok("没有需要清理的文件");
    }
    directory(&base)?;
    if !work.try_exists()? {
        return Ok("没有需要清理的文件");
    }
    owned(&work, &owner)?;
    remove_outputs(&work)?;
    for item in fs::read_dir(&work)? {
        if item?.file_name() != MARKER {
            return Ok("已清理编译文件，保留其他内容");
        }
    }
    fs::remove_file(work.join(MARKER))?;
    fs::remove_dir(work)?;
    if fs::read_dir(&base)?.next().is_none() {
        fs::remove_dir(base)?;
    }
    Ok("已清理当前文稿的编译目录")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn protects_neighbors() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let source = dir.path().join("论文.tex");
        let work = prepare(&source)?;
        let other = prepare(&dir.path().join("other.tex"))?;
        fs::write(work.join("preview-12.png"), "")?;
        fs::write(work.join("saved.pdf"), "user")?;
        clean(&source)?;
        assert!(other.exists() && !work.join("preview-12.png").exists());
        assert_eq!(fs::read_to_string(work.join("saved.pdf"))?, "user");
        fs::remove_file(work.join(MARKER))?;
        assert!(clean(&source).is_err() && prepare(&source).is_err());
        Ok(())
    }
    #[cfg(unix)]
    #[test]
    fn refuses_link() -> Result<()> {
        let d = tempfile::tempdir()?;
        std::os::unix::fs::symlink(d.path(), d.path().join("build"))?;
        assert!(prepare(&d.path().join("a.tex")).is_err());
        Ok(())
    }
}
