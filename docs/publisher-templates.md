# LaTeX 出版商模板

打开「新建文稿 → LaTeX → 出版商模板」，选择期刊或会议对应的模板。按需下载模板包，也可以导入已从官网取得的 ZIP。核对主文件，选择存放项目的目录。AuroraTex 会新建一个独立文件夹，保留模板附带的图片、文献和样式文件。检查源码后再手动编译。

同一出版商的不同期刊可能指定不同的文档类、引文格式或匿名审稿选项。投稿前请核对目标期刊或会议的作者指南。下表链接到出版商的说明或文档类的发布页，便于查找更新。主文件名可能随版本变化。

| 出版商或学会 | 建议选择的主文件 | 使用提示 |
| --- | --- | --- |
| [Springer Nature](https://support.springernature.com/en/support/solutions/articles/6000250920-latex-template-package-for-article-book-submissions) | `sn-article.tex` | 使用 [sn-jnl 期刊模板](https://www.overleaf.com/latex/templates/springer-nature-latex-template/myxmhdsbzkyd)。核对文档类选项中的参考文献样式，保留 `bst/` 目录。 |
| [Elsevier · elsarticle](https://www.elsevier.com/researcher/author/policies-and-guidelines/latex-instructions) | `elsarticle-template-num.tex` | 数字引用。需要作者和年份时可选 `elsarticle-template-harv.tex`。 |
| [Elsevier · CAS](https://www.elsevier.com/researcher/author/policies-and-guidelines/latex-instructions) | `cas-sc-template.tex` 或 `cas-dc-template.tex` | 前者为单栏，后者为双栏。包内另有带正文的示例。 |
| [IEEE · 期刊](https://ctan.org/pkg/ieeetran) | `bare_jrnl.tex` | IEEEtran 通用期刊起稿文件。特定学会的期刊可能要求同包中的其他版本。 |
| [IEEE · 会议](https://conferences.ieeeauthorcenter.ieee.org/write-your-paper/authoring-tools-and-templates/) | `bare_conf.tex` | 采用 [IEEEtran](https://ctan.org/pkg/ieeetran) 会议模式，注意核对纸张尺寸及页数。 |
| [ACM · SIGCONF](https://www.acm.org/publications/proceedings-template) | `sample-sigconf.tex` | [acmart](https://ctan.org/pkg/acmart) 的会议示例。部分会议初审要求单栏或匿名稿，请遵照征稿说明。 |
| [Wiley · PDF Design](https://authors.wiley.com/author-resources/Journal-Authors/Prepare/latex-template.html) | `Optimal-Design-layout.tex` | 按期刊调整选项，保留随包提供的字体和样式文件。 |
| [Oxford Academic](https://academic.oup.com/pages/for-authors/journals/preparing-and-submitting-your-manuscript) | `oup-authoring-template.tex` | 查看官方支持的期刊列表，按要求选择版式及引文选项。 |
| [Frontiers](https://www.frontiersin.org/guidelines/author-guidelines) | `frontiers.tex` | 依期刊选择 Harvard 或 Vancouver。补充材料有单独的主文件。 |
| [APS · Physical Review](https://journals.aps.org/revtex) | `apssamp.tex` | [REVTeX](https://ctan.org/pkg/revtex) 包中的 `sample/aps/` 目录。 |
| [AIP Publishing](https://pubs.aip.org/pages/author-instructions) | `aipsamp.tex` | [REVTeX](https://ctan.org/pkg/revtex) 包中的 `sample/aip/` 目录。 |
| [Copernicus Publications](https://publications.copernicus.org/for_authors/manuscript_preparation.html) | `template.tex` | 在文档类选项中填入期刊缩写，保留配套的 `copernicus.cfg`。 |
| [MDPI · ACS 引文格式](https://www.mdpi.com/authors/latex) | `template_ACS_*.tex` | 年份后缀取决于下载包版本，需保留 `Definitions/`。ACS 在此指引文格式。 |
| [PLOS](https://journals.plos.org/plosone/s/latex) | `plos_latex_template.tex` | 使用随包提供的 Vancouver 引文样式。 |
| [AGU](https://www.agu.org/publications/authors/journals/submission-checklists) | `agujournaltemplate.tex` | 采用 [AGU 官方仓库](https://github.com/AGU-Publications/agujournal2025-latex-template) 的 `agujournal2025` 文档类。 |

## 下载和编译

若自动下载失败，请通过上表中的来源页获取 ZIP，保留目录结构后导入。下载得到的网页或单独的 PDF 无法作为模板包导入。对于 ACM，也可以点击「使用本机 TeX Live」，直接读取本机安装的 acmart 样例和附带的文献、图片。

模板包最多 24 MiB，解压后最多 80 MiB、1024 项。软件会识别含有文档类声明的 UTF-8 主文件，并兼容 Springer Nature 的旧版 Windows-1252 主文件。首次打开项目时不会自动编译，后续编辑沿用你的自动编译设置。

在自动模式下，AuroraTex 检测到 Copernicus 文档类，或同时检测到 PLOS 文献样式和禁用连字命令时，会优先选择已安装的 pdfLaTeX。手动选择的引擎和文件头的引擎指令优先。Springer Nature 包中的 EPS 示例图可用 XeLaTeX 排版，使用 pdfLaTeX 时可能需要先转换图片。

APS 和 AIP 默认打开附有参考文献的官方示例。若选择精简起稿文件 `apstemplate.tex` 或 `aiptemplate.tex`，需将占位文献库名称替换为实际文件名。AGU 官方示例引用了未附带的 `wiley.bib`，创建项目时会补建空文件。请用真实文献替换示例中的占位引用。

Wiley PDF Design 包中的 `wileyNJD-Chicago.bst` 有五个重复的标签函数定义。如果 BibTeX 仅报告这五处错误且完整生成了文献列表，AuroraTex 会继续排版并保留警告。投稿前请核对引用和排序。

若提示缺少 `.cls`、`.sty` 或 `.bst` 文件，请先核对主文件和项目目录，再检查本机 TeX 发行版中是否已安装对应宏包。例如 [elsarticle](https://ctan.org/pkg/elsarticle) 和 [REVTeX](https://ctan.org/pkg/revtex) 的发布包可能只附带类文件的生成源码。若文档指定了 pdfLaTeX、XeLaTeX 或 LuaLaTeX，请使用匹配的编译引擎。

模板由各出版商、学会或文档类维护者发布，单独获取。模板、字体、徽标和示例图片的许可可能各不相同。再次分发前请核对包内的说明和各文件的许可声明。
