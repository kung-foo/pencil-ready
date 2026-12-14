# Worksheet Types

## Constraints

- **Max digits per operand**: 5
- **Max problems per page**: 16
- **Max operands**: 4 (addition only; subtraction and multiplication are always 2)

## Shared parameters

All worksheet types accept these (CLI flag names shown; HTTP query
params are identical except `problems` replaces `--problems` and
`include_answers` uses an underscore).

- `digits: list[DigitRange]` — digit count per operand, comma-separated
  (e.g. `2,2`, `3-5,2`). Length determines operand count. Default
  varies per type.
- `problems: u32` — number of problems on the page (1–16 for
  non-drill; up to 40 for drills). Default 12 (or per-type).
- `cols: u32` — columns in the grid. Default varies per type.
- `pages: u32` — number of pages. Each page has `problems` unique
  problems. `pages > 1` requires PDF output.
- `paper: string` — paper size passed to typst. Default `a4`.
- `seed: u64?` — optional random seed for reproducible output. Used
  in the filename slug and the PDF-title when set.
- `solve_first: bool` — render the first problem as a worked example
  so the student can see the method. Each type defines its own idea
  of "solved" (filled-in answer, partial products, x = N, etc.).
- `include_answers: bool` — append an answer-key section after the
  problem page(s). One answer page per problem page. PDF-only.
  Answers are compact: just the final numeric answer, not the full
  worked steps.
- `locale: us | no` — printed language (English / Norwegian Bokmål),
  decimal separator, and `×` / `÷` vs `·` / `:` operator defaults. See
  SPEC.md → Locale.
- `division: bracket | equation` — division layout for long-divide,
  simple-divide and mean. Defaults to the locale's style (us: bracket,
  no: equation). See SPEC.md → Division style.
- `symbol: string?` — explicit operator override (typst expression,
  e.g. `sym.colon`). Wins over `locale`.
- `debug: bool` — draw red/blue debug borders on problem boxes and
  grid cells.

## Addition

Supports 2 or more operands via `--digits` (e.g. `--digits 2,2,2` for
three addends).

- `carry: none | any | force | ripple` (default: any)
  - **none** — no column sum reaches the radix (no carrying). Easiest.
  - **any** — no constraint, random mix.
  - **force** — every problem has at least one carry.
  - **ripple** — every problem has a carry that chains through 2+
    consecutive columns. Hardest.
  - Carry detection works for 2 or 3+ operands (column sums can
    exceed 20 with 3 addends).
- `binary: bool` — render in base 2. The `digits` values are
  reinterpreted as **bit counts** per operand, and the rendered
  numbers appear in binary with leading-zero padding. Pair with
  `--digits 4,4` or similar. Carry rules use radix 2. Operand range
  is `[0, 2^d − 1]` — the high bit isn't forced, so `carry=none` is
  feasible at any bit width.

When the unique problem space is smaller than the requested count
(e.g. 2-bit binary + `carry=none` has only 9 unique solutions),
`pencil-ready-core` resamples from the valid set to fill the page —
students get some repetition rather than a short worksheet.

## Subtraction

Always 2 operands. First operand is always >= second (no negative results).

- `borrow: none | no-across-zero | any | force | ripple` (default: any)
  - **none** — no column requires borrowing. Easiest.
  - **no-across-zero** — borrowing OK, but never across a 0 digit (e.g. 403 - 157 is rejected because the borrow from ones must ripple past the 0 in tens).
  - **any** — no constraint, random mix.
  - **force** — every problem has at least one borrow.
  - **ripple** — every problem has a borrow that chains through 2+ consecutive columns. Hardest.

## Multiplication

Always 2 operands. No operation-specific parameters yet.

## Simple Division

Tests times-table recall. Divisor (2-9) × quotient (1 to max_quotient). Always divides evenly.

```
  16          equation style:
÷  4          16 : 4 = ___
────
```

- `max_quotient: u32` (2-12, default: 10)
  - Caps how high the answer can be. Tests knowledge of tables up to N.
  - Dividend range is a consequence: divisor (2-9) × quotient (1-max_quotient).
  - e.g. max_quotient=5 → dividends 2-45. max_quotient=12 → dividends 2-108.

### Problem generation

- Pick divisor (2-9), pick quotient (1 to max_quotient)
- Compute dividend = divisor × quotient

## Long Division

Practices the long division algorithm with larger numbers. Divisor is always 1 digit (2-9).

```
      ____         equation style:
  4 │ 852          852 : 4 = 213
                  -8
                   05
                   -4
                    12
                   -12
                     0
```

In the equation style the working starts at the shortest leading chunk
the divisor fits into, and a step where it doesn't fit still writes `-0`.
A remainder is written `213 rest 3` (prefix from the locale).

- `digits: u32` (2-4, default: 2) — dividend digit count
- `remainder: bool` (default: false)
  - When false, all problems divide evenly.
  - When true, problems may have a remainder.

### Problem generation

- **No remainder**: pick divisor (2-9), pick quotient such that dividend = divisor × quotient stays in digit range.
- **With remainder**: pick divisor (2-9), pick dividend randomly in digit range.

## Multiplication Drill

Horizontal times-table recall. Tests rapid recall of specific multiplication tables.

```
7 × 3 = ___     4 × 9 = ___
```

Layout is horizontal with 2-3 columns, many problems per page. Uses the shared `--symbol` override for locale (e.g. `sym.dot.c` for Norwegian `·`).

- `multiplicand: list[range]` — which table(s) to drill, comma-separated. Supports ranges.
  - `--multiplicand 2` → the 2s table: 2×1, 2×2, ... 2×10
  - `--multiplicand 2,3` → the 2s and 3s tables mixed together
  - `--multiplicand 1-10` → all tables 1-10 (default)
  - `--multiplicand 1-12` → full extended tables
- `multiplier: range` — the range of the other factor (default: 1-10)
  - `--multiplier 1-12` → test up to ×12

### Commutative deduplication

If `2 × 7` is in the problem set, `7 × 2` is excluded. This avoids testing the same fact twice. The multiplicand is always shown on the left.

### Problem generation

- Enumerate all pairs: for each multiplicand M in the selected tables, pair with each multiplier N in the multiplier range
- Deduplicate: if both (M, N) and (N, M) would appear (because N is also a selected multiplicand), keep only the one where M ≤ N
- Shuffle the resulting list
- If the total exceeds `num_problems`, take a random subset
- If the total is less than `num_problems`, use all of them (don't pad with duplicates)

### Constraints

- Max problems per page: higher than other worksheets — up to 40 for horizontal layout
- Default columns: 2 (horizontal problems are wider)
- Multiplicand range: 1-12
- Multiplier range: 1-12

## Division Drill

The same facts as the multiplication drill, rendered in reverse so the
student recalls the *quotient* given the product.

```
56 ÷ 7 = ___     24 ÷ 3 = ___
```

Uses the same horizontal layout and locale-sensitive symbol (÷ in US,
`:` in Norway). Problems are enumerated from a times-table range
(divisor × quotient = dividend) and rendered as `dividend ÷ divisor`.

### Parameters

- `divisor: list[range]` — which divisors to drill (default: `2-9`).
- `max_quotient: range` — range of the quotient (default: `2-9`).
- `count: u32` — number of problems (0 = all enumerated pairs).

### Problem generation

- Enumerate all `(divisor, quotient)` pairs in range; compute
  `dividend = divisor × quotient`.
- Division is *not* commutative, so no dedup step — `12 ÷ 3` and
  `12 ÷ 4` are both meaningful.
- Shuffle; take `count` or all.

## Fraction Multiplication

Whole number times a proper fraction with a clean integer answer. Teaches
the two-step procedure: multiply across, then simplify. The fraction is
rendered with `math.frac` (numerator stacked over denominator).

```
        7    210           4    80
30  ×  ── = ───        20 × ─ = ──
       10    10              5   5
          =  21                = 16
```

Two-row step-by-step layout per problem with vertically aligned `=` signs.
Row 1 holds the multiply-across intermediate fraction (numerator = `whole
× num`, denominator unchanged). Row 2 holds the simplified integer. No
pre-drawn answer blanks — the student writes directly on the line.

### Parameters

- `denominators: list[u32]` — allowed denominators (default: `2,3,4,5,10`)
- `min_whole: u32` / `max_whole: u32` — range for the whole number (default: `2-20`)
- `unit_only: bool` — if true, numerator is always 1; if false, numerator is
  randomly chosen from `1..denominator-1` (default: `false`)
- `solve_first: bool` — render the first problem filled in as a worked
  example showing the multiply-across intermediate and the simplified
  integer. Default: `false`.

Always 3 columns. The number of problems controls how much vertical
breathing room each problem gets (more problems = less space between rows).

### Layout

- Two-row grid per problem. Row 1 shows `whole × num/den =` on the left
  and an empty slot on the right (or the intermediate fraction if solved).
  Row 2 shows `=` and an empty slot (or the integer answer if solved).
- The `=` signs align vertically across both rows.
- A fixed-width slot is reserved to the right of each `=` so solved and
  unsolved problems share the same bounding box.
- Row gutter is `problem-line-height` (1.3em), matching the stack
  spacing used by vertical add/multiply problems.

### Constraints

- Whole-number final answer only: `whole × numerator` must be divisible by
  `denominator`. The generator picks compatible combinations.
- Denominators are limited to `2-12` (5th-grade scope)
- Whole number is at most 2 digits

### Locale

Same locale rules as the multiplication drill — `--locale us` shows `×`,
`--locale no` shows `·`. The fraction itself doesn't change between locales.

### Problem generation

1. Pick a denominator from the allowed set.
2. Pick a numerator: `1` if `unit_only`, else random in `1..denominator-1`.
3. Pick a whole number `w` such that `w × num` is divisible by `den`
   (stride = `den / gcd(num, den)`), landing within `whole_range`.
4. Enumerate all valid `(whole, num, den)` triples, shuffle, and take
   `num_problems`.

### Layout component

```typst
fraction-multiplication-problem((30, 7, 10), opts: (operator: [#sym.times]))
```

The equation is rendered in math mode with Fira Math pinned as the math
font — the default math font inherits the outer text's letter-spacing and
breaks multi-digit numerators/denominators (e.g. "10") into "1 0".

## Factor Pairs

Kind `factor-pairs`: every factor of a number, as pairs that multiply to
make it (`1 × 24`, `2 × 12`, `3 × 8`, `4 × 6`), trying 1, 2, 3, … until
the pairs meet.

### Parameters

- `max_number: u32` — largest number (10–100). Numbers come from its
  top two thirds (10–30 for 30), so each level practises its own size
  of number. Default 30.
- `primes: bool` — include primes (one pair, `1 × p`). Default false.
- `exact_rows: bool` — show only as many pair rows as each number has,
  as a hint for how many to find; the rest of the cell stays blank, so
  it's the same size. A toggle beside the level picker. Default false.

Levels: 10–30; 20–60; 33–100 with primes.

### Problem generation

Shuffle the candidates (composites in the range, plus primes with
`primes`) and take a page's worth; pad if the pool is smaller. The cell
reserves a row per pair for the candidate with the most pairs
(`factor_pairs::rows`: 4 up to 30, 6 up to 60 or 100), so every cell is
the same size and blank rows don't give away the count.

### Layout component

```typst
factor-pairs-problem((24,), opts: (rows: 4))                  // blank
factor-pairs-problem((36,), mode: "worked", opts: (operator: [#sym.dot.op]))
```

The number, then `rows` rows of `__ × __`. Solved modes fill in the
pairs (they are the answer); rows past the last pair are hidden. A
square ends on a pair with itself (`6 × 6`). Cell 4.4 cm wide, 1.2 cm
plus 0.85 cm per row: four columns, as many rows as fit
(`factor_pairs_default_problems`). The multiply sign follows the
locale. Problems are one-number arrays, emitted as `(24,)`.

## Prime Factorization

Kind `prime-factors`: `24 = ___`, written as a product of primes,
smallest first (`2 · 2 · 2 · 3`), with room under it for a factor tree.

### Parameters

- `max_number: u32` — largest number (10–100). Composites come from its
  top two thirds. Default 30.

Levels: 10–30; 20–60; 33–100.

### Problem generation

Shuffle the composites in the range and take a page's worth; pad if the
pool is smaller.

### Layout component

```typst
prime-factors-problem((24,))                                  // blank
prime-factors-problem((96,), mode: "worked", opts: (operator: [#sym.dot.op]))
```

The problem line over room for the biggest tree allowed (64's six
leaves, 96's depth), so blank cells leave the student room for their
own tree. The worked tree splits each number into its closest factor
pair (24 → 4 · 6), so it stays balanced and short, and circles the
primes; the component builds the tree and answer itself. "answer-only"
writes just the answer. Cell 8.3 × 6.5 cm: 2 columns of 3. The number
is right-aligned in room for three digits so the `=` lines align. The
multiply sign follows the locale.

## Greatest Common Factor

Kind `gcf`: `GCF(12, 18) = ___` (`SFF(12, 18)`, største felles faktor,
in Norwegian), with a line per number to list its factors. Practice for
simplifying fractions: dividing a fraction's numerator and denominator
by their GCF simplifies it in one step.

### Parameters

- `max_number: u32` — largest number in a pair (10–100). Default 30.
- `coprime: bool` — mix in pairs whose GCF is 1 (a fraction already in
  simplest form). Default false.
- `slots: bool` — a blank per factor (`6: __ __ __ __`) instead of
  one line per number, so the student knows how many factors to find.
  A toggle beside the level picker, independent of the level. Default
  false.

Levels: numbers up to 30; up to 60; up to 100 with `coprime`.

### Problem generation

1. Enumerate every pair `a < b` with `4 ≤ a`, `b ≤ max_number` and
   `GCF ≤ 12` (and `GCF > 1` unless `coprime`), grouped by GCF. The
   smaller number comes first, like a numerator.
2. Shuffle each group and the order of the groups, then deal
   round-robin, so the answers vary instead of being mostly 2. The cap
   at 12 keeps answers within the times tables; above it a pair is
   almost always a number and its double (`GCF(37, 74)`). Shuffle the
   page; pad if the pool is smaller.

### Layout component

```typst
gcf-problem((12, 18, 6))                                  // blank
gcf-problem((60, 96, 12), mode: "worked", opts: (label: "SFF"))
```

The problem line, then a line per number labelled `12:`. A worked
example lists each number's factors (at a smaller size) and rings the
common ones, 1 included; the largest ring is the answer, so a pair
whose only ring is 1 has GCF 1. The component lists the factors itself and asserts
the generator's answer. The lines are as long as the longest list
allowed (96: twelve factors, all ringed), so every cell is the same
size: one column of 5. The expression is boxed to its widest form
(`GCF(100, 100)`), so the `=` lines up down the page. `line-width`
shortens the lines (thumbnails). With `slots`, each number's blanks
share the same line, up to a handwriting-sized cap (2.2em), so the cell
is the same size either way. Locale: the label
(`LocaleStrings::gcf_label`, `GCF` / `SFF`).

## Fraction Simplification

Rewrite each fraction in its simplest form. Covers three answer
shapes within one layout: reduce a fraction, convert an improper
fraction to a mixed number, or recognize that it's already in lowest
terms and copy it unchanged.

```
 6                11                7
 ─ = ___          ── = ___         ── = ___
 8                 4                17

        3                     3                 7
       ─                    2 ─                ──
       4                     4                 17
```

Single-row `num/den = ___` layout per problem. The answer slot is a
visible underline when blank; when solved, it holds one of:

- a reduced proper fraction (e.g. 6/8 → 3/4)
- a mixed number (e.g. 11/4 → 2 3/4)
- the same fraction if already coprime (e.g. 7/17 → 7/17)
- a pure whole number (only when `include_whole` is set)

### Parameters

- `denominators: list[u32]` — allowed denominators of the **printed**
  fraction. Default `2,3,4,5,6,8,10,12`. The *reduced* denominator is
  derived — denominators listed here don't have to be coprime with
  anything; they drive the problem LHS.
- `max_numerator: u32` — maximum printed numerator (default 20).
  Setting this larger than the largest denominator lets improper
  fractions appear.
- `proper_only: bool` — if true, only proper fractions (num < den)
  appear; answers are always fractions, never mixed numbers. Default
  false — a good worksheet mixes proper and improper.
- `include_whole: bool` — if true, allow problems whose reduced form
  collapses to a pure whole number (e.g. 12/4 → 3). Default false —
  these read more like division than simplification.
- `solve_first: bool` — render the first problem filled in with its
  simplified form. There's no intermediate "work" step to show.

### Problem generation

1. Enumerate every `(num, den)` pair where `den ∈ denominators` and
   `1 ≤ num ≤ max_numerator`.
2. Skip improper pairs when `proper_only`.
3. Skip pairs whose reduced denominator is 1 (the answer is a whole
   number) unless `include_whole`.
4. Shuffle and take `num_problems`.
5. If the pool is smaller than requested, pad via
   `pad_with_duplicates` so the page still fills.

### Layout component

```typst
fraction-simplification-problem((6, 8))                  // blank
fraction-simplification-problem((20, 6), mode: "worked") // 3 1/3
```

No operator or locale-specific symbol — the fraction bar and `=` are
universal.

## Fraction Addition and Subtraction

Two kinds, `fraction-add` and `fraction-subtract`, sharing one
generator (`fraction_add.rs`) and one component. Add or subtract two
proper fractions and write the answer in simplest form (reduced;
improper results as mixed numbers).

```
1   1   3   2
─ + ─ = ─ + ─        rewrite over the common denominator
2   3   6   6
        5
      = ─            combine the numerators
        6
```

### Parameters

- `denominators: list[u32]` — allowed denominators of both operands
  (2–20). Default `2,3,4,5,6,8,10,12`.
- `relation: same | multiple | unrelated | any` — how the two
  denominators relate, which is what sets the difficulty. Default `any`.
  - **same** — `3/8 + 1/8`: combine the numerators.
  - **multiple** — `1/2 + 1/4`: one denominator divides the other, so
    only one fraction is rewritten.
  - **unrelated** — `2/3 + 3/4`: neither divides the other; both are
    rewritten over a new common denominator.

Levels 1–4 are same, multiple, unrelated, then all of them mixed.

### Constraints

- Operands are proper fractions in lowest terms.
- The common denominator is at most 36 (`MAX_COMMON_DENOMINATOR`), which
  keeps the rewritten fractions, and the cell, narrow.
- Subtraction keeps the first fraction strictly larger, so answers are
  positive.
- A configuration with no valid problems (e.g. `relation=same` with only
  `denominators=2` for subtraction) is rejected with an error.

### Problem generation

1. Enumerate every `(a, b, c, d)` with `b, d ∈ denominators` matching
   `relation` and the common-denominator cap, `a/b` and `c/d` proper and
   reduced (and `a/b > c/d` for subtraction).
2. Shuffle and take `num_problems`; pad via `pad_with_duplicates` if the
   pool is smaller.
3. Each problem carries its answer, `(a, b, c, d, whole, num, den)`.

The space is large: 220–1066 distinct problems per level with the
default denominators.

### Layout component

```typst
fraction-addition-problem((1, 2, 1, 3, 0, 5, 6), opts: (operator: [#sym.plus]))
fraction-subtraction-problem((5, 6, 1, 3, 0, 1, 2), mode: "worked",
  opts: (operator: [#sym.minus], subtract: true))
```

Built on `equation-rows`. The component derives the steps (rewrite,
combine, simplify) from the operands and asserts the generator's answer.
Cells reserve three rows, or two when `relation=same` (no rewrite step);
unused rows are hidden and carry no `=`. A worked example shows every
step; the answer key shows only the answer, next to the problem. `+`
and `−` are the same in every locale.

## Fractions, Decimals and Percents

Kind `fraction-decimal-percent`. One number written three ways, one
form given and two to fill in:

```
3                            ___ = ___ = 12.5%
─ = ____ = ____ %
4
```

### Parameters

- `denominators: list[u32]` — allowed denominators. Each must divide
  1000 (2, 4, 5, 8, 10, 20, 25, 40, 50, 100) so the decimal ends within
  three places. Default `2,4,5,10,20,25,50`.
- `improper: bool` — add values between 1 and 2, written as mixed
  numbers, for denominators up to 10. Default false.
- `given: any | fraction | decimal | percent` — which form is printed.
  `any` gives each form on a third of the page. Default `any`.

Levels: tenths and hundredths (`10,100`); halves, quarters and fifths
(`2,4,5,10,20,25,50`); eighths and fortieths plus values above 1.

### Problem generation

1. Enumerate every fraction `n/d` in lowest terms with `d ∈ denominators`
   and `n < d` (or `n < 2d` for small `d` when `improper`).
2. Shuffle and take `num_problems`; pad via `pad_with_duplicates` if the
   pool is smaller.
3. Assign the given form (fixed, or cycled 0/1/2 and shuffled for `any`).

Each problem is `(num, den, given, dec, dec_places, pct, pct_places)`:
decimal and percent are scaled integers (`0.125` = 125, 3 places), so
typst never formats a float. The component asserts the three agree.

### Layout component

```typst
fraction-conversion-problem((3, 4, 0, 75, 2, 75, 0))                    // 3/4 given
fraction-conversion-problem((1, 8, 2, 125, 3, 125, 1), mode: "worked",  // 12.5% given
  opts: (decimal-sep: ",", percent-suffix: "\u{a0}%"))
```

One row of three fixed-width slots, so the `=` signs line up down a
column; two cells across the page (8.9 cm each), five rows by default
so there is room to work. Fractions are
display-size to match the decimals. Answer lines stay under the two
non-given forms in every mode, so a worked example still shows which
was given. Locale: decimal separator, and Norwegian puts a no-break
space before `%` (`LocaleStrings::percent_suffix`).

## Percent of a Number

Kind `percent-of`: `20% of 350 = ___` (`20 % av 350` in Norwegian),
with a whole-number answer, or up to two decimals with `decimals`.

### Parameters

- `percents: list[range]` — percents to use (1–100), values or ranges
  (`10,50`, `1-99`). Default `10,20,25,50,75`.
- `max_base: u32` — largest base number (10–1000). Default 400.
- `decimals: bool` — allow answers with up to two decimal places, so any
  percent pairs with any base (`37% of 48 = 17.76`). Default false.

Levels: 10% and 50% (bases to 200); 10/20/25/50/75% (to 400); any
percent `1-99` of a two-digit number, with `decimals`.

Without `decimals`, whole-number answers decide the bases: `base` must
be a multiple of `100 / gcd(percent, 100)` — 25 for 36%, 100 for 37%.
Odd percents then only get bases of 100, 200, … and the multiplication
disappears, which is why level 3 allows decimal answers.

### Problem generation

1. Enumerate every `(percent, base)` with `10 ≤ base ≤ max_base` (and,
   without `decimals`, `percent × base` a multiple of 100).
2. Shuffle each percent's bases and the order of the percents, then deal
   round-robin, so a percent with many valid bases (50%) doesn't crowd
   out one with few (35%), and a long list (`1-99`) is sampled across
   its whole range. Shuffle the page; pad if the pool is smaller.

### Layout component

```typst
percent-of-problem((25, 840, 210, 0))                     // blank
percent-of-problem((37, 48, 1776, 2), mode: "worked",     // 17,76
  opts: (percent-suffix: "\u{a0}%", of: "av", decimal-sep: ","))
```

One line over room for the working: the base times the percent as a
decimal (37% → 0.37, 50% → 0.5) as a column multiplication — the
shared `vertical-stack` layout with `decimal-places` and
`decimal-width: 0.5`, scaled to the line's text size, with
`answer-space: 0em`. Multiply as whole numbers (partial products), then
place the point in the product. The half-width point gets a spacer at
the same position in every row, so digit columns line up through it. A worked
example prints it; blank cells reserve the space the widest working
(999 × 0.99) takes, so the room matches what solving needs. 2 columns
of 3. The expression is right-aligned in a box as wide as the widest
allowed (`100% of 1000`), so the `=` and answer lines line up down a
column. The multiply sign follows the locale (`·` in Norwegian). Locale: the percent sign
(`LocaleStrings::percent_suffix`) and the word "of" / "av"
(`percent_of`), and the decimal separator. The answer is a scaled
integer plus its decimal places, like the conversion sheet.

## Algebra: Two-Step

Solve a two-step linear equation of the form `ax + b = c` for `x`. Teaches
the isolate-variable procedure: subtract the constant from both sides, then
divide by the coefficient.

```
(4 × x) + 5 = 21          5 + (6 × x) = 29
    (4 × x) = ___             (6 × x) = ___
          x = ___                   x = ___
```

Three-row step-by-step layout with vertically aligned `=` signs. Row 1 is
the equation as given; rows 2 and 3 are the student's work. The variable
`x` is rendered in STIX Two Text italic — classical serif LaTeX-style
variable — so it's visually distinct from the sans-serif digits and
instantly readable as a variable rather than a letter.

Explicit multiplication is grouped in parentheses `(4 × x)` to emphasize
that the coefficient and variable form a single quantity. Implicit form
(`4x`) drops both the operator and the parens.

### Parameters

- `a_range: range` — coefficient range (default: `2-10`). Covers the
  times-table facts the student already knows.
- `b_range: range` — constant range (default: `1-30`).
- `x_range: range` — allowed answer range (default: `0-20`). `x = 0` and
  `x = 1` are deliberately included — the student should understand that
  `5x + 10 = 10` means `x = 0`.
- `implicit: bool` — if true, render coefficient–variable as `4x`
  (juxtaposition, no parens). If false (default), render with explicit
  operator inside parens: `(4 · x)` (Norway) or `(4 × x)` (US).
- `mix_forms: bool` — if true, randomly vary the equation form between
  `ax + b = c` and `b + ax = c`. Rows 2/3 stay canonical (`ax = ...`,
  `x = ...`) and the `=` signs still align. Default: `true`.
- `solve_first: bool` — render the first problem filled in as a worked
  example showing the intermediate `ax = c - b` and final `x = answer`.
  Default: `false`. Same convention as fraction multiplication.

### Layout

- Three-row grid per problem, `=` column shared across all rows.
- Right-align row 1 so the `=` sits in a consistent column; rows 2 and 3
  indent to keep `ax =` and `x =` in the canonical positions.
- Fixed-width slot reserved to the right of `=` on each row so solved and
  unsolved problems occupy the same bounding box and the worksheet grid
  stays aligned.
- 2 columns on the page — the equations are wide (especially with
  parens), and three-row problems need vertical breathing room.

### Constraints

- Whole-integer answer only. `c - b` must be divisible by `a`.
- `c = a*x + b` is a derived value; not directly configurable.
- `a ≥ 2` (coefficient of 1 collapses to a one-step problem).
- `x ≥ 0` (no negatives at 5th-grade level).

### Equation forms

Three forms mix when `mix_forms` is on:

| Form | Example | Work row 1 intermediate |
|---|---|---|
| Canonical plus   | `(4 · x) + 5 = 21`  | `4 · x = c - b` |
| Const-first plus | `5 + (4 · x) = 21`  | `4 · x = c - b` |
| Canonical minus  | `(4 · x) - 3 = 17`  | `4 · x = c + b` |

The canonical-minus form is only emitted for triples where `a · x ≥ b`,
so `c` stays non-negative. The RHS-flipped form (`21 = 4x + 5`) is
deferred — it complicates equals-column alignment with canonical work
rows.

### Locale

Unlike the drills and fraction multiplication, algebra always uses `·`
regardless of locale. Reason: `×` looks too much like the variable `x`
once variables are introduced. This matches the US pre-algebra convention
(elementary `×` → pre-algebra `·` → algebra implicit). `--symbol` still
overrides.

### Problem generation

1. Enumerate all valid `(a, b, x)` triples in their ranges.
2. Compute `c = a*x + b`.
3. Randomly assign a form (canonical vs. const-first) if `mix_forms` is on.
4. Shuffle; take `num_problems`.
5. Deduplicate so the same `(a, b, x, form)` never repeats.

### Layout component

The problem renders as a 3-row grid:

```typst
algebra-two-step-problem((4, 5, 4, 21, 0), opts: (operator: [#sym.dot.op]))
```

`data` is `(a, b, x, c, form)`; `form: 0` is canonical, `1` is
const-first, `2` is canonical-minus (see the generator for the full
mapping). Operator is only used when `implicit: false`.

The component owns the form-to-row-1 rendering; rows 2 and 3 are always
`ax = ...` and `x = ...` regardless of form.

## Algebra: Squares and Square Roots

Solve `x² ± b = c` and `√x ± b = c` for `x`. Practices squaring and
taking square roots side-by-side — the inverse pair is taught
together in the curriculum, so the worksheet mixes both families on
one page.

```
x² + 5 = 21          √x + 4 = 9
   x² = ___             √x = ___
    x = ___              x = ___
```

Same three-row step-by-step layout as algebra-two-step. Row 1 is
the equation as given; rows 2 and 3 are the student's work. The
variable `x` renders in STIX Two Text italic; `x²` uses Fira Math
superscript and `√x` uses Fira Math's `sqrt` glyph.

### Parameters

- `b_range: range` — constant range (default `1-30`). Same shape as
  two-step's `b_range` so the algebra worksheets feel uniform.
- `squares: bool` — include `x² ± b = c` problems (default `true`).
- `roots: bool` — include `√x ± b = c` problems (default `true`).
  At least one of `squares` / `roots` must be enabled (the server
  rejects "neither" with a readable error).
- `solve_first: bool` — render the first problem filled in as a worked
  example showing the intermediate `x² = ...` (or `√x = ...`) and the
  final `x = answer`.

### Constraints

- The "inner" integer (`x` for squares, `√x` for roots) is pinned to
  `0..=10` — covers the curriculum target (squares 0² – 10² and the
  matching roots) by heart. Not configurable from the UI.
- Whole-integer answer only. `c − b` must be a perfect square (squares)
  or `c − b` must be in `0..=10` (roots).
- Only the positive root is shown. `x² = 4` has two real solutions
  (`±2`) but the answer key shows `x = 2`; matches the 5th-grade
  convention also used by algebra-two-step (`x ≥ 0`).
- All form variants (canonical, const-first, canonical-minus) always
  mix within whichever family is enabled — by the time a student
  reaches squares-and-roots they've already met form variation in
  algebra-two-step.

### Equation forms

Six forms total. Within each enabled family the canonical-minus
variant is only emitted when the inner-LHS ≥ `b`, so `c` stays
non-negative.

| Form | Family | Example | Work row 1 intermediate | Answer |
|---|---|---|---|---|
| 0 | square | `x² + 5 = 21`  | `x² = c − b` | `x = inner` |
| 1 | square | `5 + x² = 21`  | `x² = c − b` | `x = inner` |
| 2 | square | `x² − 5 = 11`  | `x² = c + b` | `x = inner` |
| 3 | root   | `√x + 5 = 9`   | `√x = c − b` | `x = inner²` |
| 4 | root   | `5 + √x = 9`   | `√x = c − b` | `x = inner²` |
| 5 | root   | `√x − 3 = 4`   | `√x = c + b` | `x = inner²` |

### Locale

Always uses `·` regardless of locale (none is rendered in the basic
form, but the same rule applies if a future variant introduces a
coefficient — never `×` once a variable is on the page).

### Problem generation

1. Enumerate `(inner, b)` pairs for `inner ∈ 0..=10` and `b` in `b_range`.
2. For each pair and each enabled family, pick a random form (canonical
   plus / const-first / canonical-minus). The minus form joins the
   pool only when the inner-LHS ≥ `b`.
3. Compute `c` from the chosen form.
4. Shuffle; take `num_problems`.

### Layout component

```typst
algebra-square-root-problem((0, 5, 4, 4, 21), opts: (variable: "x"))
```

`data` is `(form, b, inner, answer, c)`. The component picks the
square-vs-root rendering off `form` (forms 0–2 are square, 3–5 are
root) and the per-form LHS layout off the same field — callers don't
need to flag families separately.

## Powers

Kind `powers`: evaluate `bᵉ` by writing it out as repeated
multiplication, then multiplying.

```
3⁴ = 3 × 3 × 3 × 3
   = 81
```

`b⁰` and `b¹` have nothing to write out, so they solve on one row
(`5⁰ = 1`, `5¹ = 5`). `0⁰` is 1 in the answer key. The multiply sign
follows the locale (`×` US, `·` Norway); `--symbol` overrides it.

### Parameters

- `base: DigitRange` — base range, 0-12 (`2` for one base). Default `1-4`.
- `exponent: DigitRange` — exponent range, 0-10. Default `1-4`.

Pairs whose answer passes 999 999 are left out, so e.g. `base=0-12,
exponent=0-10` drops `10⁶` but keeps `3¹⁰`. A range with no pair left
is a 400.

Levels: writing powers out (`1-4` × `1-4`, answers up to 256); zero
exponents (`0-8` × `0-5`, up to `8⁵ = 32768`).

### Problem generation

1. Every `(base, exponent)` pair in the ranges with an answer in bounds.
2. Shuffle; take `num_problems`.
3. If the ranges allow it, make sure the sheet has one `b⁰` with
   `b > 0` and one `1ʸ` with `y ≥ 2`, swapping out a drawn problem
   that is neither.
4. Pad with duplicates if the pool is short.
5. Move an ordinary power (base and exponent both ≥ 2) to the front,
   so a worked first problem shows a real multiplication. If none was
   drawn (a very short sheet), one from the rest of the pool replaces
   a drawn problem first, keeping the x⁰ and 1ʸ guarantees.

The default sheet is 12 problems: 3 columns × 4 at level 1, 2 × 6 at
level 2. A narrower range gets fewer — never more than a page holds,
or than the ranges have distinct problems in whole rows (`base=2,
exponent=0-10` has 11, one column, so 7 on the page).

### Layout component

```typst
powers-problem((3, 4, 81), opts: (widest: (4, 4), widest-power: (4, 4)))  // blank
powers-problem((3, 4, 81), mode: "worked", opts: (operator: [#sym.dot.op]))
```

`data` is `(base, exponent, answer)`. Two rows with the `=` signs in one
column, like the algebra sheets; a blank cell prints `bᵉ =` and keeps
the room below; the answer key puts the answer on the first row. Fira
Math throughout, the exponent in math mode at the font's 72% script
size, at the 18pt horizontal problem size. Column widths come from
measuring the widest pairs the ranges allow (`powers::widest`, passed as
`widest-power` and `widest`), so every cell on a sheet lays out the
same; `powers::cell_size_cm` computes the same width from measured glyph
widths (`powers-*` in `cell-sizes.toml`).

## Binary to Decimal

Kind `binary-to-decimal`: convert a binary number to decimal on a
printed scaffold, one row per place: the digit times its power of 2,
the value, then the sum. Spec: `worksheet-specs/binary/binary-to-decimal.md`.

```
  1 0 1 1
  | | | └── 1 × 2⁰ = 1
  | | └──── 1 × 2¹ = 2
  | └────── 0 × 2² = 0
+ └──────── 1 × 2³ = 8
  ────────────────────
                    11
```

A blank problem prints the scaffold with blanks for each digit, each
value and the sum; the answer key prints `1011 = 11` in a box the size
of the problem. The multiply sign follows the locale (`×` US, `·`
Norway).

### Parameters

- `bits: u32` — places in each number, 2-8. Default 4.
- `place_values: bool` — print each place's value (8 4 2 1) in boxes
  under the number. Default false.
- `plain: bool` — blank problems print only the number, `=` and the
  room, no scaffold; worked problems and the answer key are unchanged.
  Default false (the configurator shows it inverted, as "Print the
  scaffold", on).

Levels: 4 digits (`bits=4`); 8 digits (`bits=8`). The configurator also
shows the scaffold and place-value toggles.

### Problem generation

1. Every number with `bits` places except 0: 1 to 2ᵇⁱᵗˢ − 1, always
   written with all places (`0101`).
2. Shuffle; take `num_problems`; pad with duplicates if the pool is
   short (4 places have 15 numbers).
3. The first problem is a number with at least two 1s and a 0, chosen
   from the whole pool before it's cut to size, so a worked first
   problem shows a sum and a place that adds nothing. 2 places have no
   such number (01, 10, 11); then the first problem is whatever was
   drawn.

Default sheet: a page at the default columns, at most 12 — 8 at 4
places (2 × 4; 6 with place values), 4 at 8 places (2 × 2).

### Layout component

```typst
binary-to-decimal-problem((11,), opts: (bits: 4))                  // blank scaffold
binary-to-decimal-problem((181,), mode: "worked", opts: (bits: 8, place-values: true))
```

`data` is `(value,)`. Text at `problem-text-size-scaffold` (16pt). Each
row's digit sits in a box as wide as the widest digit, so the `×` and
`=` line up even in the thumbnails' handwriting font. The place-value
row keeps the digit spacing, so at 7-8 places its text shrinks to fit
128. Cell sizes are measured per place count
(`binary_to_decimal::cell_size_cm`, `binary-to-decimal-*` in
`cell-sizes.toml`); 8 places comes to 9.0cm, just two columns.

## Angles on a Straight Line

Kind `line-angles`: rays from one point on a straight line split its
180° into angles; all but one are given and the last is marked `x`.
One ray: `x = 180° − a`, one written subtraction. Two rays:
`x = 180° − (a + b)`, add then subtract — the same working as Angles in
a Triangle, which this sheet leads into. The student lays the sums out
in open space beside the figure.

### Parameters

- `rays: u32` — 1 (two angles) or 2 (three angles). Default 1.

Levels: one angle given (one ray); two angles given (two rays). Whole
degrees at both.

### Problem generation

1. Every angle set along the line (counter-clockwise from its right
   half, so a set and its mirror image both occur): each angle at
   least 25° (`MIN_ANGLE`), the middle of three at least 30°
   (`MIN_MIDDLE_ANGLE`), none 90°, summing to 180. Narrower angles push
   their label out of the figure's box (a narrow middle angle can point
   straight up); 90° is its own idea (the square mark), and on one ray
   `180 − 90` gives the answer away.
2. Shuffle; take `num_problems`; pad with duplicates if needed.
3. Per problem: which angle is `x`, and whether the rays point down
   (25%).

### Layout component

```typst
geometry-line-angles-problem((35, 145, 1, 0))                       // level 1, blank
geometry-line-angles-problem((35, 45, 100, 1, 0), mode: "worked")  // level 2
```

`data` is `(..angles, unknown, flip)`. The row is the triangle sheet's
(`geometry/_angle-row.typ`: figure left, open space for the hidden
worked sums, `x = ____°` bottom-right, 5 per page). The figure
(`line-figure`) keeps the line level; each angle gets an arc —
alternating between two radii so neighbouring arcs read as separate
angles, the narrowest angle on the larger one — and a label inside it
along the bisector, pushed out for a narrow angle with the rays long
enough to keep it inside the wedge. The line runs past everything
drawn. The figure asserts it fits its box; the drawing lab
(`crates/core/examples/triangle_lab.rs`) renders every candidate set
to check it.

## Angles in a Triangle

Kind `triangle-angles`: a triangle with two angles given and the third
marked `x`; the student finds it. The method is "add the two angles you
know, then subtract the sum from 180°" — two written sums (vertical
stacks), laid out by the student in open space beside the figure.

### Parameters

- `step: u32` — every angle is a multiple of this: 1, 5 or 10.
  Default 5.
- `right: bool` — one angle is always a given 90°, shown with both its
  square mark and a `90°` label, and the unknown is one of the acute
  angles. Without it, a right angle (when one comes up) shows only the
  square, and the unknown can be the right angle. Default false.

Levels: right triangles, multiples of 5; any triangle, multiples of 5;
any triangle, whole degrees.

### Problem generation

1. Enumerate every distinct angle set `a ≤ b ≤ c` summing to 180, each
   a multiple of `step`, between 15° and 140° (`MIN_ANGLE`,
   `MAX_ANGLE`: narrower corners leave no room for the arc and label,
   wider ones flatten the triangle to a sliver). With `right`: the sets
   `{a, 90 − a, 90}`.
2. Shuffle; take `num_problems`; pad with duplicates if the pool is
   smaller (level 1 has seven sets).
3. Per problem: shuffle the vertex order, pick the unknown (never the
   90° with `right`), the base side (never opposite the smallest angle:
   a tall, thin triangle shrinks to fit the wide cell) and whether the
   apex points down (25%).

### Layout component

```typst
geometry-triangle-angles-problem((90, 35, 55, 1, 2, 0))                 // blank
geometry-triangle-angles-problem((115, 40, 25, 2, 0, 0), mode: "worked")
```

`data` is `(a, b, c, unknown, apex, flip)`. One full-width row: the
figure on the left, open space for the two written sums in the middle,
and `x = ____°` pinned bottom-right; hairline separators between rows,
5 per page. The sums are rendered hidden in blank mode, so the open
space is exactly the worked footprint; worked mode paints them; the
answer key fills only the answer line (the figure keeps `x`). The
`height` opt fills the row the grid laid out so the answer line sits at
the bottom of every cell on either paper.

The figure (`triangle-figure`) is drawn with native typst primitives.
Geometry is in `geometry/_triangle-layout.typ`: vertices placed on a
unit circle (the arc opposite each vertex spans twice its angle),
rotated so the base is horizontal, scaled uniformly so figure + labels
fill the box. Labels go inside the angle unless it is too narrow or two
labels would collide, then outside; placement is sized from the
answer's degree text so the blank sheet and the answer key match. A
given right angle gets a square mark; the unknown never does. See
SPEC.md → Drawn figures, and `crates/core/examples/triangle_lab.rs` for
the options gallery and benchmarks.
