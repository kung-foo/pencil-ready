// Binary to decimal, long style: each digit times its power of 2, then
// the sum.
//
//     1 0 1 1
//     | | | └── 1 × 2⁰ = 1
//     | | └──── 1 × 2¹ = 2
//     | └────── 0 × 2² = 0
//   + └──────── 1 × 2³ = 8
//   ──────────────────────
//                       11
//
// A blank problem prints this scaffold with blanks for each digit,
// each value and the sum: the structure is the lesson. The number is
// written with all `bits` places (0101). Spec:
// worksheet-specs/binary/binary-to-decimal.md.

#import "/lib/problems/shared.typ": problem-font, problem-features, problem-text-size-scaffold

// `data` = (value,).
// `opts` keys (with defaults):
//   bits: places in the number. Default 4.
//   operator: multiply glyph. Default `[#sym.times]`.
//   place-values: print each place's value (8 4 2 1) in boxes under
//     the number. Default false.
//   scaffold: in blank mode, print the scaffold (tree lines and
//     `_ × 2ⁿ = ___` rows). false prints only the number, `=` and the
//     room. Default true. Worked and answer-only ignore it.
//   answer-font / answer-color: styling for what the student writes
//     (digits and values in the rows, the sum, the answer). Default:
//     inherit.
// `mode` = "blank" | "worked" | "answer-only". "answer-only" prints the
// number and `= value`, in the same box as the worked problem.
#let binary-to-decimal-problem(data, mode: "blank", opts: (:), debug: false) = {
  let value = data.at(0)
  let bits = opts.at("bits", default: 4)
  let op = opts.at("operator", default: [#sym.times])
  let place-values = opts.at("place-values", default: false)
  let scaffold = opts.at("scaffold", default: true)
  let answer-font = opts.at("answer-font", default: none)
  let answer-color = opts.at("answer-color", default: none)

  set text(font: (problem-font, "Fira Math"), size: problem-text-size-scaffold, features: problem-features)
  show math.equation: set text(font: "Fira Math", features: ())

  let student(body) = {
    if answer-font != none { body = text(font: answer-font, size: 1.3em, body) }
    if answer-color != none { body = text(fill: answer-color, body) }
    body
  }
  // Digit for place p (0 = rightmost), and its value.
  let digit(p) = calc.rem(calc.quo(value, calc.pow(2, p)), 2)
  let place-value(p) = digit(p) * calc.pow(2, p)
  let blank(w) = box(width: w, height: 0.9em, stroke: (bottom: 0.6pt))

  // Geometry, in em of the scaffold text size.
  let gutter = 0.8em // room for the `+`
  let pitch = 0.9em // one digit column
  let row = 1.2em
  let label-size = if place-values {
    // The widest value (2^(bits-1)) has to fit one digit column.
    let digits = str(calc.pow(2, bits - 1)).len()
    calc.min(0.7, 0.8 / (0.6 * digits)) * 1em
  } else { 0em }
  let label-row = if place-values { 1.6 * label-size } else { 0em }
  let top = row + label-row + 0.2em
  let lines-x = gutter + bits * pitch + 0.2em

  context {
    // Columns sized for the widest content the place count allows, so
    // every cell on the sheet is the same size.
    // Every written digit sits in a cell as wide as the widest digit,
    // centred: the `×` and `=` line up down the rows, and a value's
    // digits stand centred over the ones below, even in a handwriting
    // font where 1 is much narrower than 2.
    let cell-w = calc.max(..range(10).map(d => measure(student(str(d))).width))
    let cells(n) = str(n).clusters().map(d => box(width: cell-w, align(center, student(d)))).join()
    // The row's digit box also holds the digit's blank.
    let digit-w = calc.max(cell-w, 0.7em.to-absolute())
    let factor-w = measure([#box(width: digit-w) #op $2^#(bits - 1)$ =]).width + 0.15em
    let value-w = calc.max(
      str(calc.pow(2, bits) - 1).len() * cell-w,
      1.8em.to-absolute(),
    ) + 0.1em
    let w = lines-x + factor-w + value-w
    let h = top + bits * row + 0.35em + row

    let digits-row = for c in range(bits) {
      let p = bits - 1 - c
      place(dx: gutter + c * pitch, box(width: pitch, height: row, align(center + horizon, str(digit(p)))))
      if place-values {
        place(dx: gutter + c * pitch, dy: row, box(
          width: pitch,
          height: label-row,
          stroke: 0.5pt + gray,
          align(center + horizon, text(size: label-size, fill: gray.darken(45%), str(calc.pow(2, p)))),
        ))
      }
    }

    let body = if mode == "answer-only" {
      digits-row
      place(dx: lines-x, box(height: row, align(horizon)[#sym.eq #student(str(value))]))
    } else if mode == "blank" and not scaffold {
      // Just the number and `=`; the box keeps the worked size, so the
      // student has the same room to write the working.
      digits-row
      place(dx: lines-x, box(height: row, align(horizon, sym.eq)))
    } else {
      digits-row
      let worked = mode == "worked"
      for p in range(bits) {
        let c = bits - 1 - p
        let x = gutter + c * pitch + pitch / 2
        let y = top + p * row + row / 2
        // Connector from the digit down and across to its row: one path,
        // so the corner is a clean mitred join, not two butt ends. 50%
        // grey so the digits stand out; the sum rule below stays black.
        place(curve(
          stroke: (paint: luma(50%), thickness: 0.8pt, join: "miter"),
          curve.move((x, row + label-row + 0.05em)),
          curve.line((x, y)),
          curve.line((lines-x - 0.2em, y)),
        ))
        let (d, v) = if worked {
          (student(str(digit(p))), cells(place-value(p)))
        } else {
          (blank(0.7em), blank(1.8em))
        }
        // Centre the row's text in its box (the grid's `align` only
        // places content within its cells), so the connector, drawn at
        // the box's middle, points at the middle of the digits.
        place(dx: lines-x, dy: top + p * row, box(height: row, align(horizon, grid(
          columns: (factor-w, value-w),
          align: (left + horizon, right + horizon),
          [#box(width: digit-w, align(center, d)) #op $2^#p$ #sym.eq], v,
        ))))
      }
      place(dy: top + (bits - 1) * row, box(height: row, align(horizon, sym.plus)))
      place(dy: top + bits * row + 0.15em, line(length: w, stroke: 1.2pt))
      place(dx: lines-x + factor-w, dy: top + bits * row + 0.35em, box(
        width: value-w,
        height: row,
        align(right + horizon, if worked { cells(value) } else { blank(1.8em) }),
      ))
    }

    // Inset so no ink touches the bounding box.
    box(stroke: if debug { 1pt + red } else { none }, inset: 0.15em, box(width: w, height: h, body))
  }
}
