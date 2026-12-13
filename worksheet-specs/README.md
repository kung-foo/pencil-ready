# Worksheet specs

One markdown spec per worksheet kind. A new kind starts here: the spec
is written and agreed before any code, then the kind is built from it
(the checklist in CLAUDE.md → "When adding a worksheet type"). Specs
for kinds already on the site were written after the fact and describe
what the code does.

Folders follow the site's sections (`WORKSHEET_SECTIONS` in
`frontend/astro/src/lib/worksheet-info.ts`): `arithmetic/`, `drills/`,
`long-form/`, `factors/`, `fractions/`, `decimals/`, `percent/`,
`statistics/`, `geometry/`, `pre-algebra/`, plus `other/` (powers).
Each file is named after its kind (`fraction-add.md` for `fraction-add`).

## Format

Loose on purpose; every section is optional except TODO.

* `# Title`
* `## Goals`: what the student learns
* `## Dependencies`: what they need first (topics or other sheets)
* `## Example`: one problem, blank and solved, sketched as text. For
  drawn figures, describe the figure in words; don't draw ASCII
  geometry. Settle anything layout-sensitive (sizes, what fits a page)
  with a real-size typst mock, not a sketch
* `## Levels`: one line per level: label, what it means, an example
* `## Options`: knobs that aren't levels, with defaults
* `## Notes`: generation rules and constraints, decisions made
* `## Open questions`: only while something is undecided
* `## TODO`: always last, always present (`* Nothing yet` if empty)

No metadata (kind, status), no Norwegian or other i18n section, no
mapping to code files. Translations and wiring are implementation work.

## TODO tags

Every TODO bullet starts with a tag:

* `[bug]`: wrong behaviour or a failure a user can hit. Fix it.
* `[docs]`: a stale comment, a wrong WORKSHEETS.md entry, wrong copy.
  Fix it.
* `[planned]`: decided with Jonathan; ready to build.
* `[idea]`: a possible change. Ask before building: new levels, new
  controls and new problem types are product decisions, and some
  break existing `?level=N` links.

When a TODO is done, delete the bullet (and update Notes if the
behaviour changed). When building a kind changes what it does, update
its spec in the same change.

## Cross-cutting TODOs

Items that span several specs. Each affected spec has its own bullet
too; this is where the shared fix and the overall picture live.

* [bug] **Sheets with no problems.** When a generator finds nothing,
  the typst template fails with "unexpected comma" (returned as a 400
  carrying the raw typst error), or, for algebra-one-step, renders a
  blank page with a 200. Seen in: subtract (force with 1,1; ripple with
  a 1-2 digit top), fraction-mult (e.g. `denominators=12&unit_only=true&max_whole=11`),
  decimal-multiply (`multiplier_min=0&multiplier_max=0`),
  algebra-one-step (subtract only, every b > every x). One fix covers
  all: in `Document::from_params` (`crates/core/src/lib.rs`), bail with
  a readable message when the generator returns no problems. Do this
  before the subtract and algebra-one-step Custom rows.
* [bug] **Generators that don't pad.** CLAUDE.md says narrow
  constraint spaces fill the page with `pad_with_duplicates`;
  fraction-mult, algebra-two-step and algebra-square-root don't, so
  narrow settings give short sheets.
* [bug] **decimal-multiply overflow.** The product is a `u32`; total
  digits (top digits + places + multiplier digits + places) of 10 or
  more overflow: a panic in debug builds
  (`--digits 5 --decimal-places 4 --multiplier-max 99 --bottom-decimal-places 4`),
  likely a silently wrong answer in release. Validate the total.
* [bug] **Level examples that can't occur.** Label examples must be
  problems the level can actually print: algebra-two-step (`4x + 7`
  vs the printed `(4 · x) + 7`), decimal-multiply level 3
  (`2.5 × 0.3`), percent-of level 1 (`10% of 240`, bases stop at 200).
  Fix in `frontend/astro/src/i18n/ui/en.ts` and `nb.ts`; check all
  examples when touching levels.
* [docs] **WORKSHEETS.md gaps.** No sections for decimal-add,
  decimal-subtract, decimal-multiply, mean, algebra-one-step,
  order-of-ops, fraction-equiv. The Constraints section is stale (says
  16 problems max and lists a `pages` param; the code allows 100, 200
  for drills, and derives pages). Wrong defaults are listed per spec.

### Custom level row: which kinds

The Custom row (SPEC.md → Concept levels → Custom; `CUSTOM_PARAMS` in
`frontend/astro/src/lib/levels.ts`) puts a kind's raw controls beside
its presets. Powers has it. Assessed for the rest (December 2026):

* [idea] **Strong case** (levels reach a small part of the settings;
  teachers target specific ones): add (digits, addends, carry),
  subtract (digits, borrow incl. no-across-zero), long-divide (digits
  2-4, remainder toggle), algebra-one-step (the four form switches,
  ranges), percent-of (chosen percents, largest base, decimals).
* [idea] **Later:** fraction-add and fraction-subtract (denominator
  set, under the common-denominator cap of 36), decimal-add and
  decimal-subtract (3-4 places; default columns must shrink for wide
  numbers first).
* **Toggle beside the levels instead:** fraction-decimal-percent's
  `given`, algebra-two-step's `variable` and `implicit`. They're
  display choices, not a different sheet.
* **Not needed:** line-angles (levels cover every setting),
  order-of-ops (the one uncovered combination, three operations with
  parentheses, ignores `operations` and equals level 3),
  triangle-angles, factor-pairs, gcf, prime-factors (one real axis, and
  the levels cover it), mean (most raw combinations fail the column
  check or switch layout), decimal-multiply (the levels exist to avoid
  invalid combinations; the overflow above makes raw controls unsafe).
* **No levels at all:** multiply, simple-divide, mult-drill,
  div-drill, fraction-mult, fraction-simplify, fraction-equiv,
  algebra-square-root already show raw controls (fraction-equiv shows
  none). For them the question is whether to add levels, not Custom.

Controls on a Custom row must keep every combination renderable (clamp
or disable) rather than let the preview hit an error.
