# Fraction subtraction

## Goals

* Subtract fractions with the same denominator by subtracting the
  numerators
* Find a common denominator and rewrite both fractions over it
* Simplify the difference to lowest terms

## Dependencies

* Equivalent fractions
* Fraction simplification
* Times tables, for spotting a common multiple

## Example

```
blank:    5   1
          ─ − ─ =
          6   3

solved:   5   1   5   2
          ─ − ─ = ─ − ─        rewrite over the common denominator
          6   3   6   6
                  3
                = ─            combine the numerators
                  6
                  1
                = ─            simplify
                  2
```

## Levels

* Level 1: Same denominator: subtract the numerators (e.g. 5/8 − 3/8)
* Level 2: One denominator divides the other: only one fraction is
  rewritten (e.g. 3/4 − 1/2)
* Level 3: Different denominators: neither divides the other, both are
  rewritten (e.g. 3/4 − 2/3)
* Level 4: Mixed review: all three on one page (e.g. 5/6 − 3/8)

## Options

* Denominators: allowed denominators of both fractions, 2–20 (default
  2, 3, 4, 5, 6, 8, 10, 12). API only

## Notes

* Same generator and layout as Fraction addition
* Both fractions are proper and in lowest terms, and the first is
  strictly larger, so the answer is a positive proper fraction (never
  mixed or whole)
* The common denominator is at most 36
* The simplify row appears only when the difference reduces
* Level 1 fits 21 problems (3 × 7, no rewrite row); other levels 15
  (3 × 5)
* Every problem is drawn at most once. A denominator set with no valid
  problem is rejected (e.g. same denominator with only halves: 1/2 −
  1/2 isn't allowed)
* The answer key shows only the final answer

## TODO

* [idea] Denominators aren't in the configurator; every level uses the default
  set
* [idea] Custom row: the denominator set beside the relation, kept to combinations under the common-denominator cap of 36
