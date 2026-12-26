#set page(paper: "a4", margin: 24mm)
#set text(lang: "zh")
#set heading(numbering: "1.")
#align(center)[
  #text(18pt, weight: "bold")[实验报告：水样重复测量]

  实验人：姓名 #h(2em) 日期：#datetime.today().display()
]

= 实验目的
比较同一水样三次测量结果的差异。

= 仪器与步骤
+ 记录仪器型号和校准条件。
+ 混匀水样，重复测量三次，记录温度与读数。

= 原始记录
// 以下均为示例数据。
#align(center, table(
  columns: 3, align: center, inset: (x: 14pt, y: 7pt),
  stroke: 0.5pt + rgb("#bacdd2"),
  fill: (_, y) => if y == 0 { rgb("#e4f2f2") },
  table.header([序号], [温度（°C）], [浊度（NTU）]),
  [1], [20.0], [5.2],
  [2], [20.1], [5.1],
  [3], [20.0], [5.3],
))

= 分析与结论
平均浊度为 $overline(x) = (5.2 + 5.1 + 5.3) / 3 = 5.2$ NTU。讨论可能的误差来源。
