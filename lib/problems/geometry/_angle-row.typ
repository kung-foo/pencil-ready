// One full-width worksheet row for a find-the-angle problem:
//
//     <figure>        180          x = ____°
//                   −  35
//                   ─────
//                     145
//
// The figure on the left, open working space for written sums in the
// middle, and the answer line pinned bottom-right. Shared by the
// angle sheets (line-angles, triangle-angles), which differ only in the
// figure and the sums.
//
// Mode behaviour (same footprint in every mode, so the answer key lines
// up cell-for-cell with the problem page):
//
//   blank        figure + empty answer line. The sums are rendered
//                hidden, so the open space is exactly what the worked
//                solution occupies.
//   worked       sums painted, answer filled.
//   answer-only  answer filled, no working.
//
// `sums`: array of (numbers, operator) — each a vertical stack, laid
//   out left to right; the last number of each is its result.
// `answer`: the number on the answer line.
// `opts` keys:
//   variable: the unknown's letter. Default "x".
//   height: the row the grid laid out, less the separator inset. The
//     row fills it so the answer line sits at the bottom of every cell
//     whatever the paper. Default auto (natural height).
//   answer-font, answer-color: style for the filled answers (sum
//     results and the answer line), as in vertical-stack. Default none
//     = inherit. Thumbnails pass the handwriting style.

#import "/lib/problems/shared.typ": problem-font, problem-text-size-horizontal, problem-features
#import "/lib/problems/_layouts/vertical-stack.typ": vertical-stack-problem
#import "/lib/problems/geometry/_draw.typ": unknown-letter

#let angle-row(figure, sums, answer, mode: "blank", opts: (:), debug: false) = {
  let variable = opts.at("variable", default: "x")
  let height = opts.at("height", default: auto)
  let answer-font = opts.at("answer-font", default: none)
  let answer-color = opts.at("answer-color", default: none)

  let x-var = unknown-letter(variable)

  // Rendered in every mode so the open space is the worked footprint;
  // hidden unless worked.
  let written-sum(nums, op) = vertical-stack-problem(
    nums,
    mode: "worked",
    opts: (operator: op, answer-space: 0em, answer-font: answer-font, answer-color: answer-color),
  )
  let work = grid(
    columns: sums.len(),
    // Wide enough that two sums read as separate steps.
    column-gutter: 4em,
    ..sums.map(((nums, op)) => written-sum(nums, op)),
  )

  let answer-line = {
    set text(font: problem-font, size: problem-text-size-horizontal, features: problem-features)
    let filled = mode != "blank"
    // Three digits wide (Fira Code is 0.6em per digit). The answer sits
    // right-aligned so the degree sign hugs it.
    let slot = box(
      width: 2em,
      height: 1em,
      stroke: if filled { none } else { (bottom: 0.5pt) },
      align(right + bottom, if filled {
        text(
          font: if answer-font != none { answer-font } else { problem-font },
          fill: if answer-color != none { answer-color } else { black },
          str(answer),
        )
      }),
    )
    // Explicit gaps: Fira Code's word space is a full digit wide.
    box(x-var + h(0.3em) + sym.eq + h(0.3em) + slot + [°])
  }

  // Bottom inset: the answer line's glyphs sit on its baseline and
  // would otherwise touch the cell edge.
  block(width: 100%, height: height, inset: (bottom: 0.25em), stroke: if debug { 1pt + red } else { none }, {
    grid(
      columns: (auto, 1fr, auto),
      // `1fr` collapses to nothing in an auto-height block.
      rows: if height == auto { (auto,) } else { (1fr,) },
      column-gutter: 1.5em,
      align: (horizon, left + horizon, right + bottom),
      figure,
      if mode == "worked" { work } else { hide(work) },
      answer-line,
    )
  })
}
