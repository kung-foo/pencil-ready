# Fraction simplification

## Goals

* Divide numerator and denominator by their greatest common factor
* Convert an improper fraction to a mixed number
* Recognize a fraction already in lowest terms and copy it unchanged

## Dependencies

* Greatest common factor
* Times tables
* Division with remainder

## Example

```
blank:     6              solved:    6     3
           ─ = ____                  ─  =  ─
           8                         8     4

                                    11       3
                                    ── =  2  ─
                                     4       4
```

## Options

* Denominators: allowed denominators of the printed fraction, 2–20
  (default 2, 3, 4, 5, 6, 8, 10, 12). The configurator sets them as a
  range slider and drops primes of 7 and up from inside the range
* Max numerator: largest printed numerator, 2–99 in the API, 5–30 on the
  slider (default 20)
* Proper fractions only: no improper fractions, so no mixed-number
  answers (default off)
* Allow whole-number answers: e.g. 12/4 = 3 (default off; these read
  more like division)

## Notes

* Answers are one of: a reduced fraction, a mixed number, the same
  fraction (already simplest), or with the option on a whole number
* Every (numerator, denominator) pair is drawn at most once; if the
  pool is smaller than the page, repeat some to fill it
* At most two already-simplest proper fractions per page (two whenever
  there are any); the rest need work. If no fraction needs work (e.g.
  proper only with only prime denominators), the page is all
  copy-overs
* Improper fractions that are already in lowest terms still count as
  work (they become mixed numbers)
* 12 problems, 3 columns. No operator, so nothing changes between
  locales; worked and answer key look the same

## TODO

* [idea] Narrow settings give degenerate pages: proper only with denominators
  2–4 has one fraction that needs work (2/4), repeated to fill the page
* [docs] WORKSHEETS.md doesn't mention the two-per-page cap on
  already-simplest fractions
* [idea] No levels
