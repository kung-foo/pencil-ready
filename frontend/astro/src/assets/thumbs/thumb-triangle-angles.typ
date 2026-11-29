// Thumbnail: a right triangle with one acute angle given and x at the
// other, and the answer `x = 55°` in the handwriting font. Kept bare —
// the figure and the answer are the shape a parent needs to recognise;
// the written sums from the worksheet row turn to clutter at card size.
#import "/lib/thumb-page.typ": thumb-page, thumb-answer-style
#import "/lib/problems/geometry/triangle-angles.typ": triangle-figure, unknown-scale
#import "/lib/problems/shared.typ": problem-font, problem-text-size-horizontal, figure-label-size

#show: thumb-page.with(width: 150pt)

#let x-var = text(font: "STIX Two Text", style: "italic", "x")

#align(center + horizon, stack(
  spacing: 1.5em,
  // 90° at the base corner (apex = the 35° vertex), square only.
  triangle-figure(
    ((90, 35, 55), 2, 1, false),
    opts: (
      label-size: figure-label-size,
      width: 9em,
      height: 7em,
      right-label: false,
      unknown: text(size: unknown-scale * 1em, x-var),
    ),
  ),
  {
    set text(font: problem-font, size: problem-text-size-horizontal)
    x-var + h(0.3em) + sym.eq + h(0.3em)
    text(font: thumb-answer-style.answer-font, fill: thumb-answer-style.answer-color, "55")
    [°]
  },
))
