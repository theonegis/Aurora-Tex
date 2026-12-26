#set page(paper: "a4", margin: 22mm)
#set text(lang: "zh")
#let lake = rgb("#126a78")
#show heading: set text(size: 14pt, fill: lake)

#text(24pt, weight: "bold")[姓名] #h(1fr) 姓名拼音

研究方向 #h(1em) #link("mailto:name@example.org")[name\@example.org] #h(1em) 所在城市
#line(length: 100%, stroke: 1pt + lake)

= 教育经历
*学校名称* #h(1fr) 20XX.09 至 20XX.06 \
学位与专业，毕业论文题目

= 项目经历
*项目名称* #h(1fr) 项目角色
- 概述项目目标和个人负责的工作。
- 列举可以验证的成果，例如论文、公开数据或软件。

= 代表成果
作者姓名，作品标题，发表平台，年份。

= 专业技能
编程语言、分析工具、外语水平。
