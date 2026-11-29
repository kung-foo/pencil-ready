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
// Row layout and mode behaviour: _angle-row.typ. The figure always
// shows the variable at the unknown angle, even in the answer key —
// the answer goes on the line.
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
//   height, answer-font, answer-color: see _angle-row.typ.
//
// Geometry and label placement: _triangle-layout.typ. Drawing is native
// typst — see SPEC.md → Drawn figures for why this isn't CeTZ.

#import "/lib/problems/shared.typ": figure-label-size
#import "/lib/problems/geometry/_triangle-layout.typ": triangle-problem
#import "/lib/problems/geometry/_angle-row.typ": angle-row
#import "/lib/problems/geometry/_draw.typ": (
  vec-add as _add, vec-mul as _mul, to-em as _em, arc-points as _arc-points, place-label, unknown-letter,
  unknown-scale,
)

// Figure box, in em of `figure-label-size` (14pt → ~5.9 × 3.1 cm),
// which keeps the cell (with its bottom inset) under ANGLE_ROW_CELL_H
// in lib.rs.
#let figure-width = 12em
#let figure-height = 6.3em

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
    for t in L.texts { place-label(t.c, t.body, L.text-h) }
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
  let known = range(3).filter(i => i != unknown).map(i => angles.at(i))
  let sum = known.at(0) + known.at(1)
  let answer = 180 - sum

  let figure = triangle-figure(
    (angles, unknown, apex, flip),
    opts: (
      label-size: figure-label-size,
      width: figure-width,
      height: figure-height,
      // Safe for the layout: it sizes each label slot from the larger
      // of this glyph and the answer's degree text.
      unknown: text(size: unknown-scale * 1em, unknown-letter(opts.at("variable", default: "x"))),
      right-label: opts.at("right-label", default: true),
    ),
    debug: debug,
  )

  // Add the two known angles, then subtract the sum from 180.
  let sums = (((known.at(0), known.at(1), sum), [#sym.plus]), ((180, sum, answer), [#sym.minus]))
  angle-row(figure, sums, answer, mode: mode, opts: opts, debug: debug)
}
