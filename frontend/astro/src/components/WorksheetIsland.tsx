import { useEffect, useMemo, useRef, useState } from "react";
import { navigate } from "astro:transitions/client";
import { DownloadButton } from "@/components/DownloadButton";
import { Preview } from "@/components/Preview";
import { PrintButton } from "@/components/PrintButton";
import { WorksheetConfigPanel } from "@/components/WorksheetConfig";
import {
    applyFirstVisitDefaults,
    configToSearchParams,
    parseConfig,
    worksheetImageUrl,
    worksheetUrl,
    type WorksheetConfig,
    type WorksheetKind,
} from "@/lib/api";
import { useNames } from "@/lib/useNames";
import { usePaper } from "@/lib/usePaper";
import { useWorksheetImage } from "@/lib/useWorksheetImage";
import type { IslandStrings, LevelStrings } from "@/i18n";
import { localizePath, type Locale } from "@/i18n/locales";

/**
 * Interactive worksheet configurator, rendered as an Astro island.
 * The surrounding Astro page carries the static, indexable content
 * (title/summary/prerequisites/learning); this component owns the live
 * state for tweaking the worksheet and previewing it. Same-origin —
 * Astro dev proxies /api to the Rust backend; in prod the Rust server
 * serves both the Astro bundle and the API.
 *
 * Changing the worksheet type in the dropdown hard-navigates to the new
 * /worksheets/{kind}/ route so the page's static content (title,
 * description, prereqs, help) updates to match. Current params are
 * carried over as query string.
 *
 * Localized via props, not imports: the Astro page passes the page's
 * `locale` plus its `island` / `levels` dictionary subtrees, so the
 * bundle carries no dictionary at all and every path the island writes
 * (history, navigation, QR share URL) stays inside the page's locale.
 */
export function WorksheetIsland({
    kind,
    locale,
    ui,
    levelStrings,
    imageAlt,
}: {
    kind: WorksheetKind;
    locale: Locale;
    ui: IslandStrings;
    levelStrings: LevelStrings;
    /** Alt text for the preview image, e.g. "Addition worksheet". */
    imageAlt: string;
}) {
    const pagePath = (k: WorksheetKind, qs: string) =>
        `${localizePath(`/worksheets/${k}/`, locale)}${qs ? `?${qs}` : ""}`;
    // Rewrite the address bar in place. Keeps `history.state`: Astro's
    // ClientRouter stores its entry bookkeeping there and ignores
    // back/forward to entries without it — passing `null` made Forward
    // to a worksheet change the URL but not the page.
    const syncUrl = (path: string) =>
        window.history.replaceState(window.history.state, "", path);
    const [cfg, setCfg] = useState<WorksheetConfig>(() => {
        // Seed from URL query so deep-links like /worksheets/add/?seed=42&format=svg
        // and type-change redirects that carry params land with the right state.
        const search =
            typeof window === "undefined"
                ? new URLSearchParams()
                : new URLSearchParams(window.location.search);
        const parsed = applyFirstVisitDefaults(
            parseConfig(kind, search),
            search,
        );
        // Lock a seed if the URL didn't already carry one. Required for the
        // bottom-right share-URL QR to stay reproducible: without a seed,
        // each render would yield a different worksheet from the URL the
        // QR encodes. 6-digit seed matches the Shuffle button's range.
        if (parsed.seed === undefined) {
            return {
                ...parsed,
                seed: Math.floor(Math.random() * 1_000_000),
            };
        }
        return parsed;
    });
    // Sync the auto-locked seed back to the address bar on first mount, so
    // the URL the user copies/shares matches the worksheet they're seeing.
    useEffect(() => {
        if (typeof window === "undefined") return;
        const qs = configToSearchParams(cfg);
        // Keep the landing URL's `utm_*` tags on this first rewrite: Umami
        // loads after it (on idle, after `load`) and reads them from the
        // address bar, so dropping them here loses the attribution of a
        // Pinterest feed link. The next settings change rebuilds the URL
        // without them; the share URL and QR never carry them.
        for (const [k, v] of new URLSearchParams(window.location.search)) {
            if (k.startsWith("utm_")) qs.append(k, v);
        }
        syncUrl(pagePath(kind, qs.toString()));
        // Intentionally empty deps — only run once after mount. Subsequent
        // updates flow through `onChange` below.
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, []);
    const [names, patchNames] = useNames();
    const paper = usePaper();
    // One seed for the preview, Download and Print. An emptied seed field
    // means "random", but the three requests must still draw the same
    // worksheet: pick one per config. The field itself stays empty.
    const seeded = useMemo(
        () =>
            cfg.seed === undefined
                ? { ...cfg, seed: Math.floor(Math.random() * 1_000_000) }
                : cfg,
        [cfg],
    );
    // The preview is always the first page as an image (`/images/...`
    // alias of the API). Download and Print fetch on click: the
    // configured format, and always a PDF for printing (a PNG printed
    // from the hidden iframe comes out blank).
    const images = useMemo(
        () => ({
            svg: worksheetImageUrl(seeded, names, locale, paper, "svg"),
            png: worksheetImageUrl(seeded, names, locale, paper, "png"),
        }),
        [seeded, names, locale, paper],
    );
    const preview = useWorksheetImage(images, ui);
    const downloadUrl = useMemo(
        () => worksheetUrl(seeded, names, locale, paper),
        [seeded, names, locale, paper],
    );
    const pdfUrl = useMemo(
        () => worksheetUrl({ ...seeded, format: "pdf" }, names, locale, paper),
        [seeded, names, locale, paper],
    );
    // A failed Download / Print: shown under the buttons until the next
    // attempt or settings change. Buttons stay enabled when the preview
    // fails: they check their own response, and a config can be a valid
    // PDF yet not a valid image (more than one page). A failure that
    // returns after the settings changed belongs to the old config and is
    // dropped.
    const [actionError, setActionError] = useState<string>();
    useEffect(() => setActionError(undefined), [downloadUrl]);
    const current = useRef({ downloadUrl, pdfUrl });
    current.current = { downloadUrl, pdfUrl };
    const onActionFailure = (message: string | undefined, url: string) => {
        const { downloadUrl, pdfUrl } = current.current;
        if (url === downloadUrl || url === pdfUrl) setActionError(message);
    };

    const onChange = (next: WorksheetConfig) => {
        if (next.kind !== kind) {
            // Type changed → navigate via Astro's ClientRouter so the
            // per-route static content (title, summary, help) swaps in
            // without a full page reload. Preserve current query params so
            // seed / format / etc. carry across.
            const qs = configToSearchParams(next).toString();
            navigate(pagePath(next.kind, qs));
            return;
        }
        setCfg(next);
        // Sync URL so the state is shareable and survives reload.
        const qs = configToSearchParams(next).toString();
        syncUrl(pagePath(kind, qs));
    };

    return (
        <div
            className="grid gap-4 md:grid-cols-[320px_1fr]"
            data-theme="graph-paper"
        >
            <div className="space-y-3">
                <WorksheetConfigPanel
                    cfg={cfg}
                    onChange={onChange}
                    names={names}
                    onNamesChange={patchNames}
                    ui={ui}
                    levelStrings={levelStrings}
                    locale={locale}
                />
                <DownloadButton
                    url={downloadUrl}
                    onFailure={onActionFailure}
                    kind={kind}
                    format={cfg.format}
                    locale={locale}
                    ui={ui}
                />
                <PrintButton
                    pdfUrl={pdfUrl}
                    onFailure={onActionFailure}
                    kind={kind}
                    locale={locale}
                    ui={ui}
                />
                {actionError && (
                    <p role="alert" className="text-sm text-destructive">
                        {actionError}
                    </p>
                )}
            </div>
            <div className="aspect-[210/297] md:aspect-auto md:min-h-[80vh]">
                <Preview state={preview} ui={ui} paper={paper} alt={imageAlt} />
            </div>
        </div>
    );
}
