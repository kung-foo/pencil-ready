import { useEffect, useRef, useState } from "react";
import type { IslandStrings } from "@/i18n";
import { messageForStatus } from "@/lib/fetchWorksheet";

/** The preview's two image URLs for one config: the SVG browsers show
 * and the PNG in `<img src>` for crawlers (see `Preview`). */
export type PreviewImages = { svg: string; png: string };

export type PreviewState = {
    /** The image for the current config. Always rendered (see below). */
    images: PreviewImages;
    /** The last image that finished loading, shown over `images` until it
     * has loaded too. `undefined` before the first load. */
    shown?: PreviewImages;
    /** Set when the server rejected the current config. */
    error?: string;
    onLoad: () => void;
    onError: () => void;
};

/**
 * Load state for the worksheet preview image.
 *
 * The current config's `<img>` is in the DOM from the first render, never
 * gated on loading: Google's renderer runs the JavaScript but doesn't
 * download images, so an `<img>` added only after `onload` would never
 * reach the page Google indexes. While a new image loads, `Preview` lays
 * the previous one (`shown`) over it, so there's no blank flash.
 *
 * An `<img>` can't see the HTTP status, so on `onerror` the URL is
 * fetched once to tell a rejected config (400) from a missing kind (404)
 * or a server fault (5xx), and the matching message is shown. A 200 there
 * means the image request itself was blocked or dropped (as in a
 * crawler's renderer), so the `<img>` stays. The response body is logged,
 * never shown: a stale or misconfigured server can answer with HTML.
 * That check is async: if the config changes before it returns, its
 * result belongs to the old image and is dropped.
 */
export function useWorksheetImage(
    images: PreviewImages,
    ui: IslandStrings,
): PreviewState {
    const [shown, setShown] = useState<PreviewImages>();
    const [error, setError] = useState<string>();
    const current = useRef(images.svg);
    current.current = images.svg;

    // A new config starts clean: the previous error belonged to the old one.
    useEffect(() => setError(undefined), [images.svg]);

    return {
        images,
        shown,
        error,
        onLoad: () => setShown(images),
        onError: async () => {
            const url = images.svg;
            let message: string | undefined;
            try {
                const res = await fetch(url);
                if (res.ok) return;
                const body = await res.text().catch(() => "");
                console.error(
                    `Worksheet preview failed (${res.status}) for ${url}`,
                    body,
                );
                message = messageForStatus(res.status, ui);
            } catch (e) {
                console.error("Worksheet preview error", e);
                message = ui.errorUnreachable;
            }
            if (current.current === url) setError(message);
        },
    };
}
