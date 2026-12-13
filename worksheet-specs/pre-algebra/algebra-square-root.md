# Squares and square roots

## Goals

* Isolate the squared or rooted term, then undo it
* Move both ways between x² and √x on the same sheet
* Read six forms: three built on x², three on √x

## Dependencies

* Squares 0² to 10² and the matching roots, by heart
* One-step and two-step equations
* Squaring and taking a square root as inverses

## Example

```
blank:    √x + 4 = 9
                 =
                 =

solved:   √x + 4 = 9
              √x = 5
               x = 25
```

## Options

* Squares: x² + b = c, b + x² = c, x² − b = c
* Square roots: √x + b = c, b + √x = c, √x − b = c
* At least one must be on; the configurator starts with both on and
  won't let the last one be switched off. In the API both default off
  and "neither" is a 400
* Constant range b, default 1–50 (API only)
* Variable letter, default x (API only)

## Notes

* The number under the operator (x for squares, √x for roots) is 0 or
  2–10, fixed: the curriculum target is squares to 10² by heart. 1 is
  left out because 1² and √1 make it a one-step problem
* Only the positive root: x² = 4 gives x = 2
* The three forms of each family always mix; the minus form only when
  it keeps c at 0 or more
* One problem per (number, b) pair for each family switched on, with a
  random form; shuffled
* No padding: with defaults the pool is hundreds of problems, but a
  one-value b range through the API gives only 10 per family
* 8 problems, 2 columns by default

## TODO

* [idea] b range and variable letter aren't in the configurator
* [idea] No levels: the two family switches are the only control, so there's
  no easier sheet (small b) or harder one
* [docs] WORKSHEETS.md says the b range defaults to 1–30 and the families
  default on; the API defaults are 1–50 and off. It also says the
  number under the operator runs 0–10 without mentioning that 1 is
  skipped
* [idea] The API allows b = 0 (x² + 0 = c)
* [bug] Short pools aren't padded with duplicates, unlike most sheets
  (CLAUDE.md: generators use `pad_with_duplicates`); a one-value b range
  with one family gives only 10 problems
