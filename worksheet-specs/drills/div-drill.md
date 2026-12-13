# Division drill

## Goals

* Name the quotient for any product in a known table
* See that one product carries two facts (56 ÷ 7 and 56 ÷ 8)
* Recall fast enough to make simple and long division routine

## Dependencies

* Multiplication drill for the same tables
* Division as undoing multiplication

## Example

One fact per line, three to a row.

```
blank:    56 ÷ 7 = ___
solved:   56 ÷ 7 = 8
```

## Levels

* None; the configurator shows the raw controls

## Options

* Divisors: comma-separated numbers or ranges, 1-12; default 2-9 (text field)
* Quotients: a range, 1-12; default 2-9 (range slider, 2-12)
* Count (API only): how many facts, 0 = all of them; default 0, max 200

## Notes

* Every divisor × every quotient; the dividend is their product, so every problem divides evenly
* No commutative dedup: 56 ÷ 7 and 56 ÷ 8 are different facts. Only exact repeats from overlapping divisor ranges are dropped
* Shuffled. By default every fact is on the sheet: 2-9 × 2-9 is 64 facts, one page (a page holds about 66)
* No repeats: a count above the number of facts just gives all of them
* Max 3 columns; no instructions line

## TODO

* [idea] Count isn't in the configurator, so the sheet always has every fact
* [idea] The quotient slider starts at 2; the API accepts 1
* [idea] Divisor 1 is accepted from the text field (trivial n ÷ 1 facts)
* [idea] API param `max_quotient` is really a min-max range, and on simple division the same name is a single number
* [docs] Stale comments in `lib.rs` say the quotient range defaults to 1-10; the server and CLI use 2-9
