# Multiplication drill

## Goals

* Recall a times-table fact in a few seconds without counting up to it
* Treat 7 × 3 and 3 × 7 as one fact
* Build the fluency that multi-digit multiplication depends on

## Dependencies

* Multiplication as repeated addition
* Skip counting (2, 4, 6 or 5, 10, 15)
* At least one table introduced, usually the 2s or the 10s

## Example

One fact per line, three to a row.

```
blank:    7 × 3 = ___
solved:   7 × 3 = 21
```

## Levels

* None; the configurator shows the raw controls

## Options

* Tables: comma-separated numbers or ranges, 1-12 (e.g. `7`, `2,5,10`, `1-10`); default 1-10 (text field)
* Other factor: a range, 1-12; default 1-10 (range slider)
* Count (API only): how many facts, 0 = all of them; default 0, max 200

## Notes

* Every table × every factor, then commutative pairs dropped: if both 2 × 7 and 7 × 2 come up, only 2 × 7 is asked (smaller factor on the left)
* A single table keeps the table on the left (7 × 1 … 7 × 10)
* Shuffled. By default every fact is on the sheet: 1-10 × 1-10 is 55 facts, one page. A page holds about 66; 1-12 × 1-12 (78) runs to two
* No repeats: a count above the number of facts just gives all of them
* Max 3 columns; no instructions line

## TODO

* [idea] Count isn't in the configurator, so the sheet always has every fact
* [idea] With several tables the smaller factor always goes left (2 × 7, never 7 × 2); there's no way to ask both orders
* [idea] Table 1 and factor 1 are in the default, so trivial 1 × n facts are always included
* [idea] Tables is a free-text field and the other factor a slider; inconsistent controls for the same kind of range
* [docs] WORKSHEETS.md says default 2 columns and max 40 problems; the server defaults to 3 columns and allows 200
