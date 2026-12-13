# Fraction multiplication

## Goals

* Multiply across: the whole number times the numerator, over the
  denominator
* Simplify to a whole number once the denominator divides the numerator
* Recognize which whole-and-fraction pairs give a whole answer

## Dependencies

* Multi-digit multiplication
* Simple division
* Reading a fraction as numerator over denominator

## Example

```
blank:          7
          30 × ── =
               10
                  =

solved:         7    210
          30 × ── =  ───
               10     10
                  =   21
```

## Options

* Denominators: allowed denominators, 2–12 (default 2, 3, 4, 5, 10)
* Unit fractions only: the numerator is always 1 (default off)
* Whole-number range: 2–99 (default 2–20). API only

## Notes

* Every answer is a whole number: the whole number is always a multiple
  of what the denominator needs (for 7/10, a multiple of 10)
* Numerators run from 1 to denominator − 1 and aren't reduced, so 2/4
  and 5/10 appear alongside 1/2
* Two rows per problem with the = signs aligned: multiply across, then
  the whole-number answer. The answer key shows only the answer
* 12 problems, 3 columns
* Every (whole, fraction) combination is drawn at most once, and the
  page is not padded: a small pool gives a short page (12ths, unit
  only, wholes 2–30 gives two problems), and an empty one fails with a
  typst error
* The multiply sign follows the locale

## TODO

* [bug] Pad with repeats like the other generators, and reject empty
  configurations with a readable error
* [idea] Whole-number range isn't in the configurator
* [idea] Denominators are a free-text field, unlike the slider on
  simplification
* [idea] Decide whether unreduced fractions (2/4, 6/10) belong on the sheet
* [idea] No levels
