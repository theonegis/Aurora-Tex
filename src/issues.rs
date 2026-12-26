use std::{
    fmt,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug)]
pub struct Issue {
    pub path: Option<PathBuf>,
    pub line: Option<usize>,
    pub summary: String,
    pub hint: String,
    pub detail: String,
}
#[derive(Debug)]
pub struct Issues(pub Vec<Issue>);
impl fmt::Display for Issues {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0[0].summary)
    }
}
impl std::error::Error for Issues {}
impl Issue {
    pub fn warning(path: Option<PathBuf>, line: Option<usize>, detail: String) -> Self {
        let (summary, hint) = if detail.contains("undefined")
            || detail.contains("Reference")
            || detail.contains("Citation")
        {
            ("引用未解析", "检查标签、引用键和参考文献。")
        } else if detail.contains("font") {
            ("字体已替换", "请确认所选字体已安装。")
        } else if detail.contains("full") {
            ("排版间距异常", "请检查过长的行、公式和图片宽度。")
        } else {
            ("编译警告", "已生成 PDF，请核对相关内容。")
        };
        Self {
            path,
            line,
            summary: summary.into(),
            hint: hint.into(),
            detail,
        }
    }
    pub fn new(path: Option<PathBuf>, line: Option<usize>, detail: String) -> Self {
        let msg = detail.to_lowercase();
        let (summary, hint) =
            if msg.contains("undefined control sequence") || msg.contains("unknown variable") {
                (
                    "命令或变量未定义",
                    "检查拼写，以及是否已导入相应宏包或模块。",
                )
            } else if msg.contains("missing $") {
                (
                    "数学模式标记缺失",
                    "检查公式两端的 $，正文中的下划线需转义。",
                )
            } else if msg.contains("file not found")
                || msg.contains("not found")
                || msg.contains("can't find file")
            {
                (
                    "找不到引用文件",
                    "检查相对于主文件的路径、文件名大小写和所需宏包。",
                )
            } else if msg.contains("font") {
                ("字体加载失败", "检查字体名称，确认该字体已在系统中安装。")
            } else if msg.contains("unclosed")
                || msg.contains("missing }")
                || msg.contains("ended by")
                || msg.contains("runaway")
                || msg.contains("file ended")
            {
                (
                    "括号或环境未闭合",
                    "从标记行向前检查括号、引号和环境的起止位置。",
                )
            } else if msg.contains("expected") || msg.contains("unexpected") {
                ("语法不完整", "检查此处及上一行的参数、标点与分隔符。")
            } else if msg.contains("引擎") || msg.contains("tex live") {
                (
                    "编译引擎不可用",
                    "在设置中确认系统发行版与文稿指定的引擎一致。",
                )
            } else {
                ("编译未完成", "检查附近的语法、引用路径和排版设置。")
            };
        Self {
            path,
            line,
            summary: summary.into(),
            hint: hint.into(),
            detail,
        }
    }
}

pub fn latex(log: &str, root: &Path, main: Option<&Path>, overlay: Option<&Path>) -> Issues {
    let mut found = vec![];
    let lines: Vec<_> = log.lines().collect();
    for (i, s) in lines.iter().enumerate() {
        for (pos, _) in s.match_indices(':') {
            let Some((number, message)) = s[pos + 1..].split_once(':') else {
                continue;
            };
            let Ok(number) = number.parse::<usize>() else {
                continue;
            };
            let file = Path::new(s[..pos].trim());
            let relative = file.strip_prefix("./").unwrap_or(file);
            let path = if file.file_name().is_some_and(|n| n == "aurora.tex") && file.is_absolute()
            {
                main.map(Path::to_owned)
            } else {
                let local = overlay
                    .and_then(|d| relative.strip_prefix(d).ok())
                    .unwrap_or(relative);
                Some(root.join(local))
            };
            let mut detail = message.trim().to_owned();
            if let Some(context) = lines
                .iter()
                .skip(i + 1)
                .take(5)
                .find(|s| s.starts_with("l."))
            {
                detail.push_str("  ");
                detail.push_str(context.trim());
            }
            found.push(Issue::new(path, number.checked_sub(1), detail));
            break;
        }
        if found.len() == 20 {
            break;
        }
    }
    if found.is_empty() {
        let line = lines.iter().find_map(|s| {
            s.strip_prefix("l.")?
                .split_whitespace()
                .next()?
                .parse::<usize>()
                .ok()?
                .checked_sub(1)
        });
        let message = lines
            .iter()
            .find(|s| s.starts_with('!'))
            .or_else(|| lines.iter().find(|s| s.contains("Error:")))
            .copied()
            .unwrap_or("未生成 PDF，请检查主文件、导言区和依赖。");
        found.push(Issue::new(
            main.map(Path::to_owned),
            line,
            message.to_owned(),
        ));
    }
    Issues(found)
}
