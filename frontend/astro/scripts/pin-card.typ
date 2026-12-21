// Per-kind Pinterest pin, 500×750 pt: 1000×1500 px (2:3) at 144 ppi.
// The generator renders it at 576 ppi and downscales (see og-images.ts).
//
// A blue header band (site primary) with the wordmark top left, the
// motto top right, the worksheet title and "free … generator" centred,
// and the pencil along the band's bottom edge. Below it the page's
// example sheet, whole and centred, its top overlapping the band.
//
// The band is the same height on every pin: the title gets a slot sized
// for a full-size title, and a long title shrinks to fit one line with
// its baseline where a full-size one would sit.
//
// Driven by frontend/astro/scripts/og-images.ts, which passes the sheet
// SVG (root-relative), the title and the subtitle as --input.

#import "/lib/brand.typ": pencil-underline, wordmark

#let sheet-svg = sys.inputs.at("sheet")
#let title = sys.inputs.at("title")
#let subtitle = sys.inputs.at("subtitle")

// Site palette: src/styles/index.css (graph-paper theme, `--primary`,
// `--accent`).
#let paper = rgb("#fbfdff")
#let band-fill = rgb("#2563eb")
#let motto-fill = rgb("#dbeafe")
#let grid-hue = 217deg
#let grid-minor = color.hsl(grid-hue, 70%, 60%).transparentize(100% - 4.4%)
#let grid-major = color.hsl(grid-hue, 70%, 50%).transparentize(100% - 9.9%)

// A4 in pt; worksheets render identically on every paper.
#let W = 595.28pt
#let H = 841.89pt
#let pin-w = 500pt
#let pin-h = 750pt
#let margin = 14pt
#let bar = 6pt
#let title-max = 50pt
#let title-min = 34pt

#set page(width: pin-w, height: pin-h, margin: 0pt, fill: paper)

// Graph paper, as in og-card.typ.
#let graph-paper(gap: 4pt) = {
  let line-w = 0.5pt
  for i in range(int(pin-w / gap) + 1) {
    let c = if calc.rem(i, 5) == 0 { grid-major } else { grid-minor }
    place(dx: i * gap, rect(width: line-w, height: pin-h, fill: c, stroke: none))
  }
  for j in range(int(pin-h / gap) + 1) {
    let c = if calc.rem(j, 5) == 0 { grid-major } else { grid-minor }
    place(dy: j * gap, rect(width: pin-w, height: line-w, fill: c, stroke: none))
  }
}
#place(graph-paper())

// The live preview's soft page shadow, as in og-card.typ.
#let soft-shadow(w, h, dy: 0pt, blur: 8pt, alpha: 8%, steps: 8) = {
  let a = alpha / steps
  for k in range(steps) {
    let o = blur * (k + 1) / steps
    place(dy: dy, rect(width: w, height: h, outset: o, radius: o,
      fill: black.transparentize(100% - a), stroke: none))
  }
}

#let sheet(s) = box(width: W * s, height: H * s, {
  soft-shadow(W * s, H * s, dy: 3pt, blur: 10pt, alpha: 9%)
  soft-shadow(W * s, H * s, dy: 0.5pt, blur: 1.5pt, alpha: 6%, steps: 3)
  place(rect(width: W * s, height: H * s, fill: white, radius: 1pt,
    stroke: 0.5pt + black.transparentize(95%), inset: 0pt,
    image(sheet-svg, width: W * s, height: H * s)))
})

// The site header's tagline, English in every locale.
#let motto = text(font: "Roboto Slab", size: 12pt, tracking: 0.04em,
  fill: motto-fill)[print → solve → sharpen → repeat]

// `bottom-edge: "descender"` so the measured height covers the "g" in
// "straight": the subtitle goes below that, not below the baseline.
#let heading(size) = text(font: "Crimson Text", weight: "semibold",
  size: size, fill: white, bottom-edge: "descender", title)
#let cap(size) = measure(text(font: "Crimson Text", weight: "semibold",
  size: size, bottom-edge: "baseline", "H")).height
#let sub = text(font: "Roboto Slab", size: 19pt, fill: white, subtitle)

#context {
  let avail = pin-w - 2 * margin
  // Largest size up to `title-max` at which the title fits one line;
  // below `title-min` it wraps instead (no title does today).
  let size = title-max
  while size > title-min and measure(heading(size)).width > avail { size -= 2pt }
  let t = block(width: avail, align(center, par(leading: 0.25em, heading(size))))

  let mark = wordmark(size: 22pt, bar: 3.5pt, fill: white)
  let mark-y = margin * 0.9
  let motto-y = mark-y + measure(mark).height - measure(motto).height - 2pt
  let title-y = mark-y + measure(mark).height + 3.5pt + 12pt
  let slot = calc.max(measure(heading(title-max)).height, measure(t).height)
  let sub-y = title-y + slot + 1pt
  let band-h = sub-y + measure(sub).height + 34pt + bar

  place(rect(width: pin-w, height: band-h, fill: band-fill, stroke: none))
  place(dy: band-h - bar, pencil-underline(width: pin-w, height: bar))
  place(dx: margin, dy: mark-y, mark)
  place(dx: pin-w - margin - measure(motto).width, dy: motto-y, motto)
  place(dx: margin, dy: title-y + cap(title-max) - cap(size), t)
  place(dx: margin, dy: sub-y, block(width: avail, align(center, sub)))

  // The whole sheet, as large as fits below, its top 24pt up inside
  // the band.
  let top = band-h - 24pt
  let s = calc.min((pin-h - 12pt - top) / H, avail / W)
  place(dx: (pin-w - W * s) / 2, dy: top, sheet(s))
}
