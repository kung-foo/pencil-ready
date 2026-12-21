// Shape-for-shape mirror of the pencil-ready-server API. Keep in sync with
// /openapi.json — which is now the source of truth for param names.
//
// Enums are declared as `const` arrays of string literals and the TypeScript
// types are derived via `(typeof X)[number]`, so each enum lives in exactly
// one place and can be iterated for select-option rendering.
//
// Some kinds use the concept-level system (`lib/levels.ts`) instead of
// exposing raw params: the configurator emits `?level=...` to the
// browser URL, and `worksheetUrl()` expands it back to the raw params
// the server expects.

import { CUSTOM_LEVEL, defaultLevel, levelParams } from "./levels";
import { localeDef, localizePath, type Locale } from "@/i18n/locales";
import { DEFAULT_PAPER, type Paper } from "./paper";

export const FORMATS = ["pdf", "png", "svg"] as const;
export type Format = (typeof FORMATS)[number];

/** Division layout (`DivisionStyle` in crates/core): `4)852` bracket, or
 * `852 : 4 = 213` on one line with the working below. */
export const DIVISION_STYLES = ["bracket", "equation"] as const;
export type DivisionStyle = (typeof DIVISION_STYLES)[number];

/** Kinds whose layout the division style changes. */
export const DIVISION_STYLE_KINDS: readonly WorksheetKind[] = [
    "long-divide",
    "simple-divide",
    "mean",
];

export const WORKSHEET_KINDS = [
    "add",
    "subtract",
    "multiply",
    "simple-divide",
    "long-divide",
    "mult-drill",
    "div-drill",
    "fraction-mult",
    "fraction-simplify",
    "fraction-equiv",
    "fraction-add",
    "fraction-subtract",
    "fraction-decimal-percent",
    "percent-of",
    "gcf",
    "factor-pairs",
    "prime-factors",
    "algebra-one-step",
    "algebra-two-step",
    "algebra-square-root",
    "decimal-add",
    "decimal-subtract",
    "decimal-multiply",
    "order-of-ops",
    "powers",
    "binary-to-decimal",
    "mean",
    "line-angles",
    "triangle-angles",
] as const;
export type WorksheetKind = (typeof WORKSHEET_KINDS)[number];

export type SharedConfig = {
    format: Format;
    seed?: number;
    solve_first?: boolean;
    /** Grid in the answer area. Only drawn where `supportsGrid` holds;
     * the server ignores it elsewhere. */
    grid?: boolean;
    /** Append an answer-key page showing just the final answers. PDF only. */
    include_answers?: boolean;
    problems?: number;
    cols?: number;
    /** Render a bottom-right QR code that links back to the configurator
     * page. Off by default; enable per-page by adding `?qr=1` (or
     * `?qr=true`) to the route URL. The API gates rendering on a
     * validated `share_url`, so the QR only appears when both this
     * toggle is on AND the page URL is on an allowed origin. */
    qr?: boolean;
    /** Division layout picked in the configurator. Absent means the
     * page locale's default (see `effectiveDivisionStyle`); only
     * meaningful for `DIVISION_STYLE_KINDS`. */
    division?: DivisionStyle;
};

// Per-kind config (only the distinguishing params; rest fall back to API defaults).
export type KindConfig =
    | {
          kind: "add";
          /** Concept-level preset id (see `lib/levels.ts`). */
          level?: string;
      }
    | {
          kind: "subtract";
          /** Concept-level preset id (see `lib/levels.ts`). */
          level?: string;
      }
    | { kind: "multiply"; digits?: string }
    | { kind: "simple-divide"; max_quotient?: number }
    | {
          kind: "long-divide";
          /** Concept-level preset id (see `lib/levels.ts`). */
          level?: string;
      }
    | {
          kind: "mult-drill";
          multiplicand?: string;
          multiplier?: string;
          count?: number;
      }
    | {
          kind: "div-drill";
          divisor?: string;
          max_quotient?: string;
          count?: number;
      }
    | {
          kind: "fraction-mult";
          denominators?: string;
          min_whole?: number;
          max_whole?: number;
          unit_only?: boolean;
      }
    | {
          kind: "fraction-simplify";
          denominators?: string;
          max_numerator?: number;
          proper_only?: boolean;
          include_whole?: boolean;
      }
    | {
          kind: "fraction-equiv";
          denominators?: string;
          scale?: string;
          missing?: "any" | "left-num" | "left-den" | "right-num" | "right-den";
          proper_only?: boolean;
      }
    | {
          kind: "fraction-add";
          /** Concept-level preset id (see `lib/levels.ts`). */
          level?: string;
      }
    | {
          kind: "fraction-subtract";
          /** Concept-level preset id (see `lib/levels.ts`). */
          level?: string;
      }
    | {
          kind: "fraction-decimal-percent";
          /** Concept-level preset id (see `lib/levels.ts`). */
          level?: string;
      }
    | {
          kind: "percent-of";
          /** Concept-level preset id (see `lib/levels.ts`). */
          level?: string;
      }
    | {
          kind: "factor-pairs";
          /** Concept-level preset id (see `lib/levels.ts`). */
          level?: string;
          /** Show only as many pair rows as each number has. A hint,
           * independent of the level. */
          exact_rows?: boolean;
      }
    | {
          kind: "prime-factors";
          /** Concept-level preset id (see `lib/levels.ts`). */
          level?: string;
      }
    | {
          kind: "gcf";
          /** Concept-level preset id (see `lib/levels.ts`). */
          level?: string;
          /** A blank per factor instead of one line per number. Independent
           * of the level: it's a hint (how many factors to find), not a
           * change to which numbers appear. */
          slots?: boolean;
      }
    | {
          kind: "algebra-two-step";
          /** Concept-level preset id (see `lib/levels.ts`). */
          level?: string;
      }
    | {
          kind: "algebra-one-step";
          /** Concept-level preset id (see `lib/levels.ts`). */
          level?: string;
      }
    | {
          kind: "algebra-square-root";
          b_range?: string;
          squares?: boolean;
          roots?: boolean;
      }
    | {
          kind: "decimal-add";
          /** Concept-level preset id (see `lib/levels.ts`). */
          level?: string;
      }
    | {
          kind: "decimal-subtract";
          /** Concept-level preset id (see `lib/levels.ts`). */
          level?: string;
      }
    | {
          kind: "decimal-multiply";
          /** Concept-level preset id (see `lib/levels.ts`). Expanded to
           * raw multiplier/digit params at API-fetch time. */
          level?: string;
      }
    | {
          kind: "order-of-ops";
          /** Concept-level preset id (see `lib/levels.ts`). */
          level?: string;
      }
    | {
          kind: "mean";
          /** Concept-level preset id (see `lib/levels.ts`). */
          level?: string;
          /** Print the pre-filled column-addition stack under each data
           * line. Independent of the level — it controls how much
           * scaffolding is printed, not which numbers appear. */
          scaffold?: boolean;
      }
    | {
          kind: "powers";
          /** Concept-level preset id, or `CUSTOM_LEVEL` (see
           * `lib/levels.ts`). */
          level?: string;
          /** Base range (`0-8`, `2`). Custom level only. */
          base?: string;
          /** Exponent range (`0-5`). Custom level only. */
          exponent?: string;
      }
    | {
          kind: "binary-to-decimal";
          /** Concept-level preset id (see `lib/levels.ts`). */
          level?: string;
          /** Place values (8 4 2 1) under each number. */
          place_values?: boolean;
          /** Blank problems without the scaffold (just the number and
           * room). Inverted in the UI ("Print the scaffold", on by
           * default), because a param is only sent when true. */
          plain?: boolean;
      }
    | {
          kind: "line-angles";
          /** Concept-level preset id (see `lib/levels.ts`). */
          level?: string;
      }
    | {
          kind: "triangle-angles";
          /** Concept-level preset id (see `lib/levels.ts`). */
          level?: string;
      };

export type WorksheetConfig = SharedConfig & KindConfig;

/** Serialize a config to query-string form (omits the `kind` — that's a route param). */
export function configToSearchParams(cfg: WorksheetConfig): URLSearchParams {
    const q = new URLSearchParams();
    const { kind: _kind, ...rest } = cfg;
    for (const [k, v] of Object.entries(rest)) {
        if (v === undefined || v === "" || v === null || v === false) continue;
        q.set(k, String(v));
    }
    return q;
}

/** Parse search params into the shape each kind expects. Invalid/missing → defaults. */
export function parseConfig(
    kind: WorksheetKind,
    sp: URLSearchParams,
): WorksheetConfig {
    const s = (k: string) => sp.get(k) ?? undefined;
    const n = (k: string) => {
        const v = sp.get(k);
        return v === null || v === "" ? undefined : Number(v);
    };
    const b = (k: string) => (sp.has(k) ? sp.get(k) !== "false" : undefined);

    const format = (FORMATS as readonly string[]).includes(s("format") ?? "")
        ? (s("format") as Format)
        : "pdf";

    const shared: SharedConfig = {
        format,
        seed: n("seed"),
        solve_first: b("solve_first"),
        grid: b("grid"),
        include_answers: b("include_answers"),
        problems: n("problems"),
        cols: n("cols"),
        qr: b("qr"),
        division: (DIVISION_STYLE_KINDS as readonly string[]).includes(kind)
            ? asEnum(s("division"), DIVISION_STYLES)
            : undefined,
    };

    switch (kind) {
        case "add":
            return { ...shared, kind, level: s("level") };
        case "subtract":
            return { ...shared, kind, level: s("level") };
        case "multiply":
            return { ...shared, kind, digits: s("digits") };
        case "simple-divide":
            return { ...shared, kind, max_quotient: n("max_quotient") };
        case "long-divide":
            return { ...shared, kind, level: s("level") };
        case "mult-drill":
            return {
                ...shared,
                kind,
                multiplicand: s("multiplicand"),
                multiplier: s("multiplier"),
                count: n("count"),
            };
        case "div-drill":
            return {
                ...shared,
                kind,
                divisor: s("divisor"),
                max_quotient: s("max_quotient"),
                count: n("count"),
            };
        case "fraction-mult":
            return {
                ...shared,
                kind,
                denominators: s("denominators"),
                min_whole: n("min_whole"),
                max_whole: n("max_whole"),
                unit_only: b("unit_only"),
            };
        case "fraction-simplify":
            return {
                ...shared,
                kind,
                denominators: s("denominators"),
                max_numerator: n("max_numerator"),
                proper_only: b("proper_only"),
                include_whole: b("include_whole"),
            };
        case "fraction-equiv":
            return {
                ...shared,
                kind,
                denominators: s("denominators"),
                scale: s("scale"),
                missing: asEnum(s("missing"), [
                    "any",
                    "left-num",
                    "left-den",
                    "right-num",
                    "right-den",
                ] as const),
                proper_only: b("proper_only"),
            };
        case "fraction-add":
        case "fraction-subtract":
        case "fraction-decimal-percent":
        case "percent-of":
        case "prime-factors":
            return { ...shared, kind, level: s("level") };
        case "factor-pairs":
            return {
                ...shared,
                kind,
                level: s("level"),
                exact_rows: b("exact_rows"),
            };
        case "gcf":
            return { ...shared, kind, level: s("level"), slots: b("slots") };
        case "algebra-two-step":
            return { ...shared, kind, level: s("level") };
        case "algebra-one-step":
            return { ...shared, kind, level: s("level") };
        case "algebra-square-root":
            return {
                ...shared,
                kind,
                b_range: s("b_range"),
                squares: b("squares"),
                roots: b("roots"),
            };
        case "decimal-add":
        case "decimal-subtract":
            return { ...shared, kind, level: s("level") };
        case "decimal-multiply":
            return {
                ...shared,
                kind,
                level: s("level"),
            };
        case "order-of-ops":
        case "line-angles":
        case "triangle-angles":
            return { ...shared, kind, level: s("level") };
        case "powers": {
            // Raw ranges only on the Custom row; a preset level supplies
            // its own, and stray ones would just clutter the URL.
            const level = s("level");
            return level === CUSTOM_LEVEL
                ? {
                      ...shared,
                      kind,
                      level,
                      base: s("base"),
                      exponent: s("exponent"),
                  }
                : { ...shared, kind, level };
        }
        case "binary-to-decimal":
            return {
                ...shared,
                kind,
                level: s("level"),
                place_values: b("place_values"),
                plain: b("plain"),
            };
        case "mean":
            return {
                ...shared,
                kind,
                level: s("level"),
                scaffold: b("scaffold"),
            };
    }
}

function asEnum<T extends readonly string[]>(
    value: string | undefined,
    allowed: T,
): T[number] | undefined {
    return value && (allowed as readonly string[]).includes(value)
        ? (value as T[number])
        : undefined;
}

/**
 * Per-kind first-visit defaults, applied only when none of a kind's
 * worksheet-shaping keys are present in the URL. Lets the configurator
 * land on a working preview without baking implicit defaults into
 * `parseConfig` (which stays a pure URL → cfg parser). After the user
 * makes any change, the URL carries explicit values and the strict
 * "absence == off" rule takes over.
 */
export function applyFirstVisitDefaults(
    cfg: WorksheetConfig,
    search: URLSearchParams,
): WorksheetConfig {
    if (cfg.kind === "algebra-square-root") {
        const noToggleInUrl = !search.has("squares") && !search.has("roots");
        if (noToggleInUrl) {
            return { ...cfg, squares: true, roots: true };
        }
    }
    // Kinds that use the level system (any kind in levels.json): seed
    // with the first level when none is in the URL, so the API URL
    // expands to a concrete preset rather than relying on server
    // fallback defaults.
    const level = defaultLevel(cfg.kind);
    if (level && !search.has("level")) {
        // Only level kinds have levels, so `level` is a valid key here.
        return { ...cfg, level } as WorksheetConfig;
    }
    return cfg;
}

/** The division layout a config renders with: the user's pick, else the
 * locale's default. */
export function effectiveDivisionStyle(
    cfg: WorksheetConfig,
    locale: Locale,
): DivisionStyle {
    return cfg.division ?? localeDef(locale).divisionStyle;
}

/** Whether the worksheet draws an answer grid. Mirrors
 * `WorksheetType::supports_grid` in `crates/core`: multiply only. */
export function supportsGrid(cfg: WorksheetConfig): boolean {
    return cfg.kind === "multiply";
}

/** Build the API URL the server serves for a given config. Names are
 * appended here (not in `configToSearchParams`) so they reach the server
 * without polluting the shareable browser URL.
 *
 * For kinds that use the level system (`lib/levels.ts`), the `level=...`
 * query param is replaced with the level's raw params (digits,
 * decimal_places, etc.) so the server — which knows nothing about
 * levels — receives the expanded form. The browser URL still shows just
 * `?level=...` (set by `configToSearchParams`).
 *
 * When `cfg.seed` is set, a `share_url=` param is appended pointing back
 * at the *frontend* route (with the original `level=...` form, not the
 * expanded one). The server validates it against an allowed-origin list
 * and embeds it as a QR code in the bottom-right of every page.
 *
 * `locale` is the page's locale: it picks the worksheet's printed
 * language and notation (`locale=` on the API, omitted for the default)
 * and the share URL's path prefix.
 *
 * `paper` is the device's paper preference (`lib/paper.ts`). Like names,
 * it goes to the API but not into the share URL: the worksheet is the
 * same on every paper, so whoever opens the link prints on their own. */
export function worksheetUrl(
    cfg: WorksheetConfig,
    names: { student?: string } | undefined,
    locale: Locale,
    paper: Paper = DEFAULT_PAPER,
): string {
    const s = apiSearchParams(cfg, names, locale, paper).toString();
    return `/api/worksheets/${cfg.kind}${s ? `?${s}` : ""}`;
}

/** The worksheet as an image URL, for `<img src>`: the server's
 * `/images/worksheets/{kind}.{ext}` alias of the API (see
 * `handle_worksheet_image` in crates/server). The extension picks the
 * format, so `format=` is left out, and so is the answer key: it's an
 * extra PDF page an image can't show. Everything else matches
 * `worksheetUrl`, so the image is the first page of what downloading
 * the same config gives. */
export function worksheetImageUrl(
    cfg: WorksheetConfig,
    names: { student?: string } | undefined,
    locale: Locale,
    paper: Paper,
    ext: "svg" | "png",
): string {
    const qs = apiSearchParams(
        { ...cfg, include_answers: false },
        names,
        locale,
        paper,
    );
    qs.delete("format");
    const s = qs.toString();
    return `/images/worksheets/${cfg.kind}.${ext}${s ? `?${s}` : ""}`;
}

/** Seed of the page's example sheet: the portrait image each worksheet
 * page lists in its structured data, and the front sheet of its
 * link-preview card (scripts/og-images.ts). Changing it changes both. */
export const EXAMPLE_SEED = 42;

/** Query parameters the server expects for `cfg` (see `worksheetUrl`). */
function apiSearchParams(
    cfg: WorksheetConfig,
    names: { student?: string } | undefined,
    locale: Locale,
    paper: Paper,
): URLSearchParams {
    const qs = configToSearchParams(cfg);
    // Snapshot the frontend-form qs (with `level=…`) before the API
    // expansion below mutates it. This is what the QR points to so a
    // scan lands on the same configurator state, not the expanded
    // raw-params form (which `parseConfig` for level kinds ignores).
    const shareSearch = new URLSearchParams(qs);
    const levelValue = qs.get("level");
    if (levelValue === CUSTOM_LEVEL) {
        // The raw params are already in `qs`; the server has no levels.
        qs.delete("level");
    } else if (levelValue) {
        const expanded = levelParams(
            cfg.kind,
            levelValue,
            effectiveDivisionStyle(cfg, locale),
        );
        if (expanded) {
            qs.delete("level");
            for (const [k, v] of Object.entries(expanded)) {
                qs.set(k, String(v));
            }
        }
    }
    if (names?.student) qs.set("student_name", names.student);
    const { worksheetLocale } = localeDef(locale);
    if (worksheetLocale !== "us") qs.set("locale", worksheetLocale);
    if (paper !== DEFAULT_PAPER) qs.set("paper", paper);
    // QR rendering is opt-in via `cfg.qr` (set by adding `?qr=1` or
    // `?qr=true` to the route URL — see `parseConfig`). Server gates
    // on a validated `share_url`, so we also need a stable seed (so
    // the QR target reproduces the same worksheet) and a shareable
    // origin (window.location is the page URL the QR points back to).
    if (
        cfg.qr === true &&
        typeof window !== "undefined" &&
        cfg.seed !== undefined
    ) {
        const shareTail = shareSearch.toString();
        const sharePath = localizePath(`/worksheets/${cfg.kind}/`, locale);
        const shareUrl = `${window.location.origin}${sharePath}${shareTail ? `?${shareTail}` : ""}`;
        qs.set("share_url", shareUrl);
        qs.set("qr", "true");
    }
    return qs;
}
