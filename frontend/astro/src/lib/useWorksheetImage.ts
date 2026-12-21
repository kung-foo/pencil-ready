import { useRef, useState } from "react";
import type { IslandStrings } from "@/i18n";
import { messageForStatus } from "@/lib/fetchWorksheet";

/** The preview's two image URLs for one config: the SVG browsers show
 * and the PNG in `<img src>` for crawlers (see `Preview`). */
export type PreviewImages = { svg: string; png: string };

export type PreviewState = {
    /** The image for the current config. Always rendered (see below). */
    images: PreviewImages;
    /** Changes when the current image should load again (a retry), so
     * `Preview` can key its `<img>` on it. */
    attempt: number;
    /** The last image that finished loading, shown over `images` until it
     * has loaded too. `undefined` before the first load. */
    shown?: PreviewImages;
    /** Set when the server rejected the current config. */
    error?: string;
    onLoad: () => void;
    onError: () => void;
};

/** How many times a failed image is loaded again when the server says
 * the config is fine (a dropped request, a restart). */
const RETRIES = 1;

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
 * means the image request itself failed (a dropped connection, or a
 * crawler's renderer that doesn't load images): the `<img>` stays and is
 * loaded once more. The response body is logged, never shown: a stale or
 * misconfigured server can answer with HTML.
 *
 * That check is async, so each config change starts a new generation and
 * a check that returns for an earlier one is dropped — even when the URL
 * is the same again (A → B → A).
 */
export function useWorksheetImage(
    images: PreviewImages,
    ui: IslandStrings,
): PreviewState {
    const [shown, setShown] = useState<PreviewImages>();
    const [error, setError] = useState<{ gen: number; message: string }>();
    const [retry, setRetry] = useState<{ gen: number; n: number }>();

    // Generation: bumped during render whenever the config's URL changes,
    // so the handlers created in that render carry the new number. Errors
    // and retries are stored with their generation and ignored once stale.
    const gen = useRef(0);
    const lastSvg = useRef<string>(undefined);
    if (lastSvg.current !== images.svg) {
        lastSvg.current = images.svg;
        gen.current += 1;
    }
    const myGen = gen.current;
    const attempt = retry?.gen === myGen ? retry.n : 0;

    return {
        images,
        attempt,
        shown,
        error: error?.gen === myGen ? error.message : undefined,
        onLoad: () => setShown(images),
        onError: async () => {
            let message: string;
            try {
                const res = await fetch(images.svg);
                if (res.ok) {
                    if (gen.current === myGen && attempt < RETRIES) {
                        setRetry({ gen: myGen, n: attempt + 1 });
                    }
                    return;
                }
                const body = await res.text().catch(() => "");
                console.error(
                    `Worksheet preview failed (${res.status}) for ${images.svg}`,
                    body,
                );
                message = messageForStatus(res.status, ui);
            } catch (e) {
                console.error("Worksheet preview error", e);
                message = ui.errorUnreachable;
            }
            if (gen.current === myGen) setError({ gen: myGen, message });
        },
    };
}
