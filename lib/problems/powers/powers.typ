// Powers: write bᵉ out as repeated multiplication, then multiply.
//
//   3⁴ = 3 × 3 × 3 × 3
//      = 81
//
// b⁰ and b¹ have nothing to write out, so they solve on one row
// (5⁰ = 1, 5¹ = 5). Two rows, `=` signs in one column, like the algebra
// sheets; a blank cell prints only `bᵉ =` and keeps the room below.
//
// Digits and exponents are in Fira Math (math mode for the exponent,
// at the font's own 72% script size), like algebra square-root.

#import "/lib/problems/shared.typ": problem-text-size-horizontal

// `data` = (base, exponent, answer).
// `opts` keys (with defaults):
//   operator: multiply glyph. Default `[#sym.times]`.
//   widest: (base, exponent) of the widest written-out row the
//     sheet's ranges allow; sizes the right-hand column so every cell
//     on the sheet is the same width. Default: this problem.
//   widest-power: (base, exponent) for the widest left-hand side.
//     Default: this problem.
//   answer-font / answer-color: styling for what the student writes
//     (the written-out row and the answer). Default: inherit.
// `mode` = "blank" | "worked" | "answer-only". "answer-only" puts the
// answer on the first row and leaves the second empty.
#let powers-problem(data, mode: "blank", opts: (:), debug: false) = {
  let (base, exponent, answer) = data
  let op = opts.at("operator", default: [#sym.times])
  let widest = opts.at("widest", default: (base, exponent))
  let widest-power = opts.at("widest-power", default: (base, exponent))
  let answer-font = opts.at("answer-font", default: none)
  let answer-color = opts.at("answer-color", default: none)

  set text(font: "Fira Math", size: problem-text-size-horizontal)
  show math.equation: set text(font: "Fira Math", features: ())

  let student(body) = {
    if answer-font != none { body = text(font: answer-font, size: 1.3em, body) }
    if answer-color != none { body = text(fill: answer-color, body) }
    body
  }
  let power(b, e) = $#str(b)^#str(e)$
  // `3 × 3 × 3 × 3`; nothing to write out below exponent 2.
  let written(b, e) = if e >= 2 {
    range(e).map(_ => str(b)).join([ #op ])
  }
  let value(b, e) = str(calc.pow(b, e))

  // Column widths from the widest problem on the sheet, measured at
  // the size it's printed, so the `=` lands at the same x in every cell.
  context {
    let (wb, we) = widest
    let (pb, pe) = widest-power
    let lhs-w = measure(power(pb, pe)).width
    let rhs-w = calc.max(
      measure(student(written(wb, we))).width,
      measure(student(value(wb, we))).width,
    )
    let eq-w = measure(sym.eq).width

    let one-row = exponent < 2 or mode == "answer-only"
    let row1 = if one-row { student(str(answer)) } else { student(written(base, exponent)) }
    let row2 = student(str(answer))
    let show1 = mode != "blank"
    let show2 = mode == "worked" and not one-row

    // Top inset so the exponent stays inside the box: math reports its
    // height by cap height, and the exponent sits above it.
    box(
      stroke: if debug { 1pt + red } else { none },
      inset: (top: 0.5em, bottom: 0.4em, x: 0.2em),
      grid(
        columns: (lhs-w, eq-w, rhs-w),
        column-gutter: 0.3em,
        row-gutter: 1.3em,
        align: (right + horizon, center + horizon, left + horizon),
        power(base, exponent), sym.eq, if show1 { row1 } else { hide(row1) },
        [], if show2 { sym.eq } else { hide(sym.eq) }, if show2 { row2 } else { hide(row2) },
      ),
    )
  }
}
