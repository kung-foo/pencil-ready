# Binary to decimal

## Goals

* Understand that each place (index) maps to a power of 2
* Write a binary number as a sum of powers of 2

## Dependencies

* Arithmetic
* Powers (powers of two)

## Example

```
short style, blank:     1011 =            (room for the working)

short style, solved:    1011 = 2³ + 2¹ + 2⁰
                             = 8 + 2 + 1
                             = 11

long style, blank (printed scaffold; the student fills the blanks):

    1 0 1 1
    | | | └── _ × 2⁰ = ___
    | | └──── _ × 2¹ = ___
    | └────── _ × 2² = ___
  + └──────── _ × 2³ = ___
  ------------------------
                       ___

long style, solved:

    1 0 1 1
    | | | └── 1 × 2⁰ = 1
    | | └──── 1 × 2¹ = 2
    | └────── 0 × 2² = 0
  + └──────── 1 × 2³ = 8
  ----------------------
                      11

place-value row (option), under the number in either style:

    1 0 1 1
    8 4 2 1
```

## Levels

* Level 1: 4 digits, always written with all 4 places (e.g. 0101 = 5)
* Level 2: 8 digits, always written with all 8 places
  (e.g. 00101101 = 45)

## Options

* Solved style: long (16pt) first; short (18pt) later
* Scaffold: on (default) or off. Off prints blank problems as just the
  number, `=` and the room, for students who know the method; the
  worked example and the answer key keep the full layout
* Place-value row: on or off. A row of boxes under the number with each
  place's value (8 4 2 1; 128 64 … 1 at 8 digits)

## Notes

* Numbers are padded to the level width, so every power appears in
  every problem and the rows line up; all zeros (0000) is left out.
  Level 1 has 15 numbers in all
* The long style's blank problem prints the scaffold: the tree lines
  and a `_ × 2ⁿ = ___` row per digit, plus the sum line. The structure
  is the lesson; the student writes each digit, each value and the sum
* The place-value row replaces the page-wide powers-of-two cheat sheet
  (dropped: it needed a new page layout). It keeps the digit spacing,
  so at 8 digits the values shrink (128 at about 7pt)
* An index row (3 2 1 0) or a row of powers (2³ … 2⁰) was considered
  and dropped: the scaffold rows already say `× 2ⁿ`, so only the
  values add something
* Smaller text than the usual 22pt (16pt for the long style). Cells,
  padding included:
  - 4 digits: 7.0 × 4.9 cm, 8 per page (2 × 4); with place values
    7.0 × 5.5 cm, 6 per page
  - 8 digits: 9.0 × 7.6 cm, 4 per page (2 × 2); just two columns, so
    the spacing is tight (row pitch 1.2em)
  - short style, 8 digits worst case (11111111), from a mock: about
    17.2 × 2.5 cm, one line
* The connector lines from each digit to its row are grey, so the
  numbers stand out; the sum line stays black
* Exponents in math mode (Fira Math, its default 72% size), like
  algebra square-root and powers, with top padding so they stay inside
  the box
* On the site: a new "Binary" section on the home page (decimal to
  binary joins it later; binary addition stays in Arithmetic for now)
* Mocks: `output/scratch/b2d/` (short vs long: `short-vs-long-1.png`)

* Long style is the default and is built first: the sheet is there to
  teach that each place is a power of 2, and the scaffold shows it.
  Short style packs more (about 7 per page at 8 digits, against 4) and
  comes later, for practice once the method is known
* The answer key prints `1011 = 11`, in a box the size of the problem
  so it lines up cell for cell with the problem page

## TODO

* [planned] Short solved style (18pt), as an option beside long
* [idea] Decimal to binary, the reverse sheet (`decimal-to-binary.md`)
