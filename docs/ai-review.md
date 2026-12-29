# AuroraTex 的 AI 修改审阅

审阅的基准是用户点击发送时的编辑器内容。即使文稿从未保存、工作目录没有 Git，用户也能知道 AI 改动了什么。

## 同类工具的取舍

| 参考 | 值得借鉴的做法 | 在 AuroraTex 中的选择 |
| --- | --- | --- |
| [Overleaf AI Assist](https://docs.overleaf.com/integrations-and-add-ons/ai-features) 与[修订模式](https://docs.overleaf.com/collaborating/track-changes) | 在写作过程中审阅建议，应用后可以撤销，修订支持批量处理。 | 从选区直接打开，明确显示发送范围。每次接受都有独立的撤销边界。 |
| [Zed 的改动审阅](https://zed.dev/docs/ai/agent-panel)与[模型设置](https://zed.dev/docs/ai/quick-start) | 可以集中审阅各个修改块，也可以一次处理整组。支持自备密钥、本机模型和系统钥匙串。 | 当前标签保留自己的审阅进度。每次只处理一个文稿，使用配置标识和服务地址区分密钥。 |
| [VS Code 的变更审阅](https://code.visualstudio.com/docs/agents/run/review-code-edits) | 有逐处导航、统一和并排对比。部分工作流在审阅前已经保存编辑。 | 为避免未经接受的内容进入自动保存、恢复草稿或排版任务，生成结果单独保留在内存里。 |
| [Oleafly](https://github.com/Oleafly/Oleafly) 的[工具栏分组](https://github.com/Oleafly/Oleafly/blob/main/src/components/ui/toolbar-group.tsx)和[宽度适配](https://github.com/Oleafly/Oleafly/blob/main/src/lib/use-toolbar-layout.ts) | 在科研编辑器中把 AI 修改呈现为可审阅的差异，按窗口宽度安排工具。 | 按用途分组，优先保留操作按钮。借用可调整宽度的预览区，在窄窗口也能上下读完一组中文段落。 |

## 一轮修改如何生效

1. 记录当前标签、完整源码和选区的 UTF-8 字节范围。只向用户选定的服务发送修改指令、格式和指定范围的文本。模型返回替换文本，文件路径和修改范围由应用控制。
2. 在后台按行计算差异。行数相同的相邻替换可逐行决定，行数不同的连续插入、删除或替换作为一块。再按字符计算高亮，帮助定位中文段落中的小改动。差异计算设有时间预算，超时的部分可退回整块显示。
3. 始终保留原稿和 AI 完整提案两份快照。比如第一段被拒绝、第三段被接受后，「AI 改稿」仍显示模型最初的两处建议，编辑器里只有被接受的第三段。批量处理会跳过已经决定的部分。
4. 每次接受前，根据原稿和已接受的修改重建期望文本，与当前编辑器逐字比对。用户继续输入、执行撤销或项目替换后，内容不一致就停止应用。用户可以拒绝余下建议，按最新内容重新发起请求。
5. 接受走编辑器的撤销历史、排版和草稿恢复流程。拒绝只改变审阅状态。收起面板可恢复之前的预览，关闭标签则丢弃该标签的请求和未接受建议。

本机接入依赖已经启动的 [Ollama](https://docs.ollama.com/api/openai-compatibility)、[LM Studio](https://lmstudio.ai/docs/developer/openai-compat) 或同类服务。AuroraTex 不会下载模型或自动切换到云端。模型是否在本机推理取决于所选服务和模型的配置。
