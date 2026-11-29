// Triangle angle-sum problem: two angles given, find the third.
//
//         /\
//        / x\         35          180
//       /    \      + 55        −  90
//      /35° 55°\    ────        ─────
//     /________\      90           90       x = ____°
//
// One full-width row: the figure on the left, open working space in
// the middle, and the answer line bottom-right. The method is "add the
// two known angles, subtract from 180": two written sums, laid out by
// the student in the open space.
//
// Mode behaviour (same footprint in every mode, so the answer key lines
// up cell-for-cell with the problem page):
//
//   blank        figure + empty answer line. The two stacks are
//                rendered hidden, so the open space is exactly what the
//                worked solution occupies.
//   worked       stacks painted (sum, then 180 − sum), answer filled.
//   answer-only  answer filled, no working.
//
// The figure always shows the variable at the unknown angle, even in
// the answer key — the answer goes on the line.
//
// `data` = (a, b, c, unknown, apex, flip)
//   a, b, c: the angles in whole degrees, summing to 180
//   unknown: index 0..2 of the angle to find
//   apex:    index 0..2 of the vertex opposite the horizontal side
//   flip:    0 → apex points up; 1 → apex points down
//
// `opts` keys:
//   variable: the unknown's letter. Default "x".
//   right-label: print "90°" beside a given right angle's square.
//     Default true.
//   height: the row the grid laid out, less the separator inset. The
//     cell fills it so the answer line sits at the bottom of every row
//     whatever the paper. Default auto (natural height).
//   answer-font, answer-color: style for the filled answers (stack
//     results and the answer line), as in vertical-stack. Default none
//     = inherit. Thumbnails pass the handwriting style.
//
// Geometry and label placement: _triangle-layout.typ. Drawing is native
// typst — see SPEC.md → Drawn figures for why this isn't CeTZ.

#import "/lib/problems/shared.typ": problem-font, problem-text-size-horizontal, problem-features, figure-label-size
#import "/lib/problems/_layouts/vertical-stack.typ": vertical-stack-problem
#import "/lib/problems/geometry/_triangle-layout.typ": triangle-problem

// Figure box, in em of `figure-label-size` (14pt → ~5.9 × 3.1 cm),
// which keeps the cell (with its bottom inset) under
// TRIANGLE_ANGLES_CELL_H in lib.rs.
#let figure-width = 12em
#let figure-height = 6.3em
// The unknown's letter, relative to the degree labels.
#let unknown-scale = 1.4

#let _add(p, q) = (p.at(0) + q.at(0), p.at(1) + q.at(1))
#let _mul(p, k) = (p.at(0) * k, p.at(1) * k)
#let _rot(p, deg) = {
  let c = calc.cos(deg * 1deg)
  let s = calc.sin(deg * 1deg)
  (p.at(0) * c - p.at(1) * s, p.at(0) * s + p.at(1) * c)
}
#let _em(p) = (p.at(0) * 1em, p.at(1) * 1em)

// Points along the arc of radius `r` around `v`, from direction `e1`
// sweeping `angle` degrees toward `e2`.
#let _arc-points(v, e1, e2, angle, r) = {
  let cross = e1.at(0) * e2.at(1) - e1.at(1) * e2.at(0)
  let sign = if cross >= 0 { 1 } else { -1 }
  let n = calc.max(4, calc.ceil(angle / 6))
  range(n + 1).map(i => _add(v, _mul(_rot(e1, sign * angle * i / n), r)))
}

// Native renderer for a `triangle-problem` layout.
#let _draw(L, debug) = {
  let marks = L.marks.map(m => {
    if m == none { return none }
    let (v, e1, e2) = (m.v, m.e1, m.e2)
    if m.kind == "square" {
      let r = m.r * 0.6
      let sq = (v, _add(v, _mul(e1, r)), _add(v, _mul(_add(e1, e2), r)), _add(v, _mul(e2, r)))
      if L.mark-style == "wedge" {
        polygon(fill: L.wedge-fill, stroke: none, ..sq.map(_em))
      } else {
        curve(stroke: L.mark-stroke, curve.move(_em(sq.at(1))), curve.line(_em(sq.at(2))), curve.line(_em(sq.at(3))))
      }
    } else {
      let pts = _arc-points(v, e1, e2, m.angle, m.r)
      if L.mark-style == "wedge" {
        curve(fill: L.wedge-fill, stroke: none, curve.move(_em(v)), ..pts.map(p => curve.line(_em(p))), curve.close())
      } else {
        curve(stroke: L.mark-stroke, curve.move(_em(pts.at(0))), ..pts.slice(1).map(p => curve.line(_em(p))))
      }
    }
  })

  // Blue: the cell's own outline is the red bounding box.
  box(width: L.W * 1em, height: L.H * 1em, stroke: if debug { 0.5pt + blue } else { none }, {
    for m in marks { if m != none { place(top + left, m) } }
    place(top + left, polygon(stroke: L.tri-stroke, ..L.V.map(_em)))
    for t in L.texts {
      // Centred horizontally; vertically, baseline where a degree
      // label's would be (`measure` height runs top edge to baseline).
      let m = measure(t.body)
      place(top + left, dx: t.c.at(0) * 1em - m.width / 2, dy: (t.c.at(1) + L.text-h / 2) * 1em - m.height, t.body)
    }
  })
}

// The bare figure. `data` = ((A, B, C), unknown, apex, flip); `opts`
// as documented in _triangle-layout.typ. Used by the cell below and by
// the drawing lab (crates/core/examples/triangle_lab.typ).
#let triangle-figure(data, mode: "blank", opts: (:), debug: false) = {
  triangle-problem(data, mode: mode, opts: opts, debug: debug, draw: _draw)
}

#let geometry-triangle-angles-problem(data, mode: "blank", opts: (:), debug: false) = {
  let angles = data.slice(0, 3)
  let unknown = data.at(3)
  let apex = data.at(4)
  let flip = data.at(5) == 1
  let variable = opts.at("variable", default: "x")
  let right-label = opts.at("right-label", default: true)
  let height = opts.at("height", default: auto)
  let answer-font = opts.at("answer-font", default: none)
  let answer-color = opts.at("answer-color", default: none)

  let x-var = text(font: ("STIX Two Text", "Noto Color Emoji"), style: "italic", variable)
  let known = range(3).filter(i => i != unknown).map(i => angles.at(i))
  let sum = known.at(0) + known.at(1)
  let answer = 180 - sum

  let figure = triangle-figure(
    (angles, unknown, apex, flip),
    opts: (
      label-size: figure-label-size,
      width: figure-width,
      height: figure-height,
      // Larger than the degree labels so the unknown stands out. Safe
      // for the layout: it sizes each label slot from the larger of
      // this glyph and the answer's degree text.
      unknown: text(size: unknown-scale * 1em, x-var),
      right-label: right-label,
    ),
    debug: debug,
  )

  // The two written sums. Rendered in every mode so the open space is
  // the worked footprint; hidden unless worked.
  let written-sum(nums, op) = vertical-stack-problem(
    nums,
    mode: "worked",
    opts: (operator: op, answer-space: 0em, answer-font: answer-font, answer-color: answer-color),
  )
  let work = grid(
    columns: 2,
    // Wide enough that the two sums read as separate steps.
    column-gutter: 4em,
    written-sum((known.at(0), known.at(1), sum), [#sym.plus]),
    written-sum((180, sum, answer), [#sym.minus]),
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
