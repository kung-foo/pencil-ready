# Multiplication

## Goals

* Write one partial product per digit of the multiplier
* Shift each partial product one place left as you move up the multiplier
* Add the partial products to get the final answer

## Dependencies

* Multiplication drill (times tables to at least 10 × 10)
* Addition with carrying

## Example

Vertical stack. With a multi-digit multiplier the working is one partial
product per multiplier digit (ones first), written out with trailing
zeros, then a line and the sum.

```
blank:    37        solved:    37
        × 24                 × 24
        ────                 ────
                              148
                              740
                              ───
                              888
```

## Levels

* None; the configurator shows the raw controls

## Options

* Digits per operand: top and bottom, 1-5 each, fixed or a range (e.g. `3,2`, `2-3,1`); default 2,2. One value is used for both
* Answer grid: boxes under the line, one per digit column, one row per partial product plus the sum; when solved, a + before the last partial. Default off. Only this sheet has it
* Columns and problem count default to as many as fit one page: at most 4 columns and 12 problems

## Notes

* Max 2 operands; top digits + bottom digits at most 9 (5,5 is rejected)
* Numbers have exactly the chosen digit count, so × 1 and multipliers with a 0 digit (× 40) can appear
* Writing room: 1 row for a 1-digit multiplier, N + 1 rows for an N-digit one, sized by the largest multiplier on the sheet
* Problems are unique while the pool allows; a narrow pool (1,1 has 81) is filled by repeating problems
* Answer key shows only the product

## TODO

* [idea] No levels: a free-text digits field where other arithmetic sheets have a ladder (e.g. 2 × 1, 3 × 1, 2 × 2, 3 × 2)
* [idea] No way to avoid trivial problems: × 1, or a 0 multiplier digit giving an all-zero partial row
* [idea] The worked example doesn't show carry digits
* [docs] Stale comment in `multiply.rs`: says partial products aren't filled in, but the solved render draws them
