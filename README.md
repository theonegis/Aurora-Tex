# AuroraTex

用 Rust 和 GPUI 编写的中文桌面写作工具。在同一个窗口中编辑 Markdown、Typst 和 LaTeX，左侧写源码，右侧查看分页预览。适合从日常笔记到中文论文的写作。

## 开始写作

选择「新建」即可从三种中文示例开始，也可以直接打开 UTF-8 文稿。点击「编译预览」排版当前编辑内容，切换页码或调整缩放比例，确认后选择「导出 PDF」。修改内容后需重新编译，以确保导出的 PDF 与编辑区一致。

| 文稿 | 排版方式 | 示例 |
| --- | --- | --- |
| Markdown（.md、.markdown） | 内置 CommonMark 解析器和 Typst 排版，支持标题、强调、引用、列表、链接、表格、任务项和代码块 | [极光笔记](examples/note.md) |
| Typst（.typ） | 内置 Typst 编译、PDF 导出和预览，支持相对路径引用本地文件 | [湖泊观测](examples/paper.typ) |
| LaTeX（.tex） | 自动检测系统 XeLaTeX、LuaLaTeX 和 pdfLaTeX，按此顺序优先选择。可用文件头 `% !TeX program = xelatex` 指定引擎 | [中文论文](examples/paper.tex) |

Markdown 和 Typst 可以离线使用，无需另装 Typst、Pandoc 或 TeX。当前 Markdown 预览显示图片的替代文字，HTML 按文本显示。Typst 项目以当前文稿目录为根目录，建议先保存再引用本地资源。

LaTeX 使用系统 TeX 发行版，中文示例需要 XeLaTeX 和 ctex。排版连续运行两遍，关闭 shell escape，临时目录随任务结束清理。安装 Poppler 的 `pdftocairo` 或 `pdftoppm` 可在窗口内预览 LaTeX，缺少预览工具时仍可导出 PDF。请只编译可信来源的文稿。

## 中文与外观

- 编辑器通过 GPUI 原生输入接口处理预编辑、候选词上屏和取消输入。Linux 使用 Wayland text-input-v3 或 X11 XIM，需要桌面环境和输入法配合。建议安装 Noto Sans CJK SC 和 Noto Serif CJK SC。
- 在「设置」中分别选择界面和编辑器的字体与字号。排版字体由文稿控制。设置保存在系统配置目录的 `AuroraTex/preferences.json`。
- 沿用 AuroraPDF 的九种主题色，默认极光青，选择「墨」切换至深色界面。

| 操作 | Linux / Windows | macOS |
| --- | --- | --- |
| 打开 | Ctrl+O | ⌘O |
| 保存 / 另存为 | Ctrl+S / Ctrl+Shift+S | ⌘S / ⌘⇧S |
| 编译预览 | Ctrl+Enter | ⌘Enter |
| 设置 | Ctrl+, | ⌘, |

## 从源码运行

使用近期稳定版 Rust 和平台对应的 GPUI 构建依赖。macOS 需要 Xcode 命令行工具。Linux 需要图形桌面、Vulkan 驱动、字体和 X11 / Wayland 开发库。

```sh
cargo run --locked
cargo run --locked -- examples/paper.typ
cargo test --locked
```

安装 XeLaTeX、ctex、中文字体和 Poppler 后，可用 `cargo test --locked -- --include-ignored` 运行中文 PDF 文本提取和系统排版测试。

当前为单文档版本，尚未实现多标签项目、SyncTeX 双向定位和自动文献处理。输入法自动化测试覆盖 GPUI 组合文本接口，Linux 桌面实机兼容性仍需验证。

## 致谢

感谢 [FeatherTex](https://github.com/framrt/FeatherTex) 的作者和贡献者。AuroraTex 的源码编辑与预览分栏、编译和导出流程参考了 FeatherTex 的部分交互设计。AuroraTex 使用 GPUI 独立实现，界面与主题设计借鉴 AuroraPDF。
