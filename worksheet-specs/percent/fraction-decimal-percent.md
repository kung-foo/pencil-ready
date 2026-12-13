# Fractions, decimals and percents

## Goals

* Read a decimal as a fraction over 10, 100 or 1000, then simplify it
* Turn a fraction into a decimal by rewriting it over 10, 100 or 1000
* Move between decimals and percents: percent means hundredths

## Dependencies

* Place value to hundredths (thousandths for Level 3)
* Equivalent fractions
* Simplifying fractions

## Example

One form is given; the student fills in the other two.

```
blank:    3
          ─ = ______ = ______ %
          4

solved:   3
          ─ =  0.75  =   75   %
          4
```

## Levels

* Level 1: Tenths and hundredths: denominators 10 and 100, so the
  fraction is the decimal read aloud (e.g. 7/100 = 0.07 = 7%)
* Level 2: Halves, quarters and fifths: denominators 2, 4, 5, 10, 20,
  25, 50 (e.g. 3/4 = 0.75 = 75%)
* Level 3: Eighths, and numbers above 1: adds denominators 8 and 40
  (three decimal places, half percents) and mixed numbers between 1
  and 2 (e.g. 1 3/8 = 1.375 = 137.5%)

## Options

* Denominators: any of 2, 4, 5, 8, 10, 20, 25, 40, 50, 100 (API only,
  default 2, 4, 5, 10, 20, 25, 50)
* Numbers above 1 (API only, default off)
* Which form is given: any / fraction / decimal / percent (API only,
  default any, which gives each form on a third of the page)

## Notes

* Only denominators that divide 1000, so every decimal ends within
  three places
* Fractions are in lowest terms, between 0 and 1; whole numbers are
  left out (nothing to convert)
* Numbers above 1 stay below 2 and only use denominators up to 10
  (1 3/8, not 1 37/50), so they're a minority on the page
* Each value appears once; if the pool is smaller than the page (only
  halves, say), some repeat to fill it
* 2 columns of 5, with room to work. The answer lines stay under the
  two missing forms even when solved, so a worked example still shows
  which form was given

## Open questions

* The API docs and the core type say numbers above 1 go "below 3"; the
  code stops below 2

## TODO

* [idea] Expose "which form is given" in the configurator (e.g. a
  percent-to-fraction-only sheet)
* [docs] Fix the "below 3" wording in the API param doc and the core type
* [idea] A level for thirds (0.333…, 33⅓%), which this sheet can't express
* [idea] Not a Custom row: `given` (which form is printed) fits better as a toggle beside the levels, like mean's addition stack
