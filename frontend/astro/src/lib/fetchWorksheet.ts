import type { IslandStrings } from "@/i18n";

/** The user-facing message for a failed worksheet request. Never the
 * response body: a stale or misconfigured server can answer with HTML. */
export function messageForStatus(status: number, ui: IslandStrings): string {
    if (status === 404) return ui.errorNotFound;
    if (status >= 500) return ui.errorServer;
    return ui.errorGeneric;
}

export type FetchedWorksheet =
    { ok: true; blob: Blob; filename: string } | { ok: false; message: string };

const FILENAME_RE = /filename="([^"]+)"/;

/**
 * Fetch a worksheet file (Download / Print, on click) and check it
 * before it's used: a failed render must show a message, not be saved
 * or printed as a file holding the error text. The filename comes from
 * the server's `Content-Disposition`.
 */
export async function fetchWorksheet(
    url: string,
    ui: IslandStrings,
): Promise<FetchedWorksheet> {
    try {
        const res = await fetch(url);
        if (!res.ok) {
            const body = await res.text().catch(() => "");
            console.error(
                `Worksheet fetch failed (${res.status}) for ${url}`,
                body,
            );
            return { ok: false, message: messageForStatus(res.status, ui) };
        }
        const cd = res.headers.get("Content-Disposition") ?? "";
        const filename = FILENAME_RE.exec(cd)?.[1] ?? "worksheet";
        return { ok: true, blob: await res.blob(), filename };
    } catch (e) {
        console.error("Worksheet fetch error", e);
        return { ok: false, message: ui.errorUnreachable };
    }
}
