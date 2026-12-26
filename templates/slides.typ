#set page(width: 256mm, height: 144mm, margin: 18mm, numbering: "1")
#set text(lang: "zh")
#set text(size: 19pt)
#let lake = rgb("#126a78")
#show heading: set text(fill: lake, size: 28pt)

#align(center + horizon)[
  #text(34pt, weight: "bold", fill: lake)[湖泊观测计划]

  研究进展汇报
  #v(12pt)
  #text(16pt)[报告人姓名 #h(1em) #datetime.today().display()]
]
#pagebreak()

= 观测设计
- 研究问题：降雨后近岸水色如何变化？
- 采样位置：入湖口、近岸区和湖心。
- 观测频次：降雨前后各进行一次同步观测。

#pagebreak()
= 下一步
#block(fill: rgb("#e4f2f2"), inset: 18pt, radius: 6pt)[
  *行动计划*

  核对采样时间和影像覆盖，确定下一轮观测日期。
]
