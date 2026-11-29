// Shared helpers for drawn geometry figures (native typst — see SPEC.md
// → Drawn figures). Coordinates are em floats with y pointing down;
// `to-em` turns a point into lengths for `curve` / `polygon` / `place`.

// --- 2D vectors as (x, y) float pairs ---
#let vec-sub(p, q) = (p.at(0) - q.at(0), p.at(1) - q.at(1))
#let vec-add(p, q) = (p.at(0) + q.at(0), p.at(1) + q.at(1))
#let vec-mul(p, k) = (p.at(0) * k, p.at(1) * k)
#let vec-len(p) = calc.sqrt(p.at(0) * p.at(0) + p.at(1) * p.at(1))
#let vec-unit(p) = vec-mul(p, 1 / vec-len(p))
#let vec-rot(p, deg) = {
  let c = calc.cos(deg * 1deg)
  let s = calc.sin(deg * 1deg)
  (p.at(0) * c - p.at(1) * s, p.at(0) * s + p.at(1) * c)
}
#let to-em(p) = (p.at(0) * 1em, p.at(1) * 1em)

// Half the diagonal of a (w, h) box: the radius a label needs.
#let box-radius(size) = calc.sqrt(size.at(0) * size.at(0) + size.at(1) * size.at(1)) / 2

// Points along the arc of radius `r` around `v`, from direction `e1`
// sweeping `angle` degrees toward `e2`.
#let arc-points(v, e1, e2, angle, r) = {
  let cross = e1.at(0) * e2.at(1) - e1.at(1) * e2.at(0)
  let sign = if cross >= 0 { 1 } else { -1 }
  let n = calc.max(4, calc.ceil(angle / 6))
  range(n + 1).map(i => vec-add(v, vec-mul(vec-rot(e1, sign * angle * i / n), r)))
}

// An open polyline through `pts`.
#let polyline(pts, stroke) = curve(
  stroke: stroke,
  curve.move(to-em(pts.at(0))),
  ..pts.slice(1).map(p => curve.line(to-em(p))),
)

// Strokes shared by every figure: the shape itself, and the thinner
// angle markers.
#let figure-stroke(w) = (paint: black, thickness: w, join: "round")
#let mark-stroke(w) = (paint: black, thickness: w * 0.75, join: "round", cap: "round")

// Place a label centred on `c` horizontally, with its baseline where a
// degree label's would be (`text-h`: a degree label's height in em,
// top edge to baseline — what `measure` returns). Labels of different
// size or font then line up. Needs `context`.
#let place-label(c, body, text-h) = {
  let m = measure(body)
  place(top + left, dx: c.at(0) * 1em - m.width / 2, dy: (c.at(1) + text-h / 2) * 1em - m.height, body)
}

// The unknown: an italic letter, as in the algebra sheets, drawn larger
// than the degree labels so it stands out.
#let unknown-letter(variable) = text(font: ("STIX Two Text", "Noto Color Emoji"), style: "italic", variable)
#let unknown-scale = 1.4
