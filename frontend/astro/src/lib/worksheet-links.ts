// Turns worksheet names mentioned in prose into links to those pages.
//
// Prerequisites are, by their nature, descriptions of *other* worksheets
// ("Column addition with carrying", "Long division by a single-digit
// divisor"), so a reader who isn't ready for this sheet yet should be one
// click from the one they need. Rather than hand-marking every string,
// a curated alias table is matched against the text — that way a new
// worksheet only needs its aliases added here, not edits scattered
// through `worksheet-info.ts`.
//
// Deliberately conservative: only phrases that unambiguously name one
// worksheet are listed. "fraction" is absent because it could mean any of
// three fraction sheets, and a link to an arbitrary one is worse than no
// link at all.
//
// One alias table per locale, matched against that locale's help text;
// links point at the same locale's pages.

import type { WorksheetKind } from "./api";
import { localizePath, type Locale } from "@/i18n/locales";
import { parseMathText, type Piece } from "./math-text";

type Alias = { phrase: string; kind: WorksheetKind };

/** A phrase and the worksheet it names. Order is irrelevant — matching
 * always prefers the longest phrase at a given position, so "Column
 * addition" beats "addition" and "Long division" beats "division". */
const ALIASES_EN: ReadonlyArray<Alias> = [
    // Multi-word names first for readability; length ordering is applied
    // at match time regardless.
    { phrase: "multiplication drill", kind: "mult-drill" },
    { phrase: "division drill", kind: "div-drill" },
    { phrase: "column addition", kind: "add" },
    { phrase: "column subtraction", kind: "subtract" },
    { phrase: "column multiplication", kind: "multiply" },
    { phrase: "decimal addition", kind: "decimal-add" },
    { phrase: "decimal subtraction", kind: "decimal-subtract" },
    { phrase: "decimal multiplication", kind: "decimal-multiply" },
    { phrase: "simple division", kind: "simple-divide" },
    { phrase: "long division", kind: "long-divide" },
    { phrase: "division with remainder", kind: "long-divide" },
    { phrase: "order of operations", kind: "order-of-ops" },
    { phrase: "equivalent fractions", kind: "fraction-equiv" },
    { phrase: "adding fractions", kind: "fraction-add" },
    { phrase: "fraction addition", kind: "fraction-add" },
    { phrase: "subtracting fractions", kind: "fraction-subtract" },
    { phrase: "fraction subtraction", kind: "fraction-subtract" },
    {
        phrase: "fractions, decimals, and percents",
        kind: "fraction-decimal-percent",
    },
    {
        phrase: "fractions, decimals and percents",
        kind: "fraction-decimal-percent",
    },
    { phrase: "percent of a number", kind: "percent-of" },
    { phrase: "simplifying fractions", kind: "fraction-simplify" },
    { phrase: "greatest common divisor", kind: "gcf" },
    { phrase: "factor pairs", kind: "factor-pairs" },
    { phrase: "prime factorization", kind: "prime-factors" },
    { phrase: "factor tree", kind: "prime-factors" },
    { phrase: "greatest common factor", kind: "gcf" },
    // Times tables are what the drills exist for.
    { phrase: "times tables", kind: "mult-drill" },
    { phrase: "times table", kind: "mult-drill" },
    { phrase: "times-table", kind: "mult-drill" },
    // Algebra: the step count is the distinguishing word.
    { phrase: "one-step", kind: "algebra-one-step" },
    { phrase: "two-step", kind: "algebra-two-step" },
    { phrase: "square root", kind: "algebra-square-root" },
    { phrase: "square roots", kind: "algebra-square-root" },
    // Bare operation names resolve to the canonical sheet for that
    // operation. "division" goes to the times-table sheet rather than
    // long division: it's the one a student blocked on this prerequisite
    // would start with.
    { phrase: "addition", kind: "add" },
    { phrase: "subtraction", kind: "subtract" },
    { phrase: "multiplication", kind: "multiply" },
    { phrase: "division", kind: "simple-divide" },
    { phrase: "mean", kind: "mean" },
    { phrase: "average", kind: "mean" },
    { phrase: "powers", kind: "powers" },
    { phrase: "binary to decimal", kind: "binary-to-decimal" },
    { phrase: "binary numbers", kind: "binary-to-decimal" },
    { phrase: "exponents", kind: "powers" },
    { phrase: "angles on a straight line", kind: "line-angles" },
    { phrase: "supplementary angles", kind: "line-angles" },
    { phrase: "angles in a triangle", kind: "triangle-angles" },
    { phrase: "angle sum", kind: "triangle-angles" },
];

/** Norwegian aliases — phrases as they appear in `content/worksheets/nb/`.
 * Same conservatism: "brøk" alone is absent for the same reason as
 * "fraction". */
const ALIASES_NB: ReadonlyArray<Alias> = [
    { phrase: "gangetrening", kind: "mult-drill" },
    { phrase: "divisjonstrening", kind: "div-drill" },
    { phrase: "addisjon med mente", kind: "add" },
    { phrase: "oppstilt addisjon", kind: "add" },
    { phrase: "subtraksjon med låning", kind: "subtract" },
    { phrase: "oppstilt subtraksjon", kind: "subtract" },
    { phrase: "oppstilt multiplikasjon", kind: "multiply" },
    { phrase: "addisjon med desimaltall", kind: "decimal-add" },
    { phrase: "subtraksjon med desimaltall", kind: "decimal-subtract" },
    { phrase: "multiplikasjon med desimaltall", kind: "decimal-multiply" },
    { phrase: "lang divisjon", kind: "long-divide" },
    { phrase: "divisjon med rest", kind: "long-divide" },
    { phrase: "regnerekkefølge", kind: "order-of-ops" },
    { phrase: "likeverdige brøker", kind: "fraction-equiv" },
    { phrase: "addisjon med brøk", kind: "fraction-add" },
    { phrase: "subtraksjon med brøk", kind: "fraction-subtract" },
    {
        phrase: "brøk, desimaltall og prosent",
        kind: "fraction-decimal-percent",
    },
    { phrase: "prosent av et tall", kind: "percent-of" },
    { phrase: "forkorting av brøk", kind: "fraction-simplify" },
    { phrase: "største felles faktor", kind: "gcf" },
    { phrase: "faktorpar", kind: "factor-pairs" },
    { phrase: "primtallsfaktorisering", kind: "prime-factors" },
    { phrase: "faktortre", kind: "prime-factors" },
    { phrase: "gangetabellen", kind: "mult-drill" },
    { phrase: "likninger i ett steg", kind: "algebra-one-step" },
    { phrase: "likninger i to steg", kind: "algebra-two-step" },
    { phrase: "kvadratrøtter", kind: "algebra-square-root" },
    { phrase: "kvadratrot", kind: "algebra-square-root" },
    { phrase: "addisjon", kind: "add" },
    { phrase: "subtraksjon", kind: "subtract" },
    { phrase: "multiplikasjon", kind: "multiply" },
    { phrase: "divisjon", kind: "simple-divide" },
    { phrase: "gjennomsnitt", kind: "mean" },
    { phrase: "snitt", kind: "mean" },
    { phrase: "potenser", kind: "powers" },
    { phrase: "binærtall", kind: "binary-to-decimal" },
    { phrase: "totallsystemet", kind: "binary-to-decimal" },
    { phrase: "eksponent", kind: "powers" },
    { phrase: "nabovinkler", kind: "line-angles" },
    { phrase: "vinkler i en trekant", kind: "triangle-angles" },
    { phrase: "vinkelsummen", kind: "triangle-angles" },
];

const ALIASES: Record<Locale, ReadonlyArray<Alias>> = {
    en: ALIASES_EN,
    no: ALIASES_NB,
};

/** Every alias phrase per worksheet, so the header search can match
 * "times tables" or "divisjon med rest" as well as titles. */
export function worksheetAliases(locale: Locale): Map<WorksheetKind, string[]> {
    const out = new Map<WorksheetKind, string[]>();
    for (const { phrase, kind } of ALIASES[locale]) {
        out.set(kind, [...(out.get(kind) ?? []), phrase]);
    }
    return out;
}

/** Escape a phrase for use in a regex. Aliases are hand-written, but a
 * hyphen or dot slipping in shouldn't silently change the pattern. */
function escapeRe(s: string): string {
    return s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

// One alternation of every alias, longest first, bounded so "addition"
// doesn't match inside "additional". The boundaries are Unicode-aware
// lookarounds rather than `\b`, which only knows ASCII letters and would
// treat the "ø" in "regnerekkefølge" as a word break.
function matcherFor(aliases: ReadonlyArray<Alias>) {
    const byLengthDesc = [...aliases].sort(
        (a, b) => b.phrase.length - a.phrase.length,
    );
    const re = new RegExp(
        `(?<![\\p{L}\\p{N}])(${byLengthDesc.map((a) => escapeRe(a.phrase)).join("|")})(?![\\p{L}\\p{N}])`,
        "giu",
    );
    return { byLengthDesc, re };
}

const MATCHERS = Object.fromEntries(
    Object.entries(ALIASES).map(([locale, aliases]) => [
        locale,
        matcherFor(aliases),
    ]),
) as Record<Locale, ReturnType<typeof matcherFor>>;

/**
 * Split a list of prose strings into pieces, linking the first mention
 * of each worksheet.
 *
 * The math markup is parsed first and only plain-text pieces are
 * searched, so a link never splits a key and a key never lands inside a
 * link.
 *
 * `self` is the page being rendered; mentions of it stay plain text — a
 * link to the page you're already on is noise. Each worksheet is linked
 * at most once across the *whole list*, not once per string: several
 * bullets often name the same operation, and four underlined words that
 * all lead to the same place read as clutter rather than navigation.
 */
export function linkWorksheetList(
    texts: readonly string[],
    self: WorksheetKind,
    locale: Locale,
): Piece[][] {
    const { byLengthDesc, re } = MATCHERS[locale];
    const linked = new Set<WorksheetKind>();
    return texts.map((source) =>
        parseMathText(source).flatMap((token): Piece[] => {
            if (token.type !== "text") return [token];
            const text = token.text;
            const pieces: Piece[] = [];
            let last = 0;
            for (const m of text.matchAll(re)) {
                const alias = byLengthDesc.find(
                    (a) => a.phrase === m[0].toLowerCase(),
                );
                if (!alias || alias.kind === self || linked.has(alias.kind)) {
                    continue;
                }
                const start = m.index ?? 0;
                if (start > last) {
                    pieces.push({
                        type: "text",
                        text: text.slice(last, start),
                    });
                }
                pieces.push({
                    type: "text",
                    text: m[0],
                    href: localizePath(`/worksheets/${alias.kind}/`, locale),
                });
                linked.add(alias.kind);
                last = start + m[0].length;
            }
            if (last < text.length) {
                pieces.push({ type: "text", text: text.slice(last) });
            }
            return pieces;
        }),
    );
}
