// Norwegian variant of thumb-powers.typ: same problems with · for
// multiplication. Served on /no/ by WorksheetThumb.astro.
#import "/lib/thumb-page.typ": thumb-page, thumb-answer-style
#import "/lib/problems/powers/powers.typ": powers-problem

#show: thumb-page.with(width: 165pt)

#let power(data) = powers-problem(
  data,
  mode: "worked",
  opts: (operator: [#sym.dot.op], widest: (4, 3), widest-power: (4, 3), ..thumb-answer-style),
)

#grid(
  columns: 1fr,
  rows: (1fr, 1fr),
  align: center + horizon,
  power((3, 2, 9)),
  power((4, 3, 64)),
)
