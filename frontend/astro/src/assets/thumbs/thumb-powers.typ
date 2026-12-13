// Thumbnail: three worked powers — two written out as repeated
// multiplication and one zero exponent — answers in the handwriting
// font. US notation (×); thumb-powers-nb.typ is the Norwegian one.
#import "/lib/thumb-page.typ": thumb-page, thumb-answer-style
#import "/lib/problems/powers/powers.typ": powers-problem

#show: thumb-page.with(width: 190pt)

#let power(data) = powers-problem(
  data,
  mode: "worked",
  opts: (operator: [#sym.times], widest: (3, 4), widest-power: (3, 4), ..thumb-answer-style),
)

#grid(
  columns: 1fr,
  rows: (1fr, 1fr, 1fr),
  align: center + horizon,
  power((2, 3, 8)),
  power((3, 4, 81)),
  power((5, 0, 1)),
)
