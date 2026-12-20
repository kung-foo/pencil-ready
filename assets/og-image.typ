// Open Graph / social share image for pencilready.com
// Two sizes — OG meta uses the 1200×630; README banners and other
// narrow contexts use the 600×315. Both render from the same source.
//
//   typst compile --root . --font-path fonts assets/og-image.typ frontend/astro/public/og-image-1200x630.png --ppi 72
//   typst compile --root . --font-path fonts assets/og-image.typ frontend/astro/public/og-image-600x315.png  --ppi 36
//
// Page dimensions below stay at 1200pt × 630pt — `--ppi` scales the
// rasterized output.

#import "/lib/brand.typ": wordmark

#set page(
  width: 1200pt,
  height: 630pt,
  margin: 0pt,
  fill: rgb("#fbfdff"),
)

// Graph-paper grid. Pale primary-blue at low alpha, 24pt cells — matches
// the live site's `[data-theme="graph-paper"]` page background.
#let grid-line-color = rgb(37, 99, 235, 20)
#let cell = 24pt

#place(top + left, {
  // Vertical lines
  for i in range(0, 51) {
    place(top + left, dx: i * cell, line(
      start: (0pt, 0pt),
      end: (0pt, 630pt),
      stroke: 1pt + grid-line-color,
    ))
  }
  // Horizontal lines
  for j in range(0, 27) {
    place(top + left, dy: j * cell, line(
      start: (0pt, 0pt),
      end: (1200pt, 0pt),
      stroke: 1pt + grid-line-color,
    ))
  }
})

// Left-aligned hero. Placed with a generous left margin and vertically
// centered; the right side of the canvas is reserved for the worksheet
// mockup below.
#place(left + horizon, dx: 72pt, block(width: 720pt, {
  wordmark(size: 130pt, bar: 20pt)
  v(48pt)
  text(
    font: "Roboto Slab",
    size: 34pt,
    fill: rgb("#475569"),
  )[Free printable math worksheets]
}))

// Fake worksheet on the right — A4 portrait (210:297). Uses abstract
// shapes for the problem grid so we're not baking real content into the
// share card. Rotated slightly for visual interest.
#let worksheet-preview(height: 520pt) = {
  let width = height * 210 / 297
  rotate(4deg, origin: center + horizon, box(
    width: width,
    height: height,
    fill: white,
    stroke: 1pt + rgb("#94a3b8"),
    radius: 3pt,
    inset: 18pt,
    {
      set text(font: "Roboto Slab", fill: rgb("#334155"))
      // Name / Date header (matches lib/header.typ structure)
      grid(
        columns: (auto, 1fr, auto, 60pt),
        column-gutter: 5pt,
        align: bottom,
        text(size: 9pt, weight: "bold")[Name:],
        line(length: 100%, stroke: 0.4pt),
        text(size: 9pt, weight: "bold")[Date:],
        line(length: 100%, stroke: 0.4pt),
      )
      v(6pt)
      line(length: 100%, stroke: 1.2pt)
      v(18pt)

      // 4-column x 3-row grid of vertical-addition silhouettes. The
      // operator sits in its own column so the digit placeholders
      // line up vertically on both rows (ones over ones, tens over tens).
      let problem-slot() = {
        let bar-color = rgb("#e2e8f0")
        let digit = rect(width: 10pt, height: 14pt, fill: bar-color, stroke: none, radius: 1pt)
        let op = box(width: 10pt, height: 14pt, align(center + horizon, text(size: 13pt, weight: "bold")[+]))
        align(center, stack(
          spacing: 4pt,
          grid(
            columns: (10pt, 10pt, 10pt),
            column-gutter: 3pt,
            row-gutter: 4pt,
            [], digit, digit,
            op, digit, digit,
          ),
          line(length: 38pt, stroke: 0.6pt),
        ))
      }

      grid(
        columns: (1fr,) * 4,
        rows: (1fr,) * 3,
        align: center + top,
        ..range(12).map(_ => problem-slot()),
      )
    },
  ))
}

#place(right + horizon, dx: -72pt, worksheet-preview(height: 450pt))
