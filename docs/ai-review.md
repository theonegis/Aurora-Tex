# AuroraTex 的 AI 修改审阅

审阅的基准是用户点击发送时的编辑器内容。即使文稿从未保存、工作目录没有 Git，用户也能知道 AI 改动了什么。

## 同类工具的取舍

| 参考 | 值得借鉴的做法 | 在 AuroraTex 中的选择 |
| --- | --- | --- |
| [Overleaf AI Assist](https://docs.overleaf.com/integrations-and-add-ons/ai-features) 与[修订模式](https://docs.overleaf.com/collaborating/track-changes) | 在写作过程中审阅建议，应用后可以撤销，修订支持批量处理。 | 从选区直接打开，明确显示发送范围。选择可以逐次撤回，整轮应用只产生一次文稿撤销记录。 |
| [Zed 的改动审阅](https://zed.dev/docs/ai/agent-panel)与[模型设置](https://zed.dev/docs/ai/quick-start) | 可以集中审阅各个修改块，也可以一次处理整组。支持自备密钥、本机模型和系统钥匙串。 | 当前标签保留自己的审阅进度。每次只处理一个文稿，使用配置标识和服务地址区分密钥。 |
| [VS Code 的变更审阅](https://code.visualstudio.com/docs/agents/run/review-code-edits) | 有逐处导航、统一和并排对比。部分工作流在审阅前已经保存编辑。 | 为避免未经接受的内容进入自动保存、恢复草稿或排版任务，生成结果单独保留在内存里。 |
| [Oleafly](https://github.com/Oleafly/Oleafly) 的[工具栏分组](https://github.com/Oleafly/Oleafly/blob/main/src/components/ui/toolbar-group.tsx)和[宽度适配](https://github.com/Oleafly/Oleafly/blob/main/src/lib/use-toolbar-layout.ts) | 在科研编辑器中把 AI 修改呈现为可审阅的差异，按窗口宽度安排工具。 | 按用途分组，优先保留操作按钮。借用可调整宽度的预览区，在窄窗口也能上下读完一组中文段落。 |
| [MargoType 的段落审阅](https://github.com/Chigland/MargoType#highlights) | 同一句中可分别采用新词和保留原词，行内或双栏对照，关联修改可一起决定。 | 审阅面板支持点选词句、定位 LaTeX、撤回决定并核对混合后的最终稿。确认后一次写回。 |

## 一轮修改如何生效

1. 记录当前标签、完整源码和选区的 UTF-8 字节范围。只向用户选定的服务发送修改指令、格式和指定范围的文本。模型返回替换文本，文件路径和修改范围由应用控制。
2. 后台先按 Unicode 句界对齐，再按词和标点细分变化。LaTeX 常见命令及其紧邻参数、配对的数学分隔符内的内容尽量整体比较。纯插入、纯删除或超出差异计算时间预算时，可整体显示。
3. 对能明确匹配的整句移位、引用移位，以及成对的环境首尾改名，共用一个决定。其他位置的措辞仍可分开处理。识别依赖局部文本，不解析宏展开，也不保证识别所有移动或语法关系。
4. 原文与完整提案保持不变。每个决定只改变审阅状态。比如第一处被拒绝、第二处被接受后，最终稿只合入第二处。撤回一次批量决定会恢复该批待审项，保留此前的单项选择。
5. 处理完所有建议后自动展示最终稿。应用前检查输入法状态，逐字比较编辑器全文与发送时的原稿。若有变化则拦截写回。确认后只替换最初请求的范围，生成一次可撤销的编辑，沿用排版、手动保存与草稿恢复流程。
6. 收起面板可以继续写作或预览，重新打开仍保留当前标签的选择。放弃本轮、关闭标签或退出会丢弃尚未应用的结果。

本机接入依赖已经启动的 [Ollama](https://docs.ollama.com/api/openai-compatibility)、[LM Studio](https://lmstudio.ai/docs/developer/openai-compat) 或同类服务。AuroraTex 不会下载模型或自动切换到云端。模型是否在本机推理取决于所选服务和模型的配置。
