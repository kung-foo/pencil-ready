# Division

## Goals

* Read a division as how many groups of one number fit inside another
* Recall the quotient straight from a known times table
* Work only with even divisions, as groundwork for long division

## Dependencies

* Multiplication drill (facts to at least 10 × 10)
* Multiplication and division as inverse operations
* Sharing into equal groups

## Example

Stacked (the US default):

```
blank:    56        solved:    56
        ÷  7                 ÷  7
        ────                 ────
                                8
```

One line: `56 ÷ 7 = ___`, solved `56 ÷ 7 = 8`.

## Levels

* None; the configurator shows the raw controls

## Options

* Largest quotient: 2-12, default 10 (slider)
* Layout: stacked or one line; default follows the locale (US stacked, Norwegian one line). Stacked: 12 problems in 4 columns; one line: 30 in 3

## Notes

* Divisor is always 2-9, quotient 1 up to the largest quotient; the dividend is divisor × quotient, so every problem divides evenly
* Quotient 1 is included (7 ÷ 7)
* 8 × largest-quotient unique facts (16 at 2). Problems are unique while the pool allows, then repeat to fill the page
* The one-line layout is the same component as the division drill
* In the API, `division=bracket` means the stacked layout here; no bracket is drawn

## TODO

* [idea] Divisor range is fixed at 2-9: no ÷ 1 and no ÷ 10-12, even with largest quotient 12 (the division drill has both)
* [idea] Overlaps the division drill: same facts, and the one-line layout is identical apart from count and repeats
* [idea] `max_quotient` is a single number here but a range on the division drill
* [idea] No levels
