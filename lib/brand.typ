// Pencil Ready brand mark for share images (assets/og-image.typ, the
// per-kind link-preview cards). Colors and proportions follow
// pencilready-logo-spec.md.

// Pencil underline — mirrors lib/header.typ brand spec (288:12 viewBox).
// Stretches horizontally; vertical bars keep fixed widths proportionally.
#let pencil-underline(width: 600pt, height: 24pt) = {
  let scale = width / 288pt
  box(width: width, height: height, {
    place(top + left, rect(width: 12pt * scale, height: height, fill: rgb("#E88E8A"), stroke: none))
    place(top + left, dx: 12pt * scale, rect(width: 6pt * scale, height: height, fill: rgb("#3E8948"), stroke: none))
    place(top + left, dx: 18pt * scale, rect(width: 6pt * scale, height: height, fill: rgb("#FDB600"), stroke: none))
    place(top + left, dx: 24pt * scale, rect(width: 6pt * scale, height: height, fill: rgb("#3E8948"), stroke: none))
    place(top + left, dx: 30pt * scale, rect(width: 252pt * scale, height: height, fill: rgb("#FDB600"), stroke: none))
    place(top + left, dx: 282pt * scale, rect(width: 6pt * scale, height: height, fill: rgb("#1A1A1A"), stroke: none))
  })
}

// "Pencil Ready" wordmark with the pencil bar layered BEHIND the text,
// stretched to the exact width of the text. `measure` gives the rendered
// width so the bar always matches no matter the font metrics. The pencil
// top sits at the bottom of the measure box so descenders ("y" in Ready)
// cross the top of the bar. `bar` is the pencil's height; `fill` the
// text colour (white on the Pinterest pin's blue band).
#let wordmark(size: 130pt, bar: 20pt, fill: rgb("#1e293b")) = context {
  let title = text(
    font: "Crimson Text",
    weight: "semibold",
    size: size,
    fill: fill,
  )[Pencil Ready]
  let m = measure(title)
  block(width: m.width, height: m.height, {
    // Draw pencil first → lower in paint order → behind the glyphs.
    place(top + left, dy: m.height, pencil-underline(width: m.width, height: bar))
    place(top + left, title)
  })
}
