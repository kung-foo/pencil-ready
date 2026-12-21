# Pencil Ready

Free printable math worksheets. Deployed at [pencilready.com](https://pencilready.com).

## Repo layout

```
crates/
├── core     pencil-ready-core       — worksheet generators + typst template
├── cli      pencil-ready-cli        — `pencil-ready` CLI binary
├── server   pencil-ready-server     — axum HTTP server, OpenAPI/Swagger UI
└── stories  pencil-ready-stories    — visual-regression harness
lib/                                 — typst component library (imported from generated .typ)
fonts/                               — Roboto Slab, Fira Code, Fira Math, STIX Two Text, Crimson Text, Noto Color Emoji
assets/                              — rainbow-heart.svg and other typst-inlined images
frontend/astro/                      — Astro site (static per-route HTML + one React island per worksheet page)
stories/                             — typst story snippets + baselines under stories/baseline/
Dockerfile, fly.toml, Makefile       — deployment + dev
SPEC.md, WORKSHEETS.md               — architecture + worksheet type reference
worksheet-specs/                     — one spec per worksheet kind + TODOs (see its README.md)
pencilready-logo-spec.md             — brand mark / pencil underline spec
```

## Running

| What | Command |
|---|---|
| Unit tests | `cargo test --workspace --lib` |
| CLI sample | `cargo run --bin pencil-ready -- multiply --digits 3,2 --seed 42 --output out` |
| Prod-shaped local run (Astro + release server on :8080) | `make serve` |
| Visual-regression check | `make stories-check` |
| Frontend dev server (pair with `cargo run --bin pencil-ready-server` for API) | `cd frontend/astro && pnpm dev` |
| Deploy | `flyctl deploy --remote-only` |

## Conventions

- Kebab-case for typst identifiers (typst convention).
- `em` for layout values inside problem components; `pt` only for
  stroke widths and the `problem-text-size` constants themselves.
  Never `cm` inside a component. (See SPEC.md → Layout rules.)
- A new worksheet type starts as a spec in `worksheet-specs/`, agreed
  before any code (format and TODO tags in `worksheet-specs/README.md`).
  Update a kind's spec when its behaviour changes; per-kind follow-ups
  live in each spec's `## TODO`, tagged `[bug]` / `[docs]` / `[planned]`
  / `[idea]`. Ask before building an `[idea]`.
- When adding a worksheet type: generator in `crates/core/src/<name>.rs`,
  variant in `WorksheetType`, stories under `stories/<name>-*.typ`,
  help content in `frontend/astro/src/content/worksheets/<bcp47>/<kind>.md`
  (every locale; the English file also needs `published:` with the ship
  date, its Pinterest feed date — SPEC.md → Pinterest feed), Norwegian title + instructions in `crates/core/src/meta.rs`,
  catalog entry in `WORKSHEET_KINDS` in `frontend/astro/src/lib/api.ts`,
  server handler + params struct in `crates/server/src/main.rs`,
  link-preview cards and Pinterest pins via `make og-images KINDS=<kind>`
  (committed; the build fails without them — SPEC.md → Link-preview
  cards).
- Dedup logic in generators uses `pad_with_duplicates` (in
  `pencil-ready-core`'s `lib.rs`) so narrow constraint spaces still
  fill a page — don't re-introduce "bail on < N unique" guards.
- Scratch renders (mock PNGs, test sheets, typst experiments) go in
  `output/scratch/` (gitignored), never `/tmp` or a session scratchpad,
  so they can be opened from the editor. Give the user paths there.
- **Never run `make stories-approve` yourself.** Visual-regression
  baselines are reviewed by a human. When `make stories-check` fails,
  surface the diff (path printed in the failure line) and let the
  user decide whether to approve.
- Generators draw only from `crate::rng` (never `rand`) so seeded
  worksheets stay stable across dependency bumps. Don't change
  `rng.rs` output.
- Frontend is single-framework (Astro). Don't reintroduce a React SPA
  under `frontend/react/` — the Astro site with React islands covers
  both SEO and interactivity.
- PDF metadata (`#set document(...)`) is emitted by
  `crates/core/src/template.rs`. Keep the keyword list tight; noise
  here leaks into filename-indexed searches.
- Brand palette lives at `--color-pencil-no-2` in
  `frontend/astro/src/styles/index.css`. For new accents, add new
  `--color-*` entries to `@theme inline` rather than inlining hex
  values.
- Rust version is pinned in two files that must be bumped together:
  `rust-toolchain.toml` and the Dockerfile builder tag. Changing one
  alone silently reintroduces dev/prod compiler drift.
- Dependency bumps go through the cooldown policies — `make
  deps-refresh` for cargo, `minimumReleaseAge` in
  `frontend/astro/pnpm-workspace.yaml` for pnpm — so a compromised
  release has two weeks to be caught before it reaches a lockfile.
  Two known `cargo-cooldown` failure modes, both seen in practice:
  it can hang indefinitely (kill it and walk versions back by hand
  against crates.io publish dates), and on flaky metadata fetches it
  silently resolves crates to their *minimum* satisfying version
  instead of the newest compliant one. Always diff the regenerated
  `Cargo.lock` for downgrades before committing.
- The Umami proxy's `payload.ip` injection is load-bearing, not
  redundant with `X-Forwarded-For` — see SPEC.md → Analytics before
  simplifying `handle_umami_send`.
- Root-only locale redirect is deliberate; don't extend it to other
  paths or to `Accept-Language`. (SPEC.md → Language.)
- Adding a language: entry in `frontend/astro/src/i18n/locales.ts`
  (`astro.config.mjs` derives from it; `LOCALE_PREFIXES` in the server
  is the one hand-kept copy),
  a `src/i18n/ui/<bcp47>.ts` dictionary, `content/worksheets/<bcp47>/`,
  and — for worksheet copy — a `LocaleStrings` table plus titles and
  instructions in `crates/core`, plus the language name in the
  "What's inside" sentence of every `components/about/About*.astro`.
  Then `make og-images` for the new locale's link-preview cards and pins.
  "Pencil Ready" and the motto stay English.
