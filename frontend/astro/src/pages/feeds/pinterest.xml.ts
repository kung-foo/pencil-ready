// `/feeds/pinterest.xml`: RSS 2.0 feed that Pinterest auto-publishes
// from (Settings → bulk create Pins, on the claimed pencilready.com).
// English only for now; a Norwegian feed would be the same at
// `/no/feeds/pinterest.xml`, to its own board.
//
// One item per worksheet kind: the page's title and summary, a link to
// the page tagged with `utm_*` (Umami attribution; the canonical stays
// clean), and the kind's pin (`make og-images`) as the image, both as an
// `<enclosure>` and as `<media:content>`, since Pinterest doesn't say
// which it reads.
//
// GUIDs and dates never change for an existing kind (outside a
// deliberate `EDITION` bump): the feed can't update a pin, and a new
// date or GUID could make Pinterest pin it again. `published` in the kind's content file is that date, set once
// when the kind enters the feed; the build fails without it.
import { statSync } from "node:fs";
import path from "node:path";
import type { APIRoute } from "astro";
import { fmt, t } from "@/i18n";
import { absoluteUrl, localeDef, localizePath } from "@/i18n/locales";
import { toPlainText } from "@/lib/math-text";
import { getWorksheetInfo } from "@/lib/worksheet-content";
import { WORKSHEET_SECTIONS } from "@/lib/worksheet-info";

const LOCALE = "en";

// Part of every GUID. Bump it only to have Pinterest pin every item again
// as new, after deleting the old pins: the feed can't update a pin, and
// any other GUID change would leave the old pin and add a duplicate.
// Edition 2 (2026-12-21): centred pin titles and new pin text, while the
// board was still secret; edition 1's pins were deleted.
const EDITION = 2;

const esc = (s: string) =>
    s
        .replace(/&/g, "&amp;")
        .replace(/</g, "&lt;")
        .replace(/>/g, "&gt;")
        .replace(/"/g, "&quot;");

export const GET: APIRoute = async () => {
    const ui = t(LOCALE);
    const info = await getWorksheetInfo(LOCALE);
    const feedUrl = absoluteUrl(localizePath("/feeds/pinterest.xml", LOCALE));

    // Section order, as on the homepage: the tie-break among kinds that
    // entered the feed on the same day.
    const kinds = WORKSHEET_SECTIONS.flatMap((s) => s.kinds);
    const undated = kinds.filter((k) => !info[k].published);
    if (undated.length > 0) {
        throw new Error(
            `Pinterest feed: no \`published\` date in src/content/worksheets/${localeDef(LOCALE).bcp47}/ for: ${undated.join(", ")}`,
        );
    }
    const items = kinds
        .map((kind, order) => ({
            kind,
            order,
            published: info[kind].published!,
        }))
        .sort(
            (a, b) =>
                b.published.getTime() - a.published.getTime() ||
                a.order - b.order,
        )
        .map(({ kind, published }) => {
            const page = absoluteUrl(
                localizePath(`/worksheets/${kind}/`, LOCALE),
            );
            const link = `${page}?${new URLSearchParams({
                utm_source: "pinterest",
                utm_medium: "social",
                utm_campaign: "worksheets",
                utm_content: kind,
            })}`;
            const pinPath = `/pins/${LOCALE}/${kind}.png`;
            const bytes = statSync(
                path.join(process.cwd(), "public", pinPath),
            ).size;
            const pin = absoluteUrl(pinPath);
            const title = fmt(ui.meta.pinTitle, { title: info[kind].title });
            const description = `${toPlainText(info[kind].summary)} ${ui.meta.pinDescription}`;
            return [
                "    <item>",
                `      <title>${esc(title)}</title>`,
                `      <link>${esc(link)}</link>`,
                `      <description>${esc(description)}</description>`,
                `      <guid isPermaLink="false">pencilready:${LOCALE}:${kind}:${EDITION}</guid>`,
                `      <pubDate>${published.toUTCString()}</pubDate>`,
                `      <enclosure url="${esc(pin)}" length="${bytes}" type="image/png"/>`,
                `      <media:content url="${esc(pin)}" medium="image" type="image/png" width="1000" height="1500">`,
                `        <media:title>${esc(title)}</media:title>`,
                "      </media:content>",
                "    </item>",
            ].join("\n");
        });

    const xml = [
        '<?xml version="1.0" encoding="UTF-8"?>',
        '<rss version="2.0" xmlns:atom="http://www.w3.org/2005/Atom" xmlns:media="http://search.yahoo.com/mrss/">',
        "  <channel>",
        "    <title>Pencil Ready</title>",
        `    <link>${absoluteUrl(localizePath("/", LOCALE))}</link>`,
        `    <description>${esc(ui.meta.homeDescription)}</description>`,
        `    <language>${localeDef(LOCALE).bcp47}</language>`,
        `    <atom:link href="${esc(feedUrl)}" rel="self" type="application/rss+xml"/>`,
        ...items,
        "  </channel>",
        "</rss>",
    ];
    return new Response(xml.join("\n") + "\n", {
        headers: { "Content-Type": "application/rss+xml; charset=utf-8" },
    });
};
