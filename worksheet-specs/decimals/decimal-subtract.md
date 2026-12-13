# Decimal subtraction

## Goals

* Line up the decimal points before subtracting
* Borrow across columns, including across the decimal point
* Read the answer as a decimal, not a whole number

## Dependencies

* Column subtraction with borrowing
* Decimal addition

## Example

```
blank:      52.3        solved:      52.3
          − 18.6                   − 18.6
          ──────                   ──────
                                     33.7
```

## Levels

* Level 1: Tenths: two numbers from 10.0 to 99.9 (e.g. 34.7 − 12.5)
* Level 2: Hundredths: two numbers from 10.00 to 99.99
  (e.g. 56.78 − 12.34)

## Options

* Integer-part digits for the two operands, 1-5 each, ranges allowed
  (API only, default `2,2`; one value is used for both)
* Decimal places, 1-4 (API only; the API default is 2, Level 1 is 1)

## Notes

* Always two numbers. The larger goes on top, so the answer is never
  negative
* Both numbers and the answer have the same decimal places, so the
  points line up in one column
* The integer part has exactly the digit count asked for; the decimal
  part is any value, trailing zeros included
* Two equal numbers aren't excluded, so an answer of 0.0 is possible
  (rare)
* No borrow control: borrows fall where they fall
* Repeated problems are skipped; if there aren't enough unique ones,
  some repeat to fill the page
* 4 columns of 3. The worked example shows only the answer
* Wider numbers need fewer columns: 7 printed digits (4-digit integer
  parts, 3 places) fail at the default 4 columns ("too wide")

## TODO

* [idea] A borrow option like whole-number subtraction (none / any / force /
  ripple), including a borrow across the point on every problem
* [idea] Mixed decimal places (5.4 − 2.37), which needs a zero written in
* [idea] Drop problems where both numbers are the same
* [idea] Custom row: whole-number digits and decimal places (3-4 places); default columns must shrink as numbers widen, or wide settings fail the column check
