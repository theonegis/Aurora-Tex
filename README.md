# AuroraTex

用 Rust 和 GPUI 编写的中文桌面写作工具。在同一个窗口中编辑 Markdown、Typst 和 LaTeX，左侧浏览目录和项目文件，中间写源码，右侧阅读实时排版的 Markdown 或连续预览 PDF。适合从日常笔记到中文论文的写作。

[下载 AuroraTex 2.0.0 安装包并查看发行说明](https://github.com/theonegis/Aurora-Tex/releases/tag/v2.0.0)

## 开始写作

直接启动 AuroraTex 时，窗口默认没有打开的文稿。可以新建文稿、打开文件或打开文件夹。关闭最后一个标签后，窗口会回到空工作区。右键点击标签并选择「关闭所有标签」可以一次关闭全部文稿。若有未保存的修改，应用会逐一询问，取消后保留所有标签。

按 Ctrl+K（macOS 为 ⌘K）打开命令面板。

点击工具栏的「新建文稿」选择格式和模板，或直接打开 UTF-8 文稿。鼠标悬停在图标上可查看操作名称和快捷键。

主工具栏分为三个区域。左侧是文件、编译和导出，中间按导航、查找与定位、公式与插入、AI 与命令分组，右侧是布局、专注写作和设置。窗口较窄时自动收起中央按钮的辅助文字。高亮的布局按钮表示当前可见的面板。点击另一个工具可直接切换弹窗，再点当前按钮或按 Esc 收起。公式面板使用 LaTeX 默认的 Computer Modern 排版样张，鼠标悬停可查看将插入的内容。样张随软件安装，无需本机安装 TeX。

- Markdown 边输入边排版，阅读预览随窗口宽度和字号重排，仅手动选择「导出 PDF」并确认位置后生成 A4 PDF。
- Typst 在打开或新建时自动排版，停笔 400 毫秒后更新预览。编辑过程中保留上次的页面，最新排版完成后可导出 PDF。
- LaTeX 默认手动编译。点击工具栏中的循环箭头开启自动编译，每次修改后重新计时。默认停笔 30 秒后编译，可在「设置 → LaTeX → 自动编译延迟」输入 1–3600 秒并点击「应用」。随时点击三角形按钮即可立即编译。
- 预览先快速显示页面，滚动或缩放停止后，按窗口宽度、缩放比例和屏幕像素密度重绘可见页。内置 Typst 直接使用原始排版结果。LaTeX 和系统 Typst 借助 Poppler 重绘 PDF。预览缩放不会改变导出的 PDF。
- Typst 和 LaTeX 按文稿设置逐页显示纸张大小与方向。例如 Typst 可写 `#set page(paper: "a5", flipped: true)`，LaTeX 可在导言区写 `\usepackage[a5paper,landscape]{geometry}`。

| 文稿 | 排版方式 | 示例 |
| --- | --- | --- |
| Markdown（.md、.markdown） | 内置 CommonMark 解析器和 GPUI 连续阅读视图，支持标题、强调、引用、列表、链接、表格、任务项和代码块 | [极光笔记](examples/note.md) |
| Typst（.typ） | 内置 Typst 编译、PDF 导出和预览，支持相对路径引用本地文件 | [湖泊观测](examples/paper.typ) |
| LaTeX（.tex） | 自动检测系统 XeLaTeX、LuaLaTeX 和 pdfLaTeX，按此顺序优先选择。可用文件头 `% !TeX program = xelatex` 指定引擎 | [中文论文](examples/paper.tex) |

Markdown 和 Typst 可以离线使用，无需另装 Typst、Pandoc 或 TeX。当前 Markdown 预览显示图片的替代文字，HTML 按文本显示。Typst 项目以当前文稿目录为根目录，建议先保存再引用本地资源。

LaTeX 使用系统 TeX 发行版，中文示例需要 XeLaTeX 和 ctex。打开设置可以查看检测到的安装目录、程序路径与可用引擎。普通文稿连续排版两遍，文献处理流程见下文。所有 LaTeX 编译均关闭 shell escape。已保存的文稿将临时文件放入文稿同级的 `build/auroratex-文件名.tex/`，工具栏的垃圾桶按钮只清理当前文稿的编译文件，保留其他内容。未保存的文稿使用系统临时目录。安装 Poppler 的 `pdftocairo` 或 `pdftoppm` 可在窗口内预览 LaTeX，缺少预览工具时仍可导出 PDF。请只编译可信来源的文稿。

## 插入与格式

打开工具栏的「插入与格式」，左栏插入内容，右栏调整格式。操作会生成当前文稿格式的可编辑源码，可以用 Ctrl+Z（macOS 为 ⌘Z）撤销。

- **公式**　选择「可视化公式」，填写分式、根式、上下标、求和或积分。也可以先选中表达式，再选择公式结构。
- **表格**　在网格中快速选取尺寸（最多 5 行、6 列），或手动输入行数（1–50）和列数（1–20），按回车或点击「下一步」。填写时按 Tab 移到下一格。先在文稿中选中用制表符分列、换行分行的数据，可自动带入行列数和内容。LaTeX 和 Typst 可填写表题、选择首行作为表头。
- **图片**　选择本地文件，按需填写图注。LaTeX 和 Typst 可选图片宽度。独立 LaTeX 文稿会按需加载 `graphicx`，子文件需在主文件中加载该包。Typst 文稿目录外的图片会在确认时复制到文稿目录。
- **引用**　点击「参考文献」搜索文献库，或选中 DOI 后点击「通过 DOI 引用」。也可手动输入 DOI 或 doi.org 链接。点击「查询」后，只发送 DOI 给 [Crossref](https://www.crossref.org/documentation/retrieve-metadata/rest-api/)，找不到时再查询 [DataCite](https://support.datacite.org/docs/api-get-doi)。核对题名、作者、年份和目标路径后，点击「保存并引用」。该功能独立于 AI 设置。
- **段落**　LaTeX 和 Typst 支持左对齐、居中、右对齐和两端对齐。选中文字应用格式，未选择时作用于当前行。
- **列表**　选中多行后，点选编号（`1.`、`1)`、`a)`、`A.`、`i.`、`I.`）或符号（●、○、▪、–）。在空行操作会生成两项示例。光标放在生成的简单列表项中，点其他样式即可切换，重复点击同一样式可取消。Markdown 使用标准有序和无序列表。

DOI 引用要求先保存文稿。默认创建 `references.bib`，也可沿用文稿中声明的首个本地 `.bib` 文件，包括 `\bibliography`、`\addbibresource` 和单路径 `#bibliography`。在 LaTeX 子文件中引用时，请先在主文件声明文献库。相同 DOI 复用已有引用键，重名时自动添加后缀。撤销文稿编辑会保留已经写入的文献记录和复制的图片。

## AI 写作与修改审阅

AI 写作默认关闭，升级时已有的服务地址和密钥也不会自动启用 AI。打开「设置 → AI 写作」，手动打开「启用 AI 写作」。开启后，每次进入该设置页、切换配置、更换服务地址或输入密钥，AuroraTex 都会自动获取当前配置的模型列表。点击「测试连接」可立即重试并刷新列表。

在「API 配置」中为本机模型、远程服务或同一服务的不同账号分别建立配置。点击「新增配置」并填写名称、服务地址及所需的 API Key。点击「选择模型」搜索支持对话的模型，也可手动填写模型 ID。切换配置时会保留各自的输入。点击「应用」保存所有配置并使用选中的一份。

保存多份配置后，点击 AI 写作面板中「模型服务」下的配置名称即可切换，应用会记住上次选择。切换本身不会发送文稿。正在生成的请求仍使用发送时的配置。

测试连接只向基础地址追加 `/models` 并发起 GET 请求，不发送文稿，也不验证各个模型能否生成内容。若服务不提供列表，仍可手动指定支持 `/chat/completions` 的模型。关闭 AI 并应用后，已保存的服务配置会保留。

| 服务 | 基础地址 | 准备工作 |
| --- | --- | --- |
| [Ollama](https://docs.ollama.com/api/openai-models) | `http://127.0.0.1:11434/v1` | 下载模型并启动本机服务，可用 `ollama list` 核对已安装的模型 |
| [LM Studio](https://lmstudio.ai/docs/developer/openai-compat/models) | `http://127.0.0.1:1234/v1` | 准备好模型并开启本地服务器 |
| [OpenAI](https://developers.openai.com/api/reference/resources/models/methods/list) 或兼容服务 | `https://api.openai.com/v1` 或服务商提供的 HTTPS 基础地址 | 填写对应服务的 API Key |

本机服务允许留空密钥。API Key 按配置和服务地址保存在系统钥匙串中，不写入 `preferences.json`。即使两份配置指向同一地址，密钥也相互独立。钥匙串不可用时，新密钥仅在本次运行有效。升级时旧配置会保留原地址、模型和钥匙串关联。

编辑服务地址会清空该配置尚未提交的密钥输入框。要移除当前地址的密钥，点击「移除密钥」后应用。要移除整份配置及其密钥，点击「删除配置」，确认后点击「应用」。

1. 选中文字，点击浮栏中的星光按钮，或按 Ctrl+Shift+I（macOS 为 ⌘⇧I）。AI 面板临时占用预览区域。可以选择润色、校对、精简，也可以直接输入修改要求。
2. 检查服务地址、模型和字符数。点击「发送选区」只提交所选源码、文稿格式和修改要求。没有选区时按钮显示「发送全文」，会提交当前标签的全部源码，包括未保存的内容和注释。每次最多 128 KiB 源码。其他标签、引用文件和项目目录不会随附发送。
3. 在「行内」或「双栏」对照当前句段。点红字保留原文，点绿字采用修改。也可以用箭头逐处定位，按「接受」或「拒绝」处理下划线标出的改动。「全部接受」和「全部拒绝」只处理待审项。点击 LaTeX 计数可跳到涉及命令或公式的待审项。标有「关联修改」的两处一起决定。
4. 「原文」和「AI 改稿」始终显示本轮完整快照。「最终稿」只包含已接受的修改，待审部分暂时保留原文。点击「撤回决定」可逐次回退，包括整批决定。「放弃本轮」会清除本轮选择，保留编辑器内容。
5. 处理完所有建议后会自动进入「最终稿」。检查措辞、公式、引用键和排版命令，点击「应用到文稿」一次写回。若原文发生变化，应用会被拦截。写回后可按 Ctrl+Z 或 ⌘Z 一次撤销。请检查排版后**手动保存**，保存后该标签恢复常规自动保存。

按 Esc 或再次点击 AI 按钮恢复预览，切换标签后可继续之前的审阅。关闭标签或退出应用后，不保留尚未应用的审阅结果。更多设计依据见[同类工具调研与审阅方案](docs/ai-review.md)。

## Markdown 阅读样式

点击底栏的「实时排版」或打开「设置 → Markdown」，通过图片选择模板。大样张使用本机字体显示中英文混排效果。点击「应用」后，所有打开的 Markdown 标签同步切换样式，文稿源码保持原样。

| 经典书卷 | 简洁笔记 | 学术期刊 |
| --- | --- | --- |
| ![全衬线黑标题](assets/markdown/classic.png) | ![全无衬线黑标题](assets/markdown/clear.png) | ![无衬线标题、衬线正文和标题分隔线](assets/markdown/journal.png) |
| **蓝墨文稿** | **海岸手册** | **专栏随笔** |
| ![全衬线蓝标题和分隔线](assets/markdown/azure.png) | ![全无衬线蓝标题和竖线](assets/markdown/coast.png) | ![衬线蓝标题和无衬线正文](assets/markdown/column.png) |

模板按系统可用字体分别匹配中文和西文。选择模板会恢复模板的正文默认字体，保留字号。可再次分别指定中西文字体，正文大小可调为 8–40 pt。预览缩放只改变屏幕阅读大小。PDF 导出使用内置 Typst、当前编辑内容和已应用的样式，分页与换行取决于 A4 版心。深色模式下阅读文字会调亮，导出保留浅色纸面。

## 模板与编译引擎

- 新建 Typst 或 LaTeX 文稿时，可选择空白文稿、入门示例、学术论文、实验报告、16∶9 演示文稿和个人简历。模板随应用安装，选择后在独立标签中编辑，保存时再指定路径。
- 通过「新建文稿 → LaTeX → 出版商模板」按需获取 15 种期刊和会议模板，也可以导入官方 ZIP。选定主文件和保存位置后，软件会创建独立项目，保留配套文件。详见[出版商模板与投稿指南](docs/publisher-templates.md)。
- LaTeX 的「中文写作」另含[中文通用文稿](templates/chinese.tex)、[中文学位论文](templates/thesis.tex)和[中文书籍](templates/book.tex)。建议安装 ctex 并使用 XeLaTeX。学位论文提供通用结构，提交前请按学校要求调整格式。
- LaTeX 工具栏的包裹图标可展开引擎列表，悬停显示当前选择。选择 XeLaTeX、LuaLaTeX 或 pdfLaTeX 会覆盖当前标签的引擎指令，关闭标签后失效，源文件保持原样。选回「自动识别」优先读取编译入口文件的引擎指令。
- 手动模式下切换引擎后，请点击编译按钮。自动模式下切换后立即重编。循环箭头高亮时表示自动编译已开启。

## 多文档与项目

- 打开文件时可以多选。点击带格式图标的标签切换文稿，编辑内容、撤销记录、预览和缩放随标签保留。当前标签有独立底色，其他标签悬停时显示关闭按钮。标签栏右端的「＋」可新建文稿。圆点表示有未保存的修改。双击文件名会选中扩展名前的部分，按 Enter 确认改名，按 Esc 取消。已有的引用路径需手动更新。
- 工具栏可分别显示或隐藏侧栏、编辑器和预览。点击「目录」中的标题跳转。「文件」支持选择文件夹和刷新，点击星标指定本次会话的 LaTeX 主文件，再点一次取消。独立的 LaTeX 论文无需指定主文件。
- 设定主文件后，项目内的 LaTeX 文稿统一以它为编译入口。建议将子文件放在主文件目录内，使用 `\input{chapters/intro}` 引用。编译时用临时副本读取打开标签中尚未保存的修改。修改子文件后请重新编译需要更新的标签。
- 点击底栏左侧的编译状态查看问题、行号和修复提示。点击可定位的问题跳转到对应文件。底栏还显示光标行列、字符数和编码。
- 在「公式与符号 → 常用」点击「可视化公式」，或在命令面板搜索同名命令。可选分式、根式、上标、下标、求和或积分，按结构填写各项并查看生成的源码。Tab 切换输入框，Enter 确认，Esc 取消。可提前选中单行表达式或重新编辑该面板生成的简单公式。复杂嵌套表达式作为整体处理。LaTeX 和 Markdown 生成 LaTeX 数学源码，Typst 生成原生数学语法。布局参考 [VisualTeX 的公式编辑器](https://github.com/paulhe666/visualtex#公式编辑器)。
- 公式面板按常用、希腊字母、高等数学、线性代数和概率统计分类。希腊字母分大小写各 24 个。在「高等数学」中可插入带或不带大括号的多行公式与分段函数，在「线性代数」中可插入矩阵、行列式和方程组。LaTeX 与 Typst 插入可编辑的公式源码，Markdown 插入 Unicode 文本。
- 点击查找按钮后展开替换，可单次替换或全部替换当前文稿。

## 自动保存和恢复

「设置 → 编辑器 → 保存与恢复」可开关自动保存，默认每 30 秒保存有修改的文件，间隔可设为 1–3600 秒。点击「应用」后生效。LaTeX 的自动编译延迟单独设置。

每 5 秒检查所有标签，把有修改的草稿备份到本机应用数据目录下的 `AuroraTex/recovery/`。关闭自动保存后仍保留崩溃恢复。未命名文稿只备份草稿。输入法正在组字时跳过本次保存。外部修改、文件只读或保存失败时保留草稿并提示手动处理。

异常退出后，再次启动会将备份作为「已恢复」标签打开。请检查后另存为。正常保存或明确放弃修改后会清除对应备份。

## 项目搜索与替换

在侧栏选择「搜索」或按 Ctrl+Shift+F（macOS 为 ⌘⇧F）。选择文件夹后搜索项目内的 Markdown、Typst 和 LaTeX 源文件。未选择文件夹时搜索已打开且有文件路径的标签。搜索区分大小写，按原文匹配，优先使用编辑器里的最新内容。按 Enter 搜索，点击结果跳到匹配处。

「全部替换」会再次核对文件和编辑内容，如有变化请重新搜索。结果放入各文件的标签页，逐份确认后手动保存。可以在各标签中单独撤销这次替换。列表最多展示 300 条结果，替换范围包含全部匹配。

## 智能补全与参考文献

- 在 LaTeX 中输入 `\sec`、`\begin{ali`、`\ref{` 或 `\cite{`，用方向键选择，Enter 接受，Esc 关闭。补全会读取项目中的标签和文献键。Typst 支持 `#hea` 等函数和 `@` 引用。
- 侧栏「文献」读取项目和当前文件同目录中的 `.bib`，也可用「导入 .bib」临时添加文献库。可按作者、题名和引用键搜索，点击插入引用。手动导入只建立索引，仍需在文稿中声明文献库。从侧栏点选已有条目时，Typst 插入 `@key`，需要在文稿中添加 `#bibliography("refs.bib")`。Markdown 插入 `[@key]` 文本，内置预览保留原文。
- LaTeX 在首次排版后根据 `.aux` 或 `.bcf` 自动运行系统 BibTeX 或 Biber，成功后再排版两遍。可在「设置 → LaTeX → 参考文献」查看两项工具的路径。使用相对路径时先保存主文稿。

| 后端 | 文献库声明与文末输出 | 正文引用 |
| --- | --- | --- |
| BibTeX | 在文末写 `\bibliographystyle{plain}` 和 `\bibliography{refs}` | `\cite{key}` |
| Biber | 在导言区写 `\usepackage[backend=biber]{biblatex}` 和 `\addbibresource{refs.bib}`，在文末写 `\printbibliography` | `\cite{key}` |

## 编辑与阅读

- 三种格式都有浅色和深色语法着色。Markdown 区分标题、强调、链接和代码，Typst 按语法树着色，LaTeX 识别常用命令、数学符号和注释。着色仅用于编辑器。
- 从目录、编译问题或文档标签跳转后，使用工具栏的左右箭头返回或前进。点击底栏行列号或工具栏的双横线图标可输入行号，按 Enter 跳转，Esc 取消。
- 拖动编辑器与预览之间的分隔条调整宽度，双击恢复等分。双向箭头可交换左右位置。按 F8 进入全宽专注写作模式，再按一次恢复先前布局。
- 点击 PDF 页码输入目标页，点击缩放百分比恢复 100%。预览栏的链条按钮可直接切换同步滚动。

## 预览定位与同步滚动

双击预览文字，编辑器会跳到最近的源码位置。反向定位可点击预览栏的纸笔图标或按 Ctrl+Shift+J（macOS 为 ⌘⇧J），预览会短暂标出光标对应的位置。手动定位与同步滚动开关相互独立。修改后请先更新预览。

内置 Typst 可定位到字形对应的字符，Markdown 定位到段落等内容块的起始行。LaTeX 使用 SyncTeX 提供的行列信息，缺少列信息时跳到行首。指定主文件后，可从 PDF 跳到子文件。系统 Typst 缺少源码位置数据，支持按比例同步滚动。

「设置 → 编辑器 → 同步滚动」默认开启。两侧都有滚动空间时，滚动任一侧，另一侧会跟随，编辑光标和选区保持原位。定位以视口上方约三分之一处为基准，考虑软换行、页间距和缩放。

- LaTeX 使用 SyncTeX 和 Poppler 的 `pdfinfo` 读取当前文件的源码行与页面位置。
- 内置 Typst 按字形的源码位置定位。Markdown 按块记录源码行，使用 GPUI 测得的实际位置同步滚动。
- 系统 Typst、缺少定位数据的文档按滚动进度联动。多栏、浮动图表及长段落内的位置为近似值。切换标签后使用各自最近一次编译的预览。

## 中文与外观

- 界面可切换简体中文或 English。行号与自动换行默认开启，软换行仅影响显示，默认不加换行标记。可显示缩进参考线，Tab 默认插入 2 个空格，可调为 1–8 个。
- Typst 默认使用内置的 [0.15.1](https://github.com/typst/typst/releases/tag/v0.15.1) 版本。设置中可以切换为检测到的系统版本，也可以手动选择 Typst 可执行文件。
- 编辑器通过 GPUI 原生输入接口处理预编辑、候选词上屏和取消输入。Linux 使用 Wayland text-input-v3 或 X11 XIM，需要桌面环境和输入法配合。建议安装 Noto Sans CJK SC 和 Noto Serif CJK SC。
- Wayland 下，窗口边框和标题栏按钮随桌面环境提供的能力调整。使用客户端装饰时，可拖动工具栏空白区移动窗口，支持窗口菜单的桌面还可在此右键打开菜单。
- 在「设置」中分别选择界面和编辑器的字体与字号。编辑器默认使用系统等宽字体。鼠标位于字体列表内时，滚轮只移动列表。Typst、LaTeX 的排版字体由文稿控制。设置保存在系统配置目录的 `AuroraTex/preferences.json`。
- 「设置 → 外观」提供浅色、深色、跟随系统三种模式，默认跟随系统。九种强调色可独立选择，默认极光青。旧版本的「墨」配置会迁移为深色模式，其他旧配色保留浅色外观。
- 顶栏沿用BiliMusic的浅青渐变和细边线，随主题色调整。顶栏只保留窗口控件和工作区功能，不显示应用图标或名称。配置文件中的 `"mica": false` 可切换为纯色。各平台的标题栏和工具栏合并为40点高的单行顶栏。macOS的窗口按钮位于左侧，全屏时自动收起。Windows和使用客户端装饰的Linux窗口将按钮放在右侧。
- 在设置中预览外观和字体，点击「应用」或按 Ctrl+S（macOS 为 ⌘S）保存并应用，当前设置页保持打开。点击返回箭头或按 Esc 回到文稿，放弃上次应用之后的修改。字体列表展开时，第一次按 Esc 只收起列表。

| 操作 | Linux / Windows | macOS |
| --- | --- | --- |
| 新建文稿 | Ctrl+N | ⌘N |
| 打开 | Ctrl+O | ⌘O |
| 保存 / 另存为 | Ctrl+S / Ctrl+Shift+S | ⌘S / ⌘⇧S |
| 下一个 / 上一个标签 | Ctrl+Tab / Ctrl+Shift+Tab | Ctrl+Tab / Ctrl+Shift+Tab |
| 项目搜索 | Ctrl+Shift+F | ⌘⇧F |
| 展开或收起 AI 写作（需先启用） | Ctrl+Shift+I | ⌘⇧I |
| 在预览定位光标 | Ctrl+Shift+J | ⌘⇧J |
| 转到行 | Ctrl+L | ⌘L |
| 进入或退出专注写作 | F8 | F8 |
| 关闭标签 | Ctrl+W | ⌘W |
| 退出 AuroraTex | 关闭主窗口 | ⌘Q |
| 刷新预览或编译 | Ctrl+Enter | ⌘Enter |
| 设置 | Ctrl+, | ⌘, |

macOS 的应用、文件和窗口菜单使用系统快捷键，可在「系统设置 → 键盘 → 键盘快捷键 → App 快捷键」按菜单名称改键。退出时会逐一检查所有标签中的未保存修改。

## 从源码运行

使用近期稳定版 Rust 和平台对应的 GPUI 构建依赖。macOS 需要 Xcode 命令行工具。Linux 需要图形桌面、Vulkan 驱动、字体和 X11 / Wayland 开发库。

```sh
cargo run --locked
cargo run --locked -- examples/paper.typ examples/note.md
cargo test --locked
```

修改 `src/math.rs` 的公式列表后，可用 Python 3.10+、LaTeX 和 dvisvgm 执行 `python3 scripts/render-math.py`，重新生成矢量样张。

安装 XeLaTeX、ctex、中文字体、Poppler、BibTeX、Biber、biblatex 和系统 Typst 后，可用 `cargo test --locked -- --include-ignored` 运行中文 PDF 文本提取和系统排版测试。

输入法自动化测试覆盖 GPUI 组合文本接口，Linux 桌面实机兼容性仍需验证。

## 构建安装包

在对应平台安装 Rust 及 GPUI 的构建依赖后，从仓库根目录执行。脚本从项目读取版本号，在 `dist/` 生成当前架构的安装包。

| 平台 | 命令 | 输出和依赖 |
| --- | --- | --- |
| macOS | `./scripts/package-macos.sh` | DMG，拖入 Applications 安装。默认本地临时签名，可通过 `CODESIGN_IDENTITY` 指定证书。公证需单独处理。 |
| Linux | `./scripts/package-linux.sh` | 根据 os-release 中的 ID 和 ID_LIKE 选择 DEB 或 RPM。Debian/Ubuntu 需要 dpkg-dev，Fedora 等需要 rpm-build。其他包格式暂不支持。 |
| Windows | `.\scripts\package-windows.ps1` | PowerShell 和 NSIS 3 生成当前用户的 EXE 安装包，附带开始菜单快捷方式和卸载程序。 |

Linux 默认根据发行版选择包格式。已安装两套打包工具的构建机也可通过 `--format deb` 或 `--format rpm` 指定格式。

在 GitHub Actions 中从 `main` 手动运行 Desktop release，或推送与 Cargo.toml 版本匹配的 `vX.Y.Z` 标签。工作流在三个系统完成打包后，连同 `SHA256SUMS` 和 `releases/vX.Y.Z.md` 发行说明一起发布。

脚本默认使用临时构建目录并在结束时清理。若已指定 `CARGO_TARGET_DIR`，构建缓存由调用者管理。安装包包含图标和许可文件。LaTeX 和 Poppler 仍由用户的系统提供。

## 软件信息与许可

在「设置 → 关于 AuroraTex」查看版本、作者联系方式、个人主页和许可证。若希望支持后续开发，可以点击微信或支付宝收款码放大查看。打赏完全自愿。

AuroraTex 采用 [PolyForm Noncommercial License 1.0.0](LICENSE)。商业使用请参阅[商业授权说明](COMMERCIAL-LICENSE.md)。第三方组件和资源保留各自的许可，包括 [GPUI Component](vendor/gpui-component/LICENSE-APACHE) 及下方列出的图标。

## 致谢

感谢 [FeatherTex](https://github.com/framrt/FeatherTex) 的作者和贡献者。AuroraTex 的源码编辑与预览分栏、编译和导出流程参考了 FeatherTex 的部分交互设计。AuroraTex 使用 GPUI 独立实现，界面与主题设计借鉴 AuroraPDF。

工具栏分组和宽度适配参考了 [Oleafly](https://github.com/Oleafly/Oleafly)。应用操作图标使用 [Tabler Icons Outline 3.63.0](https://github.com/tabler/tabler-icons/tree/v3.63.0/icons/outline)（[MIT 许可](assets/tabler/LICENSE)）。文稿类型标志来自 [Simple Icons](https://github.com/simple-icons/simple-icons) 14.2.0（[CC0](assets/simple/LICENSE)）。所选 SVG 编译进应用，运行时无需联网。安装包同时保留 GPUI Component 随附图标的 [Lucide 许可](assets/lucide/LICENSE)。

Linux 客户端窗口按钮复用 AuroraPDF 的实现及其 Colloid GTK 符号图标。Required Notice: Copyright (c) 2026 Zhenyu Tan. AuroraPDF was originally created by Zhenyu Tan (https://theonegis.github.io).
