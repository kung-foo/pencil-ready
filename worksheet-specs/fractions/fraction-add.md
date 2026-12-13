# Fraction addition

## Goals

* Add fractions with the same denominator by adding the numerators
* Find a common denominator and rewrite both fractions over it
* Simplify the sum, writing an improper result as a mixed number

## Dependencies

* Equivalent fractions
* Fraction simplification (reducing, improper to mixed)
* Times tables, for spotting a common multiple

## Example

```
blank:    2   3
          ─ + ─ =
          3   4

solved:   2   3    8    9
          ─ + ─ = ── + ──      rewrite over the common denominator
          3   4   12   12
                  17
                = ──           combine the numerators
                  12
                    5
                = 1 ──         simplify
                    12
```

## Levels

* Level 1: Same denominator: combine the numerators (e.g. 3/8 + 1/8)
* Level 2: One denominator divides the other: only one fraction is
  rewritten (e.g. 1/2 + 1/4)
* Level 3: Different denominators: neither divides the other, both are
  rewritten (e.g. 2/3 + 3/4)
* Level 4: Mixed review: all three on one page (e.g. 5/6 + 3/8)

## Options

* Denominators: allowed denominators of both fractions, 2–20 (default
  2, 3, 4, 5, 6, 8, 10, 12). API only

## Notes

* Both fractions are proper and in lowest terms
* The common denominator is at most 36 (1/9 + 1/4 is the widest), which
  keeps the rewritten fractions and the cell narrow
* The simplify row appears only when it changes something (reduce,
  improper to mixed, or a whole number like 1/2 + 1/2 = 1)
* Same-denominator problems skip the rewrite row, so level 1 cells are
  two rows tall and fit 21 problems (3 × 7); other levels 15 (3 × 5)
* Every problem is drawn at most once; the space is large (hundreds per
  level). A denominator set with no valid problem for the level is
  rejected
* The answer key shows only the final answer

## TODO

* [idea] Denominators aren't in the configurator; every level uses the default
  set
* [idea] Custom row: the denominator set beside the relation, kept to combinations under the common-denominator cap of 36
