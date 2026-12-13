# Binary to decimal

## Goals

* Understand that each place (index) maps to a power of 2
* Write a binary number as a sum of powers of 2

## Dependencies

* Arithmetic
* Powers (powers of two)

## Example

```
blank:    1001 = ____

with index row (option):

    1 0 0 1
    -------
    3 2 1 0

solved, short:

    1001 = 2³ + 2⁰
         = 8 + 1
         = 9

solved, long:

    1 0 0 1
    | | | └── 1 × 2⁰ = 1
    | | └──── 0 × 2¹ = 0
    | └────── 0 × 2² = 0
  + └──────── 1 × 2³ = 8
  ----------------------
                       9
```

## Levels

* Level 1: 4 digits (e.g. 1001 = 9)
* Level 2: up to 8 digits; leading zeros allowed (e.g. 00101101)

## Options

* Index row: boxes under the number with each place's index (3 2 1 0)
* Powers-of-two cheat sheet (2⁰ to 2⁷) at the top of the page
* Solved style: short (18pt) or long (16pt)

## Notes

* Smaller text than the usual 22pt is fine here. Measured in a mock:
  - long, 4 digits: about 6.8 × 4.6 cm, 8 per page
  - long, 8 digits: about 8.8 × 7.5 cm, 4 per page
  - short, 8 digits worst case (11111111): about 17.2 × 2.5 cm, one
    line, 8 per page
* Exponents in math mode (Fira Math, its default 72% size), like
  algebra square-root, and
  the bounding box needs top padding so they stay inside it.

## Open questions

* The cheat sheet needs a new page layout (a band above the
  problems), and being optional means every sheet has to page both
  ways.
