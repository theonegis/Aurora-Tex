use crate::{
    engine::Output,
    issues::{Issue, Issues},
};
use anyhow::{Context, Result};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
pub fn detect() -> Option<PathBuf> {
    crate::engine::find("typst").or_else(|| {
        dirs::home_dir()
            .map(|h| {
                h.join(".cargo/bin")
                    .join(format!("typst{}", std::env::consts::EXE_SUFFIX))
            })
            .filter(|p| p.is_file())
    })
}
pub fn version(path: &Path) -> Result<String> {
    let out = Command::new(path).arg("--version").output()?;
    let value = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    anyhow::ensure!(
        out.status.success() && value.starts_with("typst "),
        "请选择有效的 Typst 程序"
    );
    Ok(value)
}
pub fn compile(exe: &Path, source: &str, path: Option<&Path>) -> Result<Output> {
    let temp = tempfile::tempdir()?;
    let root = path.and_then(Path::parent).unwrap_or(temp.path());
    let pdf = temp.path().join("output.pdf");
    let mut warnings = vec![];
    for file in [pdf.clone(), temp.path().join("page-{0p}.png")] {
        let mut cmd = Command::new(exe)
            .current_dir(root)
            .args(["compile", "--diagnostic-format", "short", "-"])
            .arg(file)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .context("系统 Typst 启动失败，请检查设置中的路径")?;
        let sent = cmd.stdin.take().unwrap().write_all(source.as_bytes());
        let result = cmd.wait_with_output()?;
        if !result.status.success() {
            let error = String::from_utf8_lossy(&result.stderr);
            let mut items = vec![];
            for s in error.lines().filter(|l| l.contains("error:")).take(20) {
                let (location, msg) = s.split_once("error:").unwrap();
                let mut fields = location.trim().trim_end_matches(':').rsplitn(3, ':');
                fields.next();
                let line = fields
                    .next()
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|n| n.checked_sub(1));
                let file = fields
                    .next()
                    .filter(|s| s.ends_with(".typ"))
                    .map(|s| root.join(s));
                items.push(Issue::new(file, line, msg.trim().into()));
            }
            if items.is_empty() {
                items.push(Issue::new(
                    None,
                    None,
                    error.lines().next().unwrap_or("Typst 编译失败").into(),
                ));
            }
            return Err(Issues(items).into());
        }
        if warnings.is_empty() {
            for l in String::from_utf8_lossy(&result.stderr)
                .lines()
                .filter(|l| l.contains("warning:"))
            {
                warnings.push(Issue::warning(None, None, l.to_owned()));
            }
        }
        sent?;
    }
    let mut paths = fs::read_dir(temp.path())?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "png"))
        .collect::<Vec<_>>();
    paths.sort();
    let pages = paths
        .into_iter()
        .map(fs::read)
        .collect::<std::io::Result<Vec<_>>>()?;
    Ok(Output {
        anchors: vec![],
        warnings,
        pdf: fs::read(pdf)?,
        pages,
        engine: "系统 Typst".into(),
    })
}
#[test]
#[ignore = "requires system Typst"]
fn external() {
    let exe = detect().unwrap();
    assert!(version(&exe).unwrap().starts_with("typst "));
    let out = compile(&exe, "= 你好\n#pagebreak()\n第二页", None).unwrap();
    assert_eq!(out.pages.len(), 2);
    assert!(out.pdf.starts_with(b"%PDF"));
    assert!(compile(&exe, "#bad()", None).is_err());
}
