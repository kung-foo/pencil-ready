# Addition

## Goals

* Adding two single-digit numbers
* Carrying when a column adds up to more than 9

## Dependencies

* None

## Example

Vertical stack, carry row above, answer below the line.

```
   24       ¹
 + 12       67
 ----     + 49
          ----
           116
```

## Levels

* Level 1: single digits (e.g. 7 + 5)
* Level 2: 2 digits, no carrying (e.g. 24 + 12)
* Level 3: 2 digits, every problem carries (e.g. 67 + 49)
* Level 4: 3 digits, mixed (some carry, some don't)

## Options

* Carrying: none / mixed / always / chained across columns (e.g. 199 + 1)
* Number of addends: 2 or more
* Binary: same layout, base 2
* Answer grid: boxes under the line to keep digits in columns

## TODO

* [planned] Build the single-digit level 1; it isn't on the site yet, and it
  shifts the existing `?level=N` links by one
* [idea] Custom row: digits per operand, number of addends, carry mode
