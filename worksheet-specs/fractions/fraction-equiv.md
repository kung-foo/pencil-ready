# Equivalent fractions

## Goals

* Scaling numerator and denominator alike leaves the value unchanged
* Find the scale factor between two fractions and apply it to the blank
* Work with the blank in any of the four positions

## Dependencies

* Reading a fraction as numerator over denominator
* Multiplication and division facts

## Example

```
blank:    2     ┌──┐          solved:   2     ┌──┐
          ─  =  └──┘                    ─  =  │ 8│
          3      12                     3     └──┘
                                                12
```

## Options

* Denominators: allowed denominators of the base fraction, 2–20
  (default 2, 3, 4, 5, 6, 8, 10)
* Scale: range of the multiplier, 2–10 (default 2–5)
* Missing: which slot is blank: any (a random slot per problem), left
  numerator, left denominator, right numerator or right denominator
  (default any)
* Proper only: the base fraction is proper (default on)

## Notes

* Each problem is a base fraction in lowest terms and a copy scaled by
  k; which side holds the base is random, so the blank can be in either
  fraction
* With proper only off, the base numerator runs up to denominator × the
  largest scale (e.g. 9/2 = 45/10)
* Every (base, k) combination is drawn at most once; if the pool is
  smaller than the page, repeat some to fill it
* 12 problems, 3 columns. The blank is an outlined box; the answer key
  writes the number in it
* No operator, so nothing changes between locales

## Open questions

* "Left numerator" etc. name a position, not a role: with the sides
  flipped at random, a fixed slot is sometimes in the base fraction
  and sometimes in the scaled one

## TODO

* [idea] No configurator controls at all: the page shows only the shared
  settings, and every option above is URL/API only
* [idea] No levels
* [docs] Not documented in WORKSHEETS.md
* [idea] With proper only off, improper base numerators reach den × max scale
  (up to 199/20 with a 2–10 scale), far larger than the proper sheets
