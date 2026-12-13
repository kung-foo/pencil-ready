# Mean

## Goals

* Work in order: total everything, then divide
* Divide by how many values there are, not by a number from the set
* Check the mean sits in the middle of the data

## Dependencies

* Column addition with carrying, three or four numbers
* Long division by a one-digit divisor
* Reading decimals to tenths (Level 3)

## Example

```
blank:    23, 39, 35, 23

          mean = ____        (room for the sum and the division)

solved:   23, 39, 35, 23

             23                 30
             39            4 ⟌ 120
             35               -12
           + 23                 00
           ────                 -0
            120                  0
          mean = 30
```

## Levels

* Level 1: Small numbers: 3 or 4 values from 1 to 99, 4 problems in 2
  columns, room for the addition stack and the division (e.g. 23, 39,
  35, 23)
* Level 2: Three-digit numbers: 3 or 4 values from 100 to 249, same
  layout as Level 1 (e.g. 163, 172, 145)
* Level 3: Eight numbers, tenths: 8 values from 10.0 to 99.9, 2
  problems in 1 column, open work space with no stack or division
  printed (e.g. 66.8, 63.0, 62.1, 35.6, …)

## Options

* Print the addition stack (Levels 1-2; default off): the values
  stacked and the division drawn with its divisor; the sum is left for
  the student. On or off, the cell is the same size
* Division layout: bracket or one-line (852 : 4 = 213); defaults to
  the language's style, hidden on Level 3
* API only: values per set, 3-8, a range allowed (default 3-4); digits
  per value, 1-3, a range allowed (default 1-2); tenths (default off)

## Notes

* Every mean is exact, a whole number (or whole tenths): the mean is
  picked first and the values spread around it, so the set reads like
  real measurements
* Values stay within a quarter of the value range of the mean; a set
  of all-equal values is never used
* The sum is capped at 999 (999.0 with tenths) so the division stays 3
  digits by 1, which is why Level 2 stops at 249
* A range of counts mixes 3- and 4-value sets on one page, so the
  divisor changes and the student has to count
* More than 6 values, or tenths, switches to the open work space: the
  stack would not fit and the division has no decimal support
* Repeated sets are skipped; if there aren't enough, some repeat

## TODO

* [bug] Sets of 5 or 6 values fit only one column, so API calls that keep
  the default 2 columns fail with "too wide"
* [idea] A level between 2 and 3: 5-6 whole values, still with the stack
* [idea] Mean with a remainder or a decimal answer (sum 125 ÷ 4 = 31.25)
* [docs] Mean is missing from WORKSHEETS.md
