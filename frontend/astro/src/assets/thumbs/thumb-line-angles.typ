// Thumbnail: a ray on a straight line with 35° given and x beside it,
// and the answer `x = 145°` in the handwriting font. Kept bare, like
// the triangle-angles card: the figure and the answer are the shape a
// parent needs to recognise.
#import "/lib/thumb-page.typ": thumb-page, thumb-answer-style
#import "/lib/problems/geometry/line-angles.typ": line-figure
#import "/lib/problems/geometry/_draw.typ": unknown-letter
#import "/lib/problems/shared.typ": problem-font, problem-text-size-horizontal

#show: thumb-page.with(width: 190pt)

#align(center + horizon, stack(
  spacing: 1.5em,
  line-figure((35, 145), 1, false),
  {
    set text(font: problem-font, size: problem-text-size-horizontal)
    unknown-letter("x") + h(0.3em) + sym.eq + h(0.3em)
    text(font: thumb-answer-style.answer-font, fill: thumb-answer-style.answer-color, "145")
    [°]
  },
))
