# TODO

- **Problem box width**: currently computed as
  `max(2.2, digits * 0.55 + 0.6)` cm in `template.rs` — magic numbers
  hand-tuned for the original Cascadia Code at 22pt. Per-cell
  components use `em` correctly; the worksheet-level formula still
  hard-codes `cm`. Worth deriving from measured font metrics the
  next time we touch the template.
- **Per-page `lastmod` for sitemap + IndexNow**: the sitemap currently
  emits no `lastmod` (a build-time stamp on every URL gets ignored by
  Google). Derive a real per-route date from the files that feed each
  page, using `git log -1 --format=%cI`. For example, take the content
  `.md` for that locale/kind and the page component, and use the
  newest of those. `.git` isn't in the Docker build context, so
  generate a route→date JSON before the build (Makefile/deploy step)
  and read it in `serialize()`. On deploy, diff that JSON against the
  previous one and POST the changed URLs to IndexNow (Bing/Yandex;
  Google ignores it).
- More worksheet types: decimal arithmetic, order of operations,
  negative numbers, area/perimeter, unit conversion.
- `pnpm format` (prettier over `src/**/*.json`) reformats the generated
  `frontend/astro/src/data/openapi.json`, which then fails the server's
  `openapi_snapshot` test. Add it to `frontend/astro/.prettierignore`.
- `crates/core/generated/cell-sizes.toml` is stale: regenerating it with
  `cargo run --release --example measure_cells -p pencil-ready-core`
  changes several fraction entries. Regenerate, review the diff, and
  check `cell_size_cm` still matches.
- Per-sheet follow-ups live in the `## TODO` section of each spec in
  `worksheet-specs/`; cross-cutting ones in `worksheet-specs/README.md`.
