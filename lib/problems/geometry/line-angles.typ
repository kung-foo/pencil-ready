// Angles on a straight line: rays from one point on a line split its
// 180° into angles; all but one are given, find x.
//
//   Level 1, one ray:   x = 180° − a        one written subtraction
//   Level 2, two rays:  x = 180° − (a + b)  add, then subtract
//
// Row layout and mode behaviour: _angle-row.typ. The figure always
// shows the variable, even in the answer key — the answer goes on the
// line.
//
// The line is always level; the rays point up (or all down, flipped).
// Each angle gets an arc, with its label inside the angle along the
// bisector — pushed out until it fits for a narrow angle, with the rays
// long enough to keep it inside the wedge. Neighbouring arcs alternate
// between two radii so they read as separate angles (the narrowest
// angle gets the larger one, which it needs to be visible). The line
// runs past everything drawn, and the figure is centred in its box.
//
// `data` = (..angles, unknown, flip)
//   angles:  the angles along the line, counter-clockwise from its right
//            half (two for one ray, three for two rays), whole degrees
//            summing to 180 — ranges in line_angles.rs
//   unknown: index of the angle that is x
//   flip:    0 → the rays point up; 1 → down
//
// `opts` keys:
//   variable: the unknown's letter. Default "x".
//   height, answer-font, answer-color: see _angle-row.typ.

#import "/lib/problems/shared.typ": problem-font, problem-features, figure-label-size
#import "/lib/problems/geometry/_angle-row.typ": angle-row
#import "/lib/problems/geometry/_draw.typ": (
  vec-add, vec-mul, box-radius, arc-points, polyline, figure-stroke, mark-stroke, place-label, unknown-letter,
  unknown-scale,
)

// Figure box, in em of `figure-label-size` (14pt → ~7.4 × 3.1 cm). The
// height matches triangle-angles, so the rows are the same size.
#let figure-width = 15em
#let figure-height = 6.3em

// In em of the label size.
#let arc-radius-large = 1.5
#let arc-radius-small = 1.0
#let ray-min = 5.0
// Each half of the line reaches at least this far, and runs this much
// past the furthest thing drawn.
#let half-line-min = 4.0
#let line-overhang = 0.8
#let gap = 0.2

// The bare figure: the line, the rays, an arc and a label per angle.
#let line-figure(angles, unknown, flip, variable: "x", debug: false) = {
  set text(font: problem-font, size: figure-label-size, features: problem-features)
  context {
    let em = text.size
    let size-of(body) = {
      let m = measure(body)
      (m.width / em, m.height / em)
    }
    // Screen y points down: "up" is negative unless flipped.
    let y-sign = if flip { 1 } else { -1 }
    let dir(deg) = (calc.cos(deg * 1deg), y-sign * calc.sin(deg * 1deg))

    let n = angles.len()
    let x-body = text(size: unknown-scale * 1em, unknown-letter(variable))
    // Arc radii alternate along the line, the narrowest angle on the
    // large one.
    let narrowest = range(n).sorted(key: i => angles.at(i)).first()
    let parts = range(n).map(i => {
      let from = angles.slice(0, i).sum(default: 0)
      let sweep = angles.at(i)
      let body = if i == unknown { x-body } else { [#sweep°] }
      let r-arc = if calc.rem(calc.abs(i - narrowest), 2) == 0 { arc-radius-large } else { arc-radius-small }
      let size = size-of(body)
      let r = box-radius(size)
      let d = calc.max(r-arc + gap + r, (r + gap) / calc.sin(sweep / 2 * 1deg))
      (
        from: from,
        sweep: sweep,
        r-arc: r-arc,
        body: body,
        c: vec-mul(dir(from + sweep / 2), d),
        size: size,
        reach: d + r + gap,
      )
    })
    // A ray between angles i and i + 1, long enough for both labels.
    let rays = range(n - 1).map(i => vec-mul(
      dir(parts.at(i + 1).from),
      calc.max(ray-min, parts.at(i).reach, parts.at(i + 1).reach),
    ))

    // Extents (vertex at the origin): the line runs past the rays and
    // labels; vertically, the rays, the labels and the arcs.
    let lefts = parts.map(p => p.c.at(0) - p.size.at(0) / 2) + rays.map(r => r.at(0))
    let rights = parts.map(p => p.c.at(0) + p.size.at(0) / 2) + rays.map(r => r.at(0))
    let x0 = calc.min(-half-line-min, ..lefts) - line-overhang
    let x1 = calc.max(half-line-min, ..rights) + line-overhang
    let ys = (
      (0.0, y-sign * arc-radius-large)
        + rays.map(r => r.at(1))
        + parts.map(p => p.c.at(1) - p.size.at(1) / 2)
        + parts.map(p => p.c.at(1) + p.size.at(1) / 2)
    )
    let (y0, y1) = (calc.min(..ys), calc.max(..ys))

    let W = figure-width.em
    let H = figure-height.em
    // The generator's angle ranges are what keep this true; the drawing
    // lab sweeps every combination to check it.
    assert(
      x1 - x0 <= W and y1 - y0 <= H,
      message: "line-angles figure overflows its box at " + angles.map(str).join("/"),
    )
    let off = ((W - (x1 - x0)) / 2 - x0, (H - (y1 - y0)) / 2 - y0)
    let at(p) = vec-add(p, off)

    // Baseline reference for every label: a degree label's height.
    let text-h = size-of([0°]).at(1)
    let stroke-w = 1pt

    box(width: W * 1em, height: H * 1em, stroke: if debug { 0.5pt + blue } else { none }, {
      for p in parts {
        let pts = arc-points(at((0.0, 0.0)), dir(p.from), dir(p.from + p.sweep), p.sweep, p.r-arc)
        place(top + left, polyline(pts, mark-stroke(stroke-w)))
      }
      place(top + left, polyline((at((x0, 0.0)), at((x1, 0.0))), figure-stroke(stroke-w)))
      for r in rays { place(top + left, polyline((at((0.0, 0.0)), at(r)), figure-stroke(stroke-w))) }
      for p in parts { place-label(at(p.c), p.body, text-h) }
    })
  }
}

#let geometry-line-angles-problem(data, mode: "blank", opts: (:), debug: false) = {
  let angles = data.slice(0, -2)
  let unknown = data.at(-2)
  let flip = data.at(-1) == 1
  let known = range(angles.len()).filter(i => i != unknown).map(i => angles.at(i))
  let answer = angles.at(unknown)
  let figure = line-figure(angles, unknown, flip, variable: opts.at("variable", default: "x"), debug: debug)
  // One given angle: subtract it from 180. Two: add them, then subtract
  // the sum.
  let sums = if known.len() == 1 {
    (((180, known.at(0), answer), [#sym.minus]),)
  } else {
    let sum = known.sum()
    (((..known, sum), [#sym.plus]), ((180, sum, answer), [#sym.minus]))
  }
  angle-row(figure, sums, answer, mode: mode, opts: opts, debug: debug)
}
