# Two-step equations

## Goals

* Undo operations in reverse order: remove the constant, then divide by
  the coefficient
* Keep the equation balanced: do the same to both sides
* Read three forms: (a · x) + b = c, b + (a · x) = c, (a · x) − b = c

## Dependencies

* One-step equations
* Times tables up to 12 × 12
* A letter as a placeholder for an unknown number

## Example

```
blank:    (4 · x) + 5 = 21
                      =
                      =

solved:   (4 · x) + 5 = 21
                4 · x = 16
                    x = 4
```

The blank problem keeps the two `=` signs and the room for the
working; the left-hand sides are left for the student.

## Levels

* Level 1: Smaller values: a from 2 to 9, b from 1 to 20, x from 0 to 15,
  forms mixed (e.g. 4x + 7 = 31)
* Level 2: Larger values: a from 2 to 12, b from 1 to 50, x from 0 to 30,
  forms mixed (e.g. 8x + 37 = 109)

## Options

* Implicit multiplication: 4x instead of (4 · x), default off (API only)
* Mix forms: vary between the three forms, default on (API only; off
  gives only (a · x) + b = c)
* Variable letter, default x (API only)

## Notes

* Multiplication is always written ·, never × (it looks like x)
* The coefficient term is in parentheses on the first row only
* a is at least 2: a = 1 is a one-step problem
* x is a whole number, 0 and 1 included: (5 · x) + 10 = 10 means x = 0
* c is computed from a, b and x, so the answer is always whole
* (a · x) − b = c only when a · x ≥ b, so c never goes negative
* Every (a, b, x) triple appears at most once, with a random form
* No padding: a very narrow API range can give a short sheet
* 8 problems, 2 columns by default

## TODO

* [idea] Implicit, mix forms and variable aren't in the configurator
* [bug] The level examples are written 4x + 7 = 31, but the sheet prints
  (4 · x) + 7 = 31 (implicit is off at every level)
* [idea] The API allows b = 0 (b range 0–99), which collapses to a one-step
  problem
* [bug] Short pools aren't padded with duplicates, unlike most sheets
* [docs] WORKSHEETS.md shows the blank problem with `4 · x = ___` and
  `x = ___` printed and uses ×; the sheet prints only the `=` signs and
  always uses ·
* [idea] Custom row: the a/b/x ranges. `variable` and `implicit` (4x vs 4 · x) are display choices, better as toggles beside the levels
