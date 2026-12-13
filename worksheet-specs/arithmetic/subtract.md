# Subtraction

## Goals

* Line up numbers by place value and subtract column by column from the right
* Borrow ten from the next column when the top digit is too small
* Borrow across a zero, where the borrow ripples through two or more columns

## Dependencies

* Addition with carrying
* Subtraction as the inverse of addition

## Example

Vertical stack, answer below the line. Room above the top number is left
for the student's borrow marks.

```
blank:    73        solved:    73
        − 48                 − 48
        ────                 ────
                               25
```

## Levels

* Level 1: 2-digit, no borrow: two 2-digit numbers, no column borrows (e.g. 67 − 24)
* Level 2: 2-digit with borrow: two 2-digit numbers, every problem borrows at least once (e.g. 73 − 48)
* Level 3: 3-digit, mixed: two 3-digit numbers, no borrow rule, so some borrow and some don't, and borrows across a zero can turn up (e.g. 624 − 287)
* Level 4: 3-digit, ripple borrow: two 3-digit numbers, every problem has a borrow that chains through 2+ columns (e.g. 403 − 178)

## Options

The configurator shows only the levels; these are API-only.

* Digits per operand: 1-5 each, fixed or a range (e.g. `3,2`, `2-3,2`); default 2,2
* Borrowing: none / no-across-zero / any / force / ripple; default any

## Notes

* The larger number always goes on top: no negative answers. Equal numbers (answer 0) can occur
* Numbers have exactly the chosen digit count, so 1-digit operands are 1-9
* no-across-zero: borrowing is fine, but never from a 0 digit (403 − 157 is rejected)
* ripple needs a top number with 3+ digits: with 2-digit operands a borrow out of the tens would make the answer negative
* Max 2 operands
* Problems are unique while the pool allows; a narrow pool is filled by repeating problems
* Solved and answer key show only the difference, no borrow marks

## TODO

* [idea] no-across-zero, 4-5 digits and uneven operands (e.g. 3,2) are API-only
* [idea] No level uses no-across-zero; it would fill the jump from level 2 (2-digit borrow) to level 4 (ripple)
* [idea] No 1-digit facts level (e.g. 9 − 4)
* [bug] Impossible combinations (force with 1,1; ripple with a 1- or 2-digit top) produce an empty sheet that fails as a typst error ("unexpected comma", 400) instead of a clear validation message
* [idea] The worked example shows only the answer, not the borrow marks, so it doesn't demonstrate borrowing
* [idea] Custom row: digits per operand and borrow mode (including no-across-zero); needs the impossible combinations (force with 1,1, ripple with a 2-digit top) blocked in the controls first
