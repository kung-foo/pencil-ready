// Thumbnail: two worked powers, 3² and 4³, written out as repeated
// multiplication with the working in the handwriting font. Two
// problems on a narrow page, so the text reads at card size. US
// notation (×); thumb-powers-nb.typ is the Norwegian one.
#import "/lib/thumb-page.typ": thumb-page, thumb-answer-style
#import "/lib/problems/powers/powers.typ": powers-problem

#show: thumb-page.with(width: 165pt)

#let power(data) = powers-problem(
  data,
  mode: "worked",
  opts: (operator: [#sym.times], widest: (4, 3), widest-power: (4, 3), ..thumb-answer-style),
)

#grid(
  columns: 1fr,
  rows: (1fr, 1fr),
  align: center + horizon,
  power((3, 2, 9)),
  power((4, 3, 64)),
)
