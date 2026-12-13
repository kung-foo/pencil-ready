# Decimal addition

## Goals

* Line up the decimal points before adding
* Carry across the decimal point the same way as in whole-number addition
* Write trailing zeros so every number has the same decimal places

## Dependencies

* Column addition with carrying
* Place value after the decimal point (tenths, hundredths)

## Example

```
blank:      18.7        solved:      18.7
          + 24.6                   + 24.6
          ──────                   ──────
                                     43.3
```

## Levels

* Level 1: Tenths: two numbers from 10.0 to 99.9 (e.g. 12.5 + 34.7)
* Level 2: Hundredths: two numbers from 10.00 to 99.99
  (e.g. 12.34 + 56.78)

## Options

* Integer-part digits per operand, 1-5 each, ranges allowed; the
  count of entries sets the number of addends, 2-4 (API only, default
  `2,2`)
* Decimal places, 1-4 (API only; the API default is 2, Level 1 is 1)

## Notes

* Every number on the sheet, the answer included, has the same number
  of decimal places, so the points line up in one column
* The integer part has exactly the digit count asked for (2 digits =
  10-99); the decimal part is any value, so `12.30` can appear with
  its trailing zero printed
* No carry control: carries fall where they fall
* Repeated problems are skipped; if there aren't enough unique ones,
  some repeat to fill the page
* 4 columns of 3. The worked example shows only the answer, with no
  carry digits
* Wider numbers need fewer columns: 3-digit integer parts with 2
  places already fail at the default 4 columns ("too wide")

## Open questions

* The third goal (pad with trailing zeros) never comes up: every
  operand is printed with the same decimal places already

## TODO

* [idea] Mixed decimal places per operand (12.5 + 3.75), so padding with
  zeros is actually practised
* [idea] A carry option like whole-number addition (none / any / force)
* [idea] A level with three addends or with whole numbers mixed in (14 + 2.6)
* [docs] The decimal sheets are missing from WORKSHEETS.md
* [idea] Custom row: whole-number digits and decimal places (3-4 places); default columns must shrink as numbers widen, or wide settings fail the column check
