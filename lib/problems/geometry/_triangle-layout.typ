// Shared geometry + label layout for the triangle angle-sum problem.
// Renderer-agnostic: `triangle-problem` computes every position (in em,
// y down) and hands the result to a `draw(L, debug)` callback, so the
// drawing backend can be swapped (e.g. for CeTZ — SPEC.md → Drawn
// figures) without touching the geometry.
//
// Construction: the three vertices sit on a unit circle. By the
// inscribed-angle theorem the arc opposite vertex i spans 2·angle_i, so
// the vertex positions follow directly from the angles. The whole figure
// is then rotated so the side opposite `apex` is horizontal, and scaled
// uniformly (angles preserved) so triangle + outside labels fill the box.
//
// Label placement is decided from the *degree text* of every angle —
// including the unknown — so the blank sheet and the answer key lay out
// identically; the "?" is drawn centred where the answer will go.
//
// `data` = (angles, unknown, apex, flip)
//   angles:  (A, B, C) in whole degrees, summing to 180
//   unknown: index 0..2 of the angle the student finds
//   apex:    index 0..2 of the vertex opposite the horizontal side
//   flip:    false → apex points up; true → apex points down
//
// `opts` keys (all lengths in em of `label-size`):
//   width, height: box size. Default 14em × 10em.
//   pad: inset between box edge and the drawing. Default 0.2em.
//   mark: "arc" | "wedge" | "none". Angle marker style.
//   mark-radius: arc / wedge radius. Default 1.3em. Capped per corner
//     at 0.4 × the shorter adjacent side, so the markers at both ends
//     of a short side can't meet (0.4 + 0.4 < 1), and at 0.6 × the
//     corner's distance to the opposite side, so a wide angle's arc in
//     a flat triangle stays clear of it.
//   right-square: draw a square marker on a *given* 90° angle. The
//     unknown never gets one (it would give the answer away).
//   right-label: also print "90°" beside that square. Default true;
//     false leaves the square as the only cue (recognising it is part
//     of the skill).
//   label: "inside" | "outside" | "auto". Where the degree labels go.
//     "auto" puts a label inside unless the angle is too narrow for it
//     or it would collide with another inside label.
//   vertex-names: none | (a, b, c) — italic letters outside each corner.
//   unknown: content shown for the unknown angle. Default [?].
//   stroke: triangle stroke width. Default 1pt.
//   label-size: text size of the degree labels. Default
//     `figure-label-size` (shared.typ).
//   answer-color: fill for the solved answer. Default none = inherit.
//   wedge-fill: fill for "wedge" markers.
// `mode` = "blank" | "worked" | "answer-only".
//
// Layout result `L` passed to `draw`:
//   W, H: box size (em floats)
//   V: three vertices (em floats, origin top-left, y down)
//   marks: per vertex none | (kind: "arc" | "square", v, e1, e2, angle, r)
//     e1/e2 are unit vectors along the two edges leaving v; r is the
//     (capped) marker radius for that corner
//   mark-style: "arc" | "wedge"; wedge-fill; mark-stroke; tri-stroke
//   texts: array of (c: centre (em floats), body: content)
//   text-h: a degree label's height (em); a text's baseline goes at
//     c.y + text-h / 2

#import "/lib/problems/shared.typ": problem-font, problem-features, figure-label-size

#let _sub(p, q) = (p.at(0) - q.at(0), p.at(1) - q.at(1))
#let _add(p, q) = (p.at(0) + q.at(0), p.at(1) + q.at(1))
#let _mul(p, k) = (p.at(0) * k, p.at(1) * k)
#let _len(p) = calc.sqrt(p.at(0) * p.at(0) + p.at(1) * p.at(1))
#let _unit(p) = _mul(p, 1 / _len(p))
#let _radius(size) = calc.sqrt(size.at(0) * size.at(0) + size.at(1) * size.at(1)) / 2

// Axis-aligned overlap of two boxes given by centre + (w, h).
#let _overlap(c1, s1, c2, s2) = (
  calc.abs(c1.at(0) - c2.at(0)) < (s1.at(0) + s2.at(0)) / 2
    and calc.abs(c1.at(1) - c2.at(1)) < (s1.at(1) + s2.at(1)) / 2
)

#let triangle-problem(data, mode: "blank", opts: (:), debug: false, draw: none) = {
  let angles = data.at(0).map(float)
  let unknown = data.at(1)
  let apex = data.at(2, default: 2)
  let flip = data.at(3, default: false)

  let label-mode = opts.at("label", default: "auto")
  let W = opts.at("width", default: 14em).em
  let H = opts.at("height", default: 10em).em
  let P = opts.at("pad", default: 0.2em).em
  let vertex-names = opts.at("vertex-names", default: none)
  let mark = opts.at("mark", default: "arc")
  let mark-r = if mark == "none" { 0.0 } else { opts.at("mark-radius", default: 1.3em).em }
  let right-square = opts.at("right-square", default: true)
  let right-label = opts.at("right-label", default: true)
  let unknown-glyph = opts.at("unknown", default: [?])
  let stroke-w = opts.at("stroke", default: 1pt)
  let label-size = opts.at("label-size", default: figure-label-size)
  let answer-color = opts.at("answer-color", default: none)
  let wedge-fill = opts.at("wedge-fill", default: luma(220))
  let gap = 0.2

  set text(font: problem-font, size: label-size, features: problem-features)

  // --- Vertices on the unit circle (screen coords: y down) ---
  let (a0, a1, a2) = angles
  let polar = (0.0, 2 * a2, 2 * a2 + 2 * a0)
  // Midpoint of the arc opposite each vertex.
  let mid = (2 * a2 + a0, 2 * a2 + 2 * a0 + a1, a2)
  let rot = (if flip { 90.0 } else { 270.0 }) - mid.at(apex)
  let unit-pts = polar.map(d => (calc.cos((d + rot) * 1deg), -calc.sin((d + rot) * 1deg)))
  let xs = unit-pts.map(p => p.at(0))
  let ys = unit-pts.map(p => p.at(1))
  let span-x = calc.max(..xs) - calc.min(..xs)
  let span-y = calc.max(..ys) - calc.min(..ys)

  let solved = mode != "blank"
  let degree(i) = [#int(angles.at(i))°]
  let label-body(i) = if i != unknown { degree(i) } else if not solved { unknown-glyph } else if answer-color == none {
    degree(i)
  } else { text(fill: answer-color, degree(i)) }
  let name-body(i) = text(font: "STIX Two Text", style: "italic", vertex-names.at(i))
  // A given right angle drawn as a square can drop its text label.
  let square-at(i) = right-square and mark != "none" and angles.at(i) == 90.0 and i != unknown
  let labelled = range(3).filter(i => right-label or not square-at(i))

  context {
    let em = text.size
    let size-of(body) = {
      let m = measure(body)
      (m.width / em, m.height / em)
    }
    // Layout size per label: the degree text, widened to the "?" glyph
    // for the unknown so neither mode overflows the slot.
    let lab-sizes = range(3).map(i => {
      let d = size-of(degree(i))
      if i != unknown { d } else {
        let g = size-of(unknown-glyph)
        (calc.max(d.at(0), g.at(0)), calc.max(d.at(1), g.at(1)))
      }
    })
    let name-sizes = if vertex-names == none { () } else { range(3).map(i => size-of(name-body(i))) }

    // Full layout at scale `s` (em per unit-circle unit), origin arbitrary.
    let layout(s) = {
      let V = unit-pts.map(p => _mul(p, s))
      let frames = range(3).map(i => {
        let j = calc.rem(i + 1, 3)
        let k = calc.rem(i + 2, 3)
        let e1 = _unit(_sub(V.at(j), V.at(i)))
        let e2 = _unit(_sub(V.at(k), V.at(i)))
        let shortest = calc.min(_len(_sub(V.at(j), V.at(i))), _len(_sub(V.at(k), V.at(i))))
        // Distance from the vertex to the opposite side.
        let (a, b) = (_sub(V.at(j), V.at(i)), _sub(V.at(k), V.at(i)))
        let altitude = calc.abs(a.at(0) * b.at(1) - a.at(1) * b.at(0)) / _len(_sub(V.at(k), V.at(j)))
        (e1: e1, e2: e2, u: _unit(_add(e1, e2)), shortest: shortest, altitude: altitude)
      })
      let mark-rs = frames.map(f => calc.min(mark-r, 0.4 * f.shortest, 0.6 * f.altitude))
      let d-in = range(3).map(i => {
        let r = _radius(lab-sizes.at(i))
        calc.max(mark-rs.at(i) + gap + r, (r + gap) / calc.sin(angles.at(i) / 2 * 1deg))
      })
      let centre(i, inside) = if inside {
        _add(V.at(i), _mul(frames.at(i).u, d-in.at(i)))
      } else {
        _sub(V.at(i), _mul(frames.at(i).u, _radius(lab-sizes.at(i)) + gap))
      }
      let inside = range(3).map(i => {
        if label-mode == "inside" { true } else if label-mode == "outside" { false } else {
          d-in.at(i) <= frames.at(i).shortest * 0.5
        }
      })
      if label-mode == "auto" {
        for (i, j) in ((0, 1), (1, 2), (0, 2)) {
          if (
            labelled.contains(i)
              and labelled.contains(j)
              and inside.at(i)
              and inside.at(j)
              and _overlap(centre(i, true), lab-sizes.at(i), centre(j, true), lab-sizes.at(j))
          ) {
            inside.at(if angles.at(i) < angles.at(j) { i } else { j }) = false
          }
        }
      }
      let labels = range(3).map(i => (c: centre(i, inside.at(i)), size: lab-sizes.at(i)))
      // The two base corners' outside labels share a height, so they
      // read as one line under (or over) the base.
      let base = range(3).filter(i => i != apex and labelled.contains(i) and not inside.at(i))
      if base.len() == 2 {
        let ys = base.map(i => labels.at(i).c.at(1))
        let y = if flip { calc.min(..ys) } else { calc.max(..ys) }
        for i in base { labels.at(i).c.at(1) = y }
      }
      // A name sits just outside its corner, or beyond the degree label
      // when that label is outside too (both go along the outward
      // bisector).
      let names = range(name-sizes.len()).map(i => {
        let r = _radius(name-sizes.at(i))
        let d = if labelled.contains(i) and not inside.at(i) {
          2 * _radius(lab-sizes.at(i)) + 2 * gap + r
        } else { r + gap }
        (c: _sub(V.at(i), _mul(frames.at(i).u, d)), size: name-sizes.at(i))
      })
      // Every box is anchored to a vertex: centre = s·anchor + offset,
      // with offset independent of s (for fixed inside/outside choices;
      // capped marker radii make inside offsets mildly s-dependent, which
      // the re-solve loop below absorbs).
      let boxes = range(3).map(i => (c: V.at(i), size: (0, 0), at: i)) + labelled.map(i => labels.at(i) + (at: i)) + names.enumerate().map(((i, l)) => l + (at: i))
      let ext = (
        calc.min(..boxes.map(b => b.c.at(0) - b.size.at(0) / 2)),
        calc.max(..boxes.map(b => b.c.at(0) + b.size.at(0) / 2)),
        calc.min(..boxes.map(b => b.c.at(1) - b.size.at(1) / 2)),
        calc.max(..boxes.map(b => b.c.at(1) + b.size.at(1) / 2)),
      )
      (V: V, frames: frames, mark-rs: mark-rs, labels: labels, names: names, ext: ext, boxes: boxes, s: s)
    }
    let eps = 1e-6
    let fits(L) = L.ext.at(1) - L.ext.at(0) <= W - 2 * P + eps and L.ext.at(3) - L.ext.at(2) <= H - 2 * P + eps

    // Largest scale where every box fits, for the inside/outside choices
    // made in `L`. Extent along an axis is max over box pairs of
    // (a1 − a2)·s + (hi1 − lo2), linear in s, so each pair with
    // a1 > a2 bounds s directly.
    let solve(L, s-max) = {
      let best = s-max
      for axis in (0, 1) {
        let room = (if axis == 0 { W } else { H }) - 2 * P
        let ends = L.boxes.map(b => {
          let a = unit-pts.at(b.at).at(axis)
          let o = b.c.at(axis) - L.s * a
          (a: a, lo: o - b.size.at(axis) / 2, hi: o + b.size.at(axis) / 2)
        })
        for b1 in ends {
          for b2 in ends {
            let da = b1.a - b2.a
            if da > eps { best = calc.min(best, (room - (b1.hi - b2.lo)) / da) }
          }
        }
      }
      best
    }

    // Start from the triangle-only fit; shrink to make room for outside
    // labels. Shrinking can flip a label outside, so re-solve a few times.
    let s-max = calc.min((W - 2 * P) / span-x, (H - 2 * P) / span-y)
    let L = layout(s-max)
    for _ in range(3) {
      if fits(L) { break }
      L = layout(solve(L, s-max))
    }

    // Centre the extents in the box.
    let off = ((W - (L.ext.at(1) - L.ext.at(0))) / 2 - L.ext.at(0), (H - (L.ext.at(3) - L.ext.at(2))) / 2 - L.ext.at(2))
    let V = L.V.map(p => _add(p, off))

    let marks = range(3).map(i => {
      if mark == "none" { return none }
      let (e1, e2, ..) = L.frames.at(i)
      let kind = if square-at(i) { "square" } else { "arc" }
      (kind: kind, v: V.at(i), e1: e1, e2: e2, angle: angles.at(i), r: L.mark-rs.at(i))
    })

    let texts = labelled.map(i => (c: _add(L.labels.at(i).c, off), body: label-body(i)))
    texts += range(L.names.len()).map(i => (c: _add(L.names.at(i).c, off), body: name-body(i)))

    draw(
      (
        W: W,
        H: H,
        V: V,
        marks: marks,
        mark-style: mark,
        wedge-fill: wedge-fill,
        mark-stroke: (paint: black, thickness: stroke-w * 0.75, join: "round", cap: "round"),
        tri-stroke: (paint: black, thickness: stroke-w, join: "round"),
        texts: texts,
        // Height (em) of a degree label's box, top edge to baseline.
        // Renderers put every text's baseline where a degree label's
        // would be, so labels of different size or font line up.
        text-h: size-of(degree(0)).at(1),
      ),
      debug,
    )
  }
}
