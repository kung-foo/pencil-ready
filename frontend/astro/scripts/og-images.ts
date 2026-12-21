// Generate the per-kind og:image cards in public/og/<locale>/<kind>.png
// and the Pinterest pins in public/pins/<locale>/<kind>.png.
//
// Run with `make og-images` (from the repo root). For every locale and
// worksheet kind it renders three seeded worksheets with the same
// first-visit settings the page's configurator lands on (shared code:
// `parseConfig`, `applyFirstVisitDefaults`, `worksheetUrl`), then
// composes them into a 1200×630 card with scripts/og-card.typ, and the
// front sheet alone into a 1000×1500 pin with scripts/pin-card.typ
// (both rendered at 4× by typst, downscaled by ImageMagick's `magick`,
// quantized by `pngquant`).
//
// The renders come from a throwaway API-only release server, so the
// cards always match what the live site would produce. Seeds are fixed:
// the card's URL and content stay stable across regenerations, which
// both Google and link-preview caches key on.
//
// Optional args restrict the run to some kinds: `make og-images
// KINDS="multiply mean"`.

import { spawn, execFile, type ChildProcess } from "node:child_process";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { availableParallelism } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";
import {
    EXAMPLE_SEED,
    WORKSHEET_KINDS,
    applyFirstVisitDefaults,
    parseConfig,
    worksheetUrl,
    type WorksheetKind,
} from "@/lib/api";
import { LOCALES } from "@/i18n/locales";
import { t } from "@/i18n";

const run = promisify(execFile);

const ASTRO = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const REPO = path.resolve(ASTRO, "../..");
const SERVER = path.join(REPO, "target/release/pencil-ready-server");
const PORT = 18_089;
const ORIGIN = `http://127.0.0.1:${PORT}`;

// Front sheet first: the page's example sheet (`EXAMPLE_SEED`), so the
// card and the structured-data image show the same problems. Changing
// these changes every card.
const SEEDS = [EXAMPLE_SEED, 7, 1234] as const;

/** Intermediate SVGs, root-relative so typst (`--root REPO`) can read them. */
const svgPath = (locale: string, kind: string, seed: number) =>
    `output/og/${locale}/${kind}-${seed}.svg`;

async function waitForServer(server: ChildProcess) {
    for (let i = 0; i < 100; i++) {
        if (server.exitCode !== null) {
            throw new Error(`server exited with code ${server.exitCode}`);
        }
        try {
            const res = await fetch(`${ORIGIN}/openapi.json`);
            if (res.ok) return;
        } catch {
            // not listening yet
        }
        await new Promise((r) => setTimeout(r, 100));
    }
    throw new Error("server did not come up within 10s");
}

async function card(locale: (typeof LOCALES)[number], kind: WorksheetKind) {
    const empty = new URLSearchParams();
    // First problem solved, as a worked example: the card shows what a
    // finished answer looks like, not just a blank page.
    const cfg = {
        ...applyFirstVisitDefaults(parseConfig(kind, empty), empty),
        solve_first: true,
    };
    for (const seed of SEEDS) {
        const url = worksheetUrl(
            { ...cfg, seed, format: "svg" },
            undefined,
            locale.id,
        );
        const res = await fetch(ORIGIN + url);
        if (!res.ok) {
            throw new Error(`${url}: ${res.status} ${await res.text()}`);
        }
        const out = path.join(REPO, svgPath(locale.id, kind, seed));
        await mkdir(path.dirname(out), { recursive: true });
        await writeFile(out, Buffer.from(await res.arrayBuffer()));
    }
    const png = path.join(ASTRO, "public/og", locale.id, `${kind}.png`);
    await mkdir(path.dirname(png), { recursive: true });
    // Render at 4× and downscale: typst rasterizes each glyph straight
    // onto the pixel grid, so at card size the same letter comes out
    // differently weighted from one spot to the next (the two i's in
    // "Addition"). Supersampling evens that out, and the averaged grid
    // lines also compress better.
    const big = path.join(REPO, "output/og", locale.id, `${kind}@4x.png`);
    const full = path.join(REPO, "output/og", locale.id, `${kind}.png`);
    const [front, left, right] = SEEDS.map(
        (seed) => "/" + svgPath(locale.id, kind, seed),
    );
    await run(
        "typst",
        [
            "compile",
            "--root",
            REPO,
            "--font-path",
            path.join(REPO, "fonts"),
            "--ppi",
            "576",
            "--input",
            `front=${front}`,
            "--input",
            `left=${left}`,
            "--input",
            `right=${right}`,
            path.join(ASTRO, "scripts/og-card.typ"),
            big,
        ],
        { cwd: REPO },
    );
    await run("magick", [
        big,
        "-filter",
        "Lanczos",
        "-resize",
        "1200x630",
        "-strip",
        full,
    ]);
    // Quantize to a 256-colour palette: the card is mostly flat paper,
    // white and near-black text, so this cuts the committed PNG to well
    // under half with no visible change.
    await run("pngquant", [
        "--speed",
        "1",
        "--strip",
        "--force",
        "--output",
        png,
        full,
    ]);
    console.log(`wrote ${path.relative(REPO, png)}`);
    await pin(locale, kind, front);
}

/**
 * The kind's title in `locale`, from its content file's frontmatter (the
 * content collection itself needs Astro; this script runs outside it).
 */
async function title(locale: (typeof LOCALES)[number], kind: WorksheetKind) {
    const file = path.join(
        ASTRO,
        "src/content/worksheets",
        locale.bcp47,
        `${kind}.md`,
    );
    const m = (await readFile(file, "utf8")).match(
        /^title:\s*(?:"(.*)"|'(.*)'|(.*?))\s*$/m,
    );
    const found = m && (m[1] ?? m[2] ?? m[3]);
    if (!found) throw new Error(`no title in ${path.relative(REPO, file)}`);
    return found;
}

/** The Pinterest pin: the front sheet (`EXAMPLE_SEED`) under a title band. */
async function pin(
    locale: (typeof LOCALES)[number],
    kind: WorksheetKind,
    sheet: string,
) {
    const png = path.join(ASTRO, "public/pins", locale.id, `${kind}.png`);
    await mkdir(path.dirname(png), { recursive: true });
    const big = path.join(REPO, "output/pins", locale.id, `${kind}@4x.png`);
    const full = path.join(REPO, "output/pins", locale.id, `${kind}.png`);
    await mkdir(path.dirname(big), { recursive: true });
    await run(
        "typst",
        [
            "compile",
            "--root",
            REPO,
            "--font-path",
            path.join(REPO, "fonts"),
            "--ppi",
            "576",
            "--input",
            `sheet=${sheet}`,
            "--input",
            `title=${await title(locale, kind)}`,
            "--input",
            `subtitle=${t(locale.id).meta.pinSubtitle}`,
            path.join(ASTRO, "scripts/pin-card.typ"),
            big,
        ],
        { cwd: REPO },
    );
    await run("magick", [
        big,
        "-filter",
        "Lanczos",
        "-resize",
        "1000x1500",
        "-strip",
        full,
    ]);
    await run("pngquant", [
        "--speed",
        "1",
        "--strip",
        "--force",
        "--output",
        png,
        full,
    ]);
    console.log(`wrote ${path.relative(REPO, png)}`);
}

/** Fail up front, not after the first render, when a tool is missing. */
async function requireTools() {
    for (const tool of ["typst", "magick", "pngquant"]) {
        try {
            await run(tool, ["--version"]);
        } catch {
            throw new Error(`make og-images needs \`${tool}\` on PATH`);
        }
    }
}

async function main() {
    await requireTools();
    const only = process.argv.slice(2);
    for (const k of only) {
        if (!(WORKSHEET_KINDS as readonly string[]).includes(k)) {
            throw new Error(`unknown worksheet kind: ${k}`);
        }
    }
    const kinds = only.length
        ? (only as WorksheetKind[])
        : [...WORKSHEET_KINDS];
    const jobs = LOCALES.flatMap((locale) =>
        kinds.map((kind) => () => card(locale, kind)),
    );

    const server = spawn(
        SERVER,
        ["--api-only", "--port", String(PORT), "--root", REPO],
        { stdio: ["ignore", "ignore", "inherit"] },
    );
    try {
        await waitForServer(server);
        // Small worker pool: each job is a few renders plus one typst run.
        const workers = Math.min(availableParallelism(), 8);
        let next = 0;
        await Promise.all(
            Array.from({ length: workers }, async () => {
                while (next < jobs.length) await jobs[next++]();
            }),
        );
    } finally {
        server.kill();
    }
}

main().catch((err) => {
    console.error(err);
    process.exit(1);
});
