# One-step equations

## Goals

* Isolate x by applying the inverse of the operation acting on it
* Keep the equation balanced: do the same to both sides
* Read four forms: x + b = c, x − b = c, a · x = c, x ÷ a = c

## Dependencies

* Arithmetic facts for the operations in use
* A letter as a placeholder for an unknown number
* Inverse operations: addition with subtraction, multiplication with
  division

## Example

```
blank:    x + 7 = 12
              x =

solved:   x + 7 = 12
              x = 5
```

Two rows; there is no in-between step, so a worked problem just fills
in the answer.

## Levels

* Level 1: Plus & minus: x + b = c and x − b = c, with b and x from
  1 to 15 (e.g. x + 7 = 12)
* Level 2: Times & divide: a · x = c and x ÷ a = c, a from 2 to 9, x
  from 0 to 10 (e.g. 5 · x = 30)
* Level 3: All four: every form, a from 2 to 12, b from 1 to 50, x from
  0 to 30 (e.g. x + 47 = 73)

## Options

* Variable letter, default x (API only; any single character, emoji
  included)

## Notes

* Multiplication is always written ·, never × (it looks like x)
* x is always a whole number, 0 or more
* x − b = c only when x ≥ b, so c never goes negative
* x ÷ a = c only when a divides x, so c is a whole number
* The enabled forms share the page evenly: each form's pool is shuffled
  and contributes the same number of problems, so the large + pool
  doesn't crowd out × and ÷
* Pad with duplicates if the pools are short
* 10 problems, 2 columns by default

## TODO

* [idea] Variable letter isn't in the configurator
* [idea] Level 2's x ÷ a = c has x (the dividend) only up to 10, so every
  quotient is 5 or less and there are only 24 division problems
* [bug] An API combination with an empty pool (subtract only, every b greater
  than every x) gives a blank page instead of a 400
* [docs] No WORKSHEETS.md section for this kind; the generator's header says
  add and subtract are on by default, but the API defaults every form
  off and rejects none
* [idea] Custom row: the four form switches (e.g. division only) and the a/b/x ranges; needs the empty subtract-only case rejected first
