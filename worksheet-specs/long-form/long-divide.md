# Long division

## Goals

* Run the four-step cycle: divide, multiply, subtract, bring down
* Pick the first quotient digit by asking whether the divisor fits the leading digits
* Carry the remainder down column by column, ending at zero or a final remainder

## Dependencies

* Division (times tables in reverse)
* Subtraction with borrowing
* Keeping columns aligned down the page

## Example

Bracket (the US default). Quotient above the bar; under the dividend,
each step's product, a short line, then what's left with the next digit
brought down.

```
blank:       ___        solved:      213
         4 ) 852                 4 ) 852
                                     8
                                     ─
                                     05
                                      4
                                      ─
                                      12
                                      12
                                      ──
                                       0
```

## Levels

* Level 1: 2-digit dividends: 2-digit number ÷ 2-9, divides evenly (e.g. 84 ÷ 6); 12 problems
* Level 2: 3-digit dividends: 3-digit number ÷ 2-9, divides evenly (e.g. 432 ÷ 4); 8 problems
* Level 3: 4-digit, with remainders: any 4-digit number ÷ 2-9, so most leave a remainder (e.g. 5432 ÷ 7); 6 problems (4 in one-line layout)

## Options

* Layout: bracket or one line (`852 ÷ 4 = 213` with the working written under the dividend); default follows the locale (US bracket, Norwegian one line)
* API only: dividend digits 2-4, fixed or a range (e.g. `2-3`), default 3; remainders on/off, default off

## Notes

* Divisor is always one digit, 2-9
* Without remainders the quotient is picked so divisor × quotient has the right digit count: always divides evenly
* With remainders the dividend is any number in range, so about 1 in 4 still divide evenly. With solve first on, a problem with a remainder is moved to the front
* A remainder is written `r=3` after the quotient
* Bracket working starts at the first digit: if the divisor doesn't fit, it writes 0 and brings down the next digit
* One-line working starts at the shortest leading chunk the divisor fits into; a step where it doesn't fit still writes −0
* Writing room: 2 rows per dividend digit
* Columns and problem count default to as many as fit one page: at most 4 columns and 12 problems
* Problems are unique while the pool allows, then repeat to fill the page

## TODO

* [idea] Remainders only come with 4-digit dividends: no 2- or 3-digit level with remainders, no 4-digit level without. Big jump from level 2 to 3
* [bug] Remainder mode doesn't guarantee a remainder (about 1 in 4 problems divide evenly)
* [idea] No 2-digit divisors
* [idea] The two layouts start the working differently (bracket writes a 0 step for a leading digit the divisor doesn't fit; one line skips it)
* [docs] WORKSHEETS.md says dividend digits default to 2 and take a single number; the server defaults to 3 and accepts a range
* [docs] Stale comment in `divide.rs`: says the remainder isn't rendered in solved mode; both layouts draw it
* [idea] Custom row: dividend digits (2-4) and a remainder toggle, so 2-3 digits with remainders and 4 digits without are reachable
