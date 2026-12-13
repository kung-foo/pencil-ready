# Percent of a number

## Goals

* Find 10% by dividing by 10 and 50% by halving
* Build other percents from those (25% = half of 50%, 35% = 25% + 10%)
* Multiply by the percent as a decimal, then place the point

## Dependencies

* Fractions, decimals and percents
* Dividing by 10, halving, quartering
* Decimal multiplication (two digits by two digits)

## Example

```
blank:    37% of 48 = ______
          (room below for the working)

solved:   37% of 48 = 17.76

                48
            × 0.37
            ──────
               336
              1440
            ──────
             17.76
```

## Levels

* Level 1: 10% and 50%: bases up to 200, whole-number answers
  (e.g. 10% of 140 = 14)
* Level 2: 20%, 25% and 75% (plus 10% and 50%): bases up to 400,
  whole-number answers (e.g. 25% of 84 = 21)
* Level 3: Any percent, decimal answers: 1-99% of a two-digit number,
  answers with up to two decimals (e.g. 37% of 48 = 17.76)

## Options

* Percents: values or ranges from 1 to 100 (API only, default 10, 20,
  25, 50, 75)
* Largest base, 10-1000 (API only, default 400)
* Allow decimal answers (API only, default off)

## Notes

* Bases run from 10 to the largest base
* Without decimal answers, only pairs with a whole answer are used:
  37% only gets bases 100, 200, …, which is why Level 3 allows decimals
* If no base works for the percents given, the sheet is rejected
* Each percent gets its fair share of the page, so 50% (many bases)
  doesn't crowd out 35% (few); a long list like 1-99 is sampled across
  its whole range
* Trailing zeros are dropped from the answer (58% of 340 = 197.2)
* The working is the base times the percent as a decimal (50% → 0.5),
  as a column multiplication with partial products. Blank cells reserve
  room for the widest (999 × 0.99)
* 2 columns of 3. If the pool is smaller than the page, some problems
  repeat

## Open questions

* The Level 1 label example is 10% of 240, but Level 1 bases stop at
  200

## TODO

* [bug] Fix the Level 1 label example (en and nb)
* [idea] A level between 2 and 3: other whole-number percents (5%, 15%, 35%)
  on friendly bases
* [idea] 100% is accepted by the API but trivial; consider capping at 99
* [idea] Problems that ask for the percent or the base (what % of 80 is 20?)
* [idea] Custom row: chosen percents (e.g. 15%), largest base, decimal answers
