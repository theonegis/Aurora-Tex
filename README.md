<p align="center">
  <img src="packaging/aurora-tex.svg" width="84" alt="">
</p>
<h1 align="center">AuroraTex</h1>
<p align="center">
  <strong>为 Markdown、Typst 和 LaTeX 打造的原生桌面写作应用</strong><br>
  使用 Rust 和 GPUI 直接绘制界面，无需 WebView。
</p>
<p align="center">
  <strong>简体中文</strong> · <a href="README.en.md">English</a>　│　<a href="https://github.com/theonegis/Aurora-Tex/releases/latest"><strong>下载 AuroraTex</strong></a> · <a href="https://github.com/theonegis/Aurora-Tex/releases">版本记录</a>
</p>

![AuroraTex 工作区，左侧为文稿大纲，中间编辑 Typst 源码，右侧预览包含折线图和公式的 PDF](docs/screenshots/workspace-zh.png)

## 从笔记到论文

在同一个窗口里写源码、看排版。双击预览中的文字，回到对应段落继续编辑。

- **[Markdown](examples/note.md)**　边写边预览，随时导出 A4 PDF。
- **[Typst](examples/paper.typ)**　内置编译器，离线也能实时排版、预览和导出 PDF。
- **[LaTeX](examples/paper.tex)**　从 [15 种期刊与会议模板](docs/publisher-templates.md)中选择一种起稿，用 XeLaTeX、LuaLaTeX 或 pdfLaTeX 编译，预览 PDF。

## 逐句审阅 AI 改稿

在「设置 → AI 写作」中启用 AI，连接本地的 Ollama、LM Studio 或兼容 OpenAI API 的远程服务。每份配置独立保存密钥和模型，写作时可直接切换。

选中文字，按 **Ctrl+Shift+I**（macOS 为 **⌘⇧I**）打开面板，点击「发送选区」。逐句对照原文和改稿，**同一句里也能逐处接受或拒绝**。预览最终稿，确认后再一次性写回文稿。

## 可视化插入与排版

在公式编辑器里填写分子和分母，用网格选择表格大小，或为图片添加图注。输入 DOI 即可生成 `.bib` 记录并引用。LaTeX 和 Typst 还支持段落对齐、列表编号和项目符号。**生成的源码可以直接编辑。**

| AI 双栏对照 | 插入与格式 |
| :---: | :---: |
| <img src="docs/screenshots/review-zh.png" width="480" alt="原文与 AI 改稿并排显示，红绿标出改动，可逐处接受或拒绝"> | <img src="docs/screenshots/insert-zh.png" width="480" alt="可视化插入面板，包含表格行列选择、公式、图片、引用和段落格式"> |

## 安装

[下载最新版本](https://github.com/theonegis/Aurora-Tex/releases/latest) · macOS Apple Silicon（DMG）· Windows x64（EXE）· Linux x64（DEB / RPM）

Markdown 和内置 Typst 开箱即用。编译 LaTeX 需安装 TeX Live、MacTeX 或 MiKTeX。预览 LaTeX 或系统 Typst 生成的 PDF 还需 Poppler。

<details>
<summary>从源码运行</summary>

安装稳定版 Rust 和对应平台的[构建依赖](.github/workflows/release.yml)后，在仓库根目录运行以下命令。

```sh
cargo run --locked -- examples/paper.typ
cargo test --locked
```

打包脚本见 [scripts](scripts)。

</details>

---

[非商业许可](LICENSE) · [商业授权](COMMERCIAL-LICENSE.md) · [第三方许可与声明](docs/NOTICES.md)
