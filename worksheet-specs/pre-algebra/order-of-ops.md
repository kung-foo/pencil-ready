# Order of operations

## Goals

* Do × and ÷ before + and −
* Work left to right within the same group
* Parentheses go first

## Dependencies

* Single-digit facts for all four operations
* Reading an expression left to right

## Example

```
blank:    5 + 6 × 2 = ____

solved:   5 + 6 × 2 = 17
```

The sheet has no working rows: solving fills in the answer.

## Levels

* Level 1: Two operations: three numbers, one of + − and one of × ÷,
  in either order (e.g. 5 + 6 × 2)
* Level 2: Three operations: four numbers, at least one + or − and at
  least one × or ÷ (e.g. 5 + 6 × 2 − 3)
* Level 3: Parentheses first: two operations with the + or − in
  brackets, either before or after the × or ÷ (e.g. (5 + 6) × 2,
  8 × (7 − 4))

## Options

* None beyond the levels (the API's `operations`, 2 or 3, default 2,
  and `parens`, default off, are what the levels set)

## Notes

* Every operand is 1–9
* Every intermediate value and the answer stay between 0 and 100
* Division always comes out even; never ÷ 1 (a free step) or ÷ 0 (e.g.
  `8 ÷ (5 − 5)`)
* No negative values along the way, including left-to-right subtraction
  (`2 − 5 + 4` is out)
* Every problem mixes the two groups: a page of only + − or only × ÷
  would not test precedence
* Parentheses always hold the + or −, so they change the result; the
  two shapes, (a ± b) × c and a × (b ± c), are a coin flip per problem
* No repeated expressions; pad with duplicates if the page still needs
  more
* 12 problems, 2 columns by default

## TODO

* [idea] With `parens=true` the `operations` param is ignored (always two
  operations); no three-operation level with parentheses
* [docs] No WORKSHEETS.md section for this kind
