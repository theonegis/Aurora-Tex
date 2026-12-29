use crate::Workspace;
impl Workspace {
    pub fn tr<'a>(&self, key: &'a str) -> &'a str {
        if !self.style_settings().english {
            return key;
        }
        match key {
            "AI 写作" => "AI writing",
            "API 配置" => "API profiles",
            "配置" => "Profile",
            "新增配置" => "Add profile",
            "配置名称" => "Profile name",
            "删除配置" => "Delete profile",
            "确认删除" => "Confirm deletion",
            "应用后将删除当前配置及其保存的密钥。" => "Applying will remove this profile and its saved keys.",
            "点击应用保存所有配置，并使用当前选中的配置。" => "Click Apply to save all profiles and use the selected one.",
            "无法保存配置，仍使用原配置。" => "Could not save the change. The previous profile is still active.",
            "启用 AI 写作" => "Enable AI writing",
            "默认关闭。开启后将连接所选服务，自动获取模型列表。" => "Off by default. Enabling connects to the selected provider to list models.",
            "自动查询模型列表。点击应用后即可在编辑器中使用 AI。" => "Models are listed automatically. Click Apply to enable AI in the editor.",
            "AI 写作已关闭。" => "AI writing is off.",
            "测试连接" => "Test connection",
            "连接成功，服务未返回可用模型。" => "Connected. The service returned no models.",
            "正在获取模型列表…" => "Fetching models…",
            "选择模型" => "Select model",
            "搜索模型" => "Search models",
            "没有匹配的模型" => "No matching models",
            "选择支持对话的模型，也可手动填写模型 ID。" => "Select a chat model or enter its ID manually.",
            "测试连接仅查询模型列表，不发送文稿或生成内容。" => "Connection tests only list models. No document is sent or content generated.",
            "连接超时，请稍后重试。" => "Connection timed out. Try again later.",
            "认证失败，请检查 API Key 和模型列表权限。" => "Access denied. Check your API key and permission to list models.",
            "找不到模型列表接口，请检查基础地址或手动填写模型 ID。" => "Model endpoint not found. Check the base URL or enter a model ID manually.",
            "无法获取模型列表，请检查服务地址或稍后重试。" => "Could not list models. Check the URL or try again later.",
            "未收到有效的模型列表，请检查基础地址或手动填写模型 ID。" => "Invalid model list. Check the base URL or enter a model ID manually.",
            "模型列表过大，请手动填写模型 ID。" => "The model list is too large. Enter the model ID manually.",
            "AI 写作  ⇧⌘I" => "AI writing  ⇧⌘I",
            "AI 写作  Ctrl+Shift+I" => "AI writing  Ctrl+Shift+I",
            "AI 设置" => "AI settings",
            "收起 AI 写作" => "Hide AI writing",
            "模型服务" => "Model provider",
            "正在生成修改建议…" => "Generating suggestions…",
            "连接本机模型或填写云端 API Key，即可对比原文和改稿。" => "Connect a local model or enter an API key to compare edits with your original.",
            "配置模型" => "Set up a model",
            "润色" => "Polish",
            "校对" => "Proofread",
            "精简" => "Shorten",
            "仅纠正拼写、语法和标点错误。" => "Correct spelling, grammar and punctuation only.",
            "删去冗余表达，保留论据和结论。" => "Remove redundancy while keeping the evidence and conclusions.",
            "润色行文，保留原意和学术术语。" => "Polish the writing while preserving the meaning and technical terms.",
            "修改要求" => "Instructions",
            "发送选区" => "Send selection",
            "发送全文" => "Send document",
            "仅发送选中文字和修改要求。接受前不会更改文稿。" => "Only the selection and instructions will be sent. Changes require your approval.",
            "将发送当前文稿全文和修改要求。可先在编辑器中选择一段文字。" => "This sends the full document and instructions. Select text in the editor to limit the scope.",
            "差异" => "Diff",
            "原文" => "Original",
            "AI 改稿" => "AI draft",
            "待审" => "Pending",
            "原文行" => "Original line",
            "上一处" => "Previous change",
            "下一处" => "Next change",
            "全部拒绝" => "Reject all",
            "全部接受" => "Accept all",
            "接受" => "Accept",
            "拒绝" => "Reject",
            "＋ AI 改稿" => "+ AI draft",
            "− 原文" => "− Original",
            "删除此处" => "Delete this text",
            "在此插入" => "Insert here",
            "服务地址" => "Base URL",
            "填写基础地址，例如 http://127.0.0.1:11434/v1。" => "Enter the base URL, such as http://127.0.0.1:11434/v1.",
            "模型名称" => "Model ID",
            "点击应用后，将移除此地址的密钥。" => "Apply to remove the key for this URL.",
            "本机可留空。密钥按配置和地址保存在系统钥匙串中，留空保留原密钥。" => "Optional for local models. Keys are saved per profile and URL in your system keychain. Leave blank to keep the current key.",
            "移除密钥" => "Remove key",
            "OpenAI 兼容服务" => "OpenAI-compatible service",
            "请等待钥匙串操作完成。" => "Wait for the keychain update to finish.",
            "正在更新系统钥匙串…" => "Updating system keychain…",
            "已更新系统钥匙串。" => "System keychain updated.",
            "部分密钥未能保存或移除，请检查系统钥匙串。未保存的新密钥仅本次运行有效。" => "Some keys could not be saved or removed. Check the system keychain. Unsaved keys work only for this session.",
            "请在 AI 设置中填写此地址的 API Key。" => "Enter the API key for this URL in AI settings.",
            "请输入 HTTPS 服务地址或本机 HTTP 地址，不含密钥、参数或片段。" => "Use HTTPS or local HTTP without credentials, query parameters or fragments.",
            "未收到有效改稿，请检查模型和服务地址。" => "No valid revision returned. Check the model and base URL.",
            "回复不完整，请缩小选区后重试。" => "Incomplete response. Retry with a smaller selection.",
            "无法初始化网络连接。" => "Could not initialize the network client.",
            "请求超时，请缩小选区或稍后重试。" => "Request timed out. Select less text or try later.",
            "连接失败，请检查服务地址和模型服务是否已启动。" => "Connection failed. Check the URL and make sure the server is running.",
            "请求过多或额度不足，请稍后重试。" => "Rate or quota limit reached. Try again later.",
            "服务拒绝了请求，请检查地址、模型名称和输入长度。" => "Request rejected. Check the URL, model ID and input length.",
            "回复过长，请缩小选区。" => "Response too long. Select less text.",
            "文稿已变化。请拒绝剩余建议，再重新生成。" => "The document changed. Reject remaining suggestions and try again.",
            "请先完成输入法选词。" => "Finish composing text first.",
            "已取消请求。" => "Request cancelled.",
            "请先设置模型名称。" => "Set a model ID first.",
            "请输入修改要求。" => "Enter instructions.",
            "选区已变化，请确认发送范围。" => "Selection changed. Check the scope before sending.",
            "请先输入或选择需要修改的文字。" => "Enter or select text to edit first.",
            "内容超过 128 KiB，请选择较短的段落。" => "Text exceeds 128 KiB. Select a shorter passage.",
            "AI 未提出修改。" => "No changes suggested.",
            "已接受修改，可撤销。请检查后手动保存。" => "Changes accepted. You can undo them. Save manually after review.",
            "已拒绝待审修改。" => "Pending changes rejected.",
            "阅读预览"=>"Reading view",
            "经典书卷"=>"Classic",
            "简洁笔记"=>"Minimal",
            "学术期刊"=>"Journal",
            "蓝墨文稿"=>"Blue Ink",
            "海岸手册"=>"Coast",
            "专栏随笔"=>"Column",
            "全衬线 · 黑色标题"=>"Serif · Black",
            "全无衬线 · 黑色标题"=>"Sans · Black",
            "无衬线标题 · 衬线正文"=>"Sans title · Serif body",
            "全衬线 · 蓝色标题"=>"Serif · Blue",
            "全无衬线 · 蓝色标题"=>"Sans · Blue",
            "衬线标题 · 无衬线正文"=>"Serif title · Sans body",
            "中文字体"=>"Chinese font",
            "西文字体"=>"Latin font",
            "跟随模板"=>"Use template",
            "排版模板"=>"Style gallery",
            "实时排版"=>"Live preview",
            "定位到预览中的当前段落"=>"Reveal paragraph in preview",
            "正在导出 PDF…"=>"Exporting PDF…",
            "请先完成输入法选词，再导出 PDF"=>"Finish composing text before exporting",
            "PDF 导出失败"=>"PDF export failed",
            "选择模板将恢复该模板的中西文字体，保留字号。"=>"Selecting a style resets both body fonts and keeps the type size.",
            "连续阅读，仅导出 PDF 时分页。"=>"Continuous preview. Pagination applies only to PDF export.",

            "选择 Markdown 排版模板" => "Choose a Markdown style",
            "查看编译问题" => "Show build issues",
            "请先完成输入法选词，再保存文稿" => "Finish composing text before saving",
            "Esc 放弃未应用的更改" => "Esc to discard unapplied changes",
            "设置已应用" => "Settings applied",
            "⌘S 应用" => "⌘S to apply",
            "Ctrl+S 应用" => "Ctrl+S to apply",
            "显示侧栏" => "Show sidebar",
            "隐藏侧栏" => "Hide sidebar",
            "显示编辑器" => "Show editor",
            "隐藏编辑器" => "Hide editor",
            "显示预览" => "Show preview",
            "隐藏预览" => "Hide preview",
            "同时打开编辑器和预览后可交换位置" => "Show both panes to swap positions",
            "新建文稿  ⌘N" => "New document  ⌘N",
            "新建文稿  Ctrl+N" => "New document  Ctrl+N",
            "开启同步滚动" => "Enable linked scrolling",
            "关闭同步滚动" => "Disable linked scrolling",
            "请选择项目中的文件" => "Select a project file",
            "当前预览没有可用的源码位置" => "No source mapping in this preview",
            "定位光标所在的 PDF 位置" => "Reveal cursor in PDF",
            "仅列出前 300 处，全部替换作用于所有匹配。" => "Showing the first 300. Replace all affects every match.",
            "份文件无法读取" => "unreadable files",
            "份文件" => "files",
            "处匹配" => "matches",
            "内容已变化，请重新搜索" => "Contents changed. Search again.",
            "替换已暂存，请逐个标签检查后保存" => "Replacements staged. Review and save each tab.",
            "替换后请检查各标签并手动保存。" => "Review each tab and save changes manually.",
            "全部替换" => "Replace all",
            "替换为" => "Replace with",
            "查找内容" => "Find",
            "已打开的文件" => "Open files",
            "打开文件夹" => "Open folder",
            "搜索" => "Search",
            "搜索中…" => "Searching…",
            "项目搜索" => "Project search",
            "仅显示前 100 条，请缩小搜索范围。" => "Showing the first 100. Narrow your search.",
            "搜索题名、作者或引用键，点击插入引用。" => "Search by title, author or key. Click to cite.",
            "导入 .bib" => "Import .bib",
            "文献" => "Library",
            "请检查文献库路径、引用键和文献工具版本。" => "Check the bibliography path, citation key and backend version.",
            "参考文献处理失败" => "Bibliography processing failed",
            "根据编译生成的 .aux 或 .bcf 自动选择工具。" => "Select the backend automatically from the .aux or .bcf file.",
            "未检测到" => "Unavailable",
            "参考文献" => "Bibliography",
            "待手动保存" => "Manual save required",
            "恢复草稿写入失败，请手动保存" => "Backup failed. Save manually.",
            "已恢复草稿，请另存为" => "Draft recovered. Use Save As.",
            "恢复草稿不可用" => "Recovery unavailable",
            "已恢复" => "Recovered",
            "原文件发生变化或不可写，请另存为" => "File changed or read-only. Use Save As.",
            "原文件发生变化或不可写，已保留草稿" => "File changed or read-only. Draft retained.",
            "已自动保存" => "Saved automatically",
            "可设为 1–3600 秒。" => "Choose from 1 to 3600 seconds.",
            "每 5 秒备份修改中的草稿，未命名文稿只保存草稿。" => "Back up edits every 5 seconds. Untitled documents are saved as drafts.",
            "保存间隔" => "Save interval",
            "自动保存" => "Auto-save",
            "保存与恢复" => "Saving and recovery",
            "仅调整显示，保留文件中的换行。" => {
                "Wrap long lines without editing the file."
            }
            "使用本机安装的 Typst 命令行程序。" => "Use a local Typst executable.",
            "停止编辑后等待 1–3600 秒。" => "Wait 1–3600 seconds after typing stops.",
            "在编辑器与预览之间双向跟随阅读位置。" => {
                "Keep the editor and preview in sync."
            }
            "复制路径" => "Copy path",
            "关于 AuroraTex" => "About AuroraTex",
            "作者" => "Author",
            "联系方式" => "Contact",
            "个人主页" => "Website",
            "项目主页" => "Repository",
            "版权声明" => "Copyright",
            "支持作者" => "Support the author",
            "微信" => "WeChat Pay",
            "支付宝" => "Alipay",
            "查看许可证" => "View license",
            "欢迎自愿打赏，支持 Aurora 系列工具的开发。点击收款码可放大。" => "Support the development of Aurora apps with an optional tip. Click a code to enlarge it.",
            "商业使用请联系作者获取书面授权。" => "Contact the author for written commercial licensing.",
            "外观" => "Appearance",
            "外观模式" => "Color mode",
            "工作区" => "Workspace",
            "强调色" => "Accent color",
            "自动编译已开启，点击切换为手动" => "Auto-build on · Switch to manual",
            "手动编译，点击开启自动编译" => "Manual build · Enable auto-build",
            "编译引擎" => "LaTeX engine",
            "自动识别" => "Detect",
            "仅用于当前标签。自动识别优先读取主文件的引擎指令。" => {
                "This tab only. Detect follows the main file’s engine directive first."
            }
            "排版引擎" => "Typesetting engine",
            "放大" => "Zoom in",
            "文档格式" => "Document formats",
            "正文排版" => "Body text",
            "浅色" => "Light",
            "深色" => "Dark",
            "界面字体" => "Interface font",
            "纸张尺寸" => "Paper size",
            "编译" => "Build",
            "编译模式" => "Build mode",
            "编辑器字体" => "Editor font",
            "编辑行为" => "Editing",
            "缩小" => "Zoom out",
            "跟随系统" => "System",
            "路径已复制" => "Path copied",
            "返回文稿" => "Back to document",
            "返回" => "Back",
            "随 AuroraTex 安装，可离线排版。" => {
                "Included with AuroraTex. Works offline."
            }

            "同步滚动" => "Sync scrolling",
            "显示行号" => "Line numbers",
            "自动换行" => "Word wrap",
            "缩进参考线" => "Indent guides",
            "Tab 空格数" => "Spaces per Tab",
            "自动换行仅影响显示，保留原文件的换行。" => {
                "Wrapping only changes the display. Line breaks are preserved."
            }
            "该文件已在其他标签中打开" => "This file is already open in another tab.",
            "新建文稿" => "New document",
            "打开  ⌘O" => "Open  ⌘O",
            "打开  Ctrl+O" => "Open  Ctrl+O",
            "保存  ⌘S" => "Save  ⌘S",
            "保存  Ctrl+S" => "Save  Ctrl+S",
            "另存为  ⇧⌘S" => "Save as  ⇧⌘S",
            "另存为  Ctrl+Shift+S" => "Save as  Ctrl+Shift+S",
            "公式与符号" => "Formulas and symbols",
            "查找与替换" => "Find and replace",
            "侧栏" => "Sidebar",
            "编辑器" => "Editor",
            "预览" => "Preview",
            "手动" => "Manual",
            "自动" => "Auto",
            "清理当前文稿的 build 编译文件" => "Clean build files",

            "立即编译  ⌘Enter" => "Build  ⌘Enter",
            "立即编译  Ctrl+Enter" => "Build  Ctrl+Enter",
            "导出 PDF" => "Export PDF",
            "设置  ⌘," => "Settings  ⌘,",
            "设置  Ctrl+," => "Settings  Ctrl+,",
            "上一页" => "Previous page",
            "下一页" => "Next page",
            "未命名" => "Untitled",
            "文稿" => "Document",
            "还原" => "Restore",
            "最大化" => "Maximize",
            "最小化" => "Minimize",
            "关闭" => "Close",
            "关闭标签" => "Close tab",
            "界面" => "UI",
            "正文" => "Text",
            "默认字体" => "Default",
            "系统等宽字体" => "System monospace",
            "常用公式" => "Formulas",
            "希腊字母" => "Greek",
            "常用" => "Common",
            "运算与关系" => "Operators and relations",
            "集合" => "Sets",
            "小写" => "Lowercase",
            "大写" => "Uppercase",
            "高等数学" => "Calculus",
            "极限与微分" => "Limits and derivatives",
            "积分与级数" => "Integrals and series",
            "多行公式" => "Multiline equations",
            "线性代数" => "Linear algebra",
            "矩阵与行列式" => "Matrices and determinants",
            "向量与矩阵运算" => "Vectors and matrix operations",
            "概率统计" => "Probability & stats",
            "概率与分布" => "Probability and distributions",
            "期望、方差与抽样" => "Expectation, variance and sampling",
            "LaTeX 发行版" => "LaTeX distributions",
            "自动编译延迟" => "Auto-build delay",
            "秒" => "sec",
            "应用" => "Apply",
            "当前延迟" => "Current delay",
            "未检测到 LaTeX 发行版" => "No LaTeX distribution found",
            "安装路径" => "Location",
            "程序路径" => "Binaries",
            "内置" => "Built-in",
            "系统" => "System",
            "选择程序" => "Browse…",
            "未检测到系统 Typst" => "No system Typst found",
            "界面语言" => "Language",
            "主题颜色" => "Theme",
            "界面与编辑器" => "Interface and editor",
            "设置" => "Settings",

            "暖红" => "Red",
            "橙" => "Orange",
            "黄" => "Yellow",
            "绿" => "Green",
            "极光青" => "Aurora",
            "蓝" => "Blue",
            "紫" => "Purple",
            "堇紫" => "Violet",
            "墨" => "Ink",
            "确认改名" => "Rename",
            "取消" => "Cancel",
            "双击修改文件名" => "Double-click to rename",
            "目录" => "Outline",
            "文件" => "Files",
            "问题" => "Issues",
            "添加章节标题后，目录会自动更新。" => {
                "Add a heading to populate the outline."
            }
            "选择文件夹" => "Open folder",
            "刷新" => "Refresh",
            "此目录没有支持的文稿" => "No supported documents in this folder.",
            "取消主文件" => "Unpin main file",
            "设为主文件" => "Set as main file",
            "选择项目目录后，点击星标指定 LaTeX 主文件。" => {
                "Open a folder and click the star to set the main LaTeX file."
            }
            "暂无编译问题" => "No build issues",
            "当前文稿" => "Current document",
            "行" => "Ln",
            "列" => "Col",
            "字符" => "characters",
            "编译中" => "Building",
            "等待编译" => "Scheduled",
            "编译成功" => "Build succeeded",
            "编译失败" => "Build failed",
            "编译警告" => "Build warning",
            "待编译" => "Ready to build",
            "引用未解析" => "Unresolved reference",
            "检查标签、引用键和参考文献。" => {
                "Check labels, citation keys and bibliography entries."
            }
            "字体已替换" => "Font substituted",
            "请确认所选字体已安装。" => "Check that the selected font is installed.",
            "排版间距异常" => "Spacing issue",
            "请检查过长的行、公式和图片宽度。" => {
                "Check long lines, formulas and image widths."
            }
            "已生成 PDF，请核对相关内容。" => {
                "PDF generated. Check the affected content."
            }
            "命令或变量未定义" => "Unknown command or variable",
            "检查拼写，以及是否已导入相应宏包或模块。" => {
                "Check spelling and package or module imports."
            }
            "数学模式标记缺失" => "Missing math delimiter",
            "检查公式两端的 $，正文中的下划线需转义。" => {
                "Check paired dollar signs and escape underscores in prose."
            }
            "找不到引用文件" => "File missing",
            "检查相对于主文件的路径、文件名大小写和所需宏包。" => {
                "Check paths relative to the main file, capitalization and installed packages."
            }
            "字体加载失败" => "Font unavailable",
            "检查字体名称，确认该字体已在系统中安装。" => {
                "Check the font name and installation."
            }
            "括号或环境未闭合" => "Unclosed group or environment",
            "从标记行向前检查括号、引号和环境的起止位置。" => {
                "Check preceding braces, quotes and environment pairs."
            }
            "语法不完整" => "Incomplete syntax",
            "检查此处及上一行的参数、标点与分隔符。" => {
                "Check arguments and punctuation here and on the previous line."
            }
            "编译引擎不可用" => "Engine unavailable",
            "在设置中确认系统发行版与文稿指定的引擎一致。" => {
                "Check the engine and installation in Settings."
            }
            "编译未完成" => "Build incomplete",
            "检查附近的语法、引用路径和排版设置。" => {
                "Check syntax, paths and typesetting options."
            }
            "手动编译 · 按编译按钮更新预览" => "Manual mode · click Build to refresh",
            "等待实时预览…" => "Updating preview…",
            "当前文档有未保存的修改。确定放弃修改吗？" => {
                "Discard unsaved changes to this document?"
            }
            "已就绪" => "Ready",
            "请选择 .md、.typ 或 .tex 文件" => "Choose a .md, .typ or .tex file",
            "已保存" => "Saved",
            "正在排版…" => "Typesetting…",
            "PDF 已生成，安装 Poppler 可在此预览" => {
                "PDF generated. Install Poppler for preview."
            }
            "请选择有效的 Typst 程序" => "Select a valid Typst executable",
            "请保留编辑器或预览" => "Keep the editor or preview visible",
            "有效范围" => "Valid range",
            "转到行" => "Go to line",
            "转到页" => "Go to page",
            "转到行  ⌘L" => "Go to line  ⌘L",
            "转到行  Ctrl+L" => "Go to line  Ctrl+L",
            "跳转" => "Go",
            "上一个编辑位置" => "Go back",
            "下一个编辑位置" => "Go forward",
            "交换编辑与预览位置" => "Swap editor and preview",
            "退出专注模式  F8" => "Exit focus mode  F8",
            "专注写作  F8" => "Focus mode  F8",
            "恢复 100%" => "Reset to 100%",
            "拖动调整宽度，双击恢复等分" => {
                "Drag to resize, double-click to split evenly"
            }
            "排版引擎未找到该字体，已使用备用字体。" => {
                "Font unavailable to the typesetter. Showing the fallback font."
            }
            "已取消主文件" => "Main file unpinned",
            "该错误来自项目以外的文件" => "This issue is outside the project",
            "已重命名，请同步检查文稿中的文件引用" => {
                "Renamed. Check references to the previous filename."
            }
            "请输入 1 到 3600 秒" => "Enter 1 to 3600 seconds",
            "请等待排版结束" => "Wait for the build to finish",
            "未保存的文稿使用系统临时目录" => {
                "Unsaved documents use a temporary folder"
            }
            "请先编译预览" => "Build before exporting",
            "请选择 PDF 文件" => "Choose a PDF file",
            "PDF 已导出" => "PDF exported",
            "请输入有效文件名" => "Enter a valid filename",
            "无法改名，请检查重名文件和目录权限" => {
                "Rename failed. Check for duplicates and folder permissions."
            }
            "已清理当前文稿的编译目录" => "Build folder cleaned",
            "已清理编译文件，保留其他内容" => {
                "Build files removed. Other files retained."
            }
            "没有需要清理的文件" => "No build files to clean",
            "目标已存在，请直接选择完整文件名" => {
                "File exists. Select the full filename."
            }
            "主文件" => "Main file",
            "系统 Typst" => "System Typst",
            "内置 Typst" => "Built-in Typst",
            "子文件需要位于主文件目录或其下级目录中" => {
                "The chapter must be inside the main file's directory."
            }
            "请安装 TeX Live、MacTeX 或 MiKTeX" => "Install TeX Live, MacTeX or MiKTeX",
            "插入与格式" => "Insert & format",
            "命令面板  ⌘K" => "Command palette  ⌘K",
            "命令面板  Ctrl+K" => "Command palette  Ctrl+K",
            "命令面板" => "Command palette",
            "输入命令、文档或章节标题…" => "Type a command, file, or heading…",
            "没有匹配的命令" => "No matching commands",
            "行内格式" => "Inline formatting",
            "结构与块" => "Blocks & structure",
            "插入表格" => "Insert table",
            "插入图片" => "Insert image",
            "图片" => "Images",
            "独立公式" => "Display equation",
            "代码块" => "Code block",
            "引用块" => "Block quote",
            "无序列表" => "Bullet list",
            "交叉引用" => "Cross-reference",
            "一级标题" => "Heading 1",
            "二级标题" => "Heading 2",
            "三级标题" => "Heading 3",
            "加粗" => "Bold",
            "斜体" => "Italic",
            "代码" => "Code",
            "行内代码" => "Inline code",
            "公式" => "Math",
            "行内公式" => "Inline math",
            "链接" => "Link",
            "超链接" => "Hyperlink",
            "注释" => "Comment",
            "切换注释" => "Toggle comment",
            "适配整页 / 宽度" => "Fit page / width",
            "深色护眼纸张" => "Dim paper (dark)",
            "切换护眼纸张" => "Toggle dimmed paper",
            "系统阅读器打开 PDF" => "Open PDF externally",
            "已在系统阅读器中打开 PDF" => "Opened PDF in system viewer",
            "字数统计" => "Word count",
            "已选" => "Sel",
            "已选字词" => "Selected words",
            "已选字符" => "Selected chars",
            "总字词" => "Total words",
            "中文字数" => "CJK characters",
            "英文词数" => "Latin words",
            "字符数（含空格）" => "Characters (with spaces)",
            "字符数（不含空格）" => "Characters (no spaces)",
            "段落数" => "Paragraphs",
            "行数" => "Lines",
            "预计阅读" => "Est. reading",
            "分钟" => "min",
            "新建项目文件" => "New project file",
            "项问题" => "issues",
            "复制问题日志" => "Copy issue log",
            "已复制问题日志" => "Issue log copied",
            "切换标签" => "Switch tab",
            "重命名" => "Rename",
            "在访达中显示" => "Reveal in file manager",
            "关闭其他标签" => "Close other tabs",
            "关闭所有标签" => "Close all tabs",
            "打开文件" => "Open file",
            "立即编译" => "Build now",
            "专注写作" => "Focus mode",
            "文献库" => "Bibliography library",
            "编译问题" => "Build issues",
            _ => key,
        }
    }
    pub fn status_text(&self) -> String {
        let text = self
            .active
            .as_ref()
            .map_or(&self.empty_status, |doc| &doc.status)
            .lines()
            .next()
            .unwrap_or_default();
        if self.style_settings().english {
            if text.starts_with("编译失败 · ") {
                return self.tr(text.trim_start_matches("编译失败 · ")).into();
            }
            if text.starts_with("停止编辑 ") {
                return format!(
                    "Build after {} s of inactivity",
                    self.style_settings().delay
                );
            }
            if text.starts_with("已定位到第 ") {
                return format!("Line {}", text.split_whitespace().nth(1).unwrap_or(""));
            }
            if text.starts_with("项目中有 ") {
                return format!("{} documents", self.project.files.len());
            }
            if text.starts_with("自动编译延迟已设为") {
                return format!("Auto-build delay: {} s", self.style_settings().delay);
            }
            if let Some(path) = text.strip_prefix("主文件 · ") {
                return format!("Main file · {path}");
            }
            if let Some(out) = self.active.as_ref().and_then(|doc| doc.preview.as_ref()) {
                if text.ends_with(" 页") {
                    return format!("{} · {} pages", self.tr(&out.engine), self.images.len());
                }
            }
        }
        self.tr(text).into()
    }
}
