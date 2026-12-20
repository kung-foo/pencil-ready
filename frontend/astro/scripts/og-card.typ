// Per-kind og:image card, 600×315 pt: 1200×630 px at 144 ppi. The
// generator renders it at 576 ppi and downscales (see og-images.ts).
//
// Three renders of the same worksheet kind with different seeds, fanned
// out and cropped at the bottom edge: the front sheet's header and first
// rows stay legible at link-preview size, and the back sheets show
// different numbers, so the card reads as "one of many sheets", not a
// single static printable.
//
// Driven by frontend/astro/scripts/og-images.ts, which passes the three
// SVG paths (root-relative, front sheet first) as --input front/left/right.

#import "/lib/brand.typ": wordmark

#let front-svg = sys.inputs.at("front")
#let left-svg = sys.inputs.at("left")
#let right-svg = sys.inputs.at("right")

// Site palette: graph-paper theme in src/styles/index.css.
#let paper = rgb("#fbfdff")
#let grid-hue = 217deg
// `--grid-minor` / `--grid-major` at `--grid-opacity: 0.55`.
#let grid-minor = color.hsl(grid-hue, 70%, 60%).transparentize(100% - 4.4%)
#let grid-major = color.hsl(grid-hue, 70%, 50%).transparentize(100% - 9.9%)

// A4 in pt; the worksheets render identically on every paper, so A4 is
// the only size the card needs.
#let W = 595.28pt
#let H = 841.89pt
#let s = 0.62
#let card-w = 600pt
#let card-h = 315pt

#set page(width: card-w, height: card-h, margin: 0pt, fill: paper)

// Graph paper: 4pt minor / 20pt major lattice. At 144 ppi that is
// 8px / 40px, the site's 4px / 20px grid as seen on a 2x screen.
#let graph-paper(gap: 4pt) = {
  let line-w = 0.5pt
  for i in range(int(card-w / gap) + 1) {
    let c = if calc.rem(i, 5) == 0 { grid-major } else { grid-minor }
    place(dx: i * gap, rect(width: line-w, height: card-h, fill: c, stroke: none))
  }
  for j in range(int(card-h / gap) + 1) {
    let c = if calc.rem(j, 5) == 0 { grid-major } else { grid-minor }
    place(dy: j * gap, rect(width: card-w, height: line-w, fill: c, stroke: none))
  }
}
#place(graph-paper())

// The live preview's page: white, a 5% black ring, and two soft shadows
// (`0 4px 16px rgb(0 0 0 / 8%)`, `0 1px 3px rgb(0 0 0 / 6%)`). typst has
// no blur, so each shadow is a stack of faint rects growing outward.
#let soft-shadow(w, h, dy: 0pt, blur: 8pt, alpha: 8%, steps: 8) = {
  let a = alpha / steps
  for k in range(steps) {
    let o = blur * (k + 1) / steps
    place(dy: dy, rect(
      width: w,
      height: h,
      outset: o,
      radius: o,
      fill: black.transparentize(100% - a),
      stroke: none,
    ))
  }
}

#let sheet(file) = box(width: W * s, height: H * s, {
  soft-shadow(W * s, H * s, dy: 2pt, blur: 8pt, alpha: 8%)
  soft-shadow(W * s, H * s, dy: 0.5pt, blur: 1.5pt, alpha: 6%, steps: 3)
  place(rect(
    width: W * s,
    height: H * s,
    fill: white,
    stroke: 0.5pt + black.transparentize(95%),
    radius: 1pt,
    inset: 0pt,
    image(file, width: W * s, height: H * s),
  ))
})

#let cx = (card-w - W * s) / 2
#let sheet-y = 38pt
// The right sheet sits higher than the left so its top-left corner shows
// as a clear wedge above the front sheet. Lower it (dy +22pt and up) and
// only a 1pt sliver peeks out, which reads as a rendering glitch.
#place(dx: cx + 150pt, dy: sheet-y + 6pt, rotate(8deg, sheet(right-svg)))
#place(dx: cx - 150pt, dy: sheet-y + 26pt, rotate(-7deg, sheet(left-svg)))
#place(dx: cx, dy: sheet-y, sheet(front-svg))

// Wordmark straight on the paper, top left as in the site header.
#place(top + left, dx: 22pt, dy: 10pt, wordmark(size: 30pt, bar: 5pt))
