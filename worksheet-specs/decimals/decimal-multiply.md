# Decimal multiplication

## Goals

* Multiply as if both numbers were whole, then place the decimal point
* Count decimal places: the answer has as many as both factors together
* Check the size: 2.5 × 3 is near 7, not 75 or 0.75

## Dependencies

* Times tables
* Column multiplication
* Place value after the decimal point (tenths, hundredths)

## Example

```
blank:       4.7        solved:       4.7
          ×  5.6                   ×  5.6
          ──────                   ──────
                                      282
                                     2350
                                   ──────
                                    26.32
```

Partial products are written as whole numbers. With a one-digit whole
multiplier (2.5 × 3) there's a single answer row.

## Levels

* Level 1: Tenths × whole: 1.0-99.9 times 2-9 (e.g. 2.5 × 3)
* Level 2: Hundredths × whole: 1.00-99.99 times 2-9 (e.g. 1.23 × 4)
* Level 3: Decimal × decimal: 1.0-9.9 times 1.0-9.9, with partial
  products (e.g. 4.7 × 5.6)

## Options

* Integer-part digits of the top number, 1-5, a range allowed (API
  only, default 2)
* Decimal places of the top number, 1-4 (API only, default 1)
* Multiplier integer part from/to, 0-99 (API only, default 2-9)
* Decimal places of the multiplier, 0-4; 0 means a whole number (API
  only, default 0)

## Notes

* Answer decimal places = top + multiplier decimal places, printed in
  full (2.5 × 4 = 10.0)
* Multipliers equal to 0 are skipped
* Working rows: one for a one-digit multiplier, otherwise one partial
  product per multiplier digit plus the sum. Every cell on a page gets
  the rows of the widest multiplier allowed, so they're the same height
* Repeated problems are skipped; if there aren't enough unique ones,
  some repeat to fill the page
* 4 columns by default; wide settings fail with "too wide" until
  columns are reduced

## Open questions

* The Level 3 label example is 2.5 × 0.3, but its multiplier never goes
  below 1.0
* Multiplier 0 to 0 with a whole multiplier passes validation but
  makes an empty sheet, and the PDF then fails to build
* Large settings (5 digits, 4 places, multiplier up to 99.9999)
  overflow the product: a panic in debug builds, a wrong answer in
  release

## TODO

* [bug] Fix the Level 3 example (en and nb), or let Level 3 multipliers go
  below 1
* [bug] Reject settings that leave no problems or overflow the product
* [idea] A level for × 10 / × 100 / × 0.1 (moving the point)
* [docs] Update stale comments: the `DecimalMultiply` doc in core says
  "single answer-row layout", and `decimal-vertical-stack.typ` says it
  serves multiply
