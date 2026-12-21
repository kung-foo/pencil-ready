import { useState } from "react";
import { Download } from "lucide-react";
import { Button } from "@/components/ui/button";
import type { Format, WorksheetKind } from "@/lib/api";
import { fetchWorksheet } from "@/lib/fetchWorksheet";
import type { IslandStrings } from "@/i18n";
import type { Locale } from "@/i18n/locales";

/**
 * Fetch the worksheet in the chosen format on click, check it, then save
 * it under the server's filename. A failed render reports its message
 * through `onFailure` instead of saving a file that holds the error
 * text.
 */
export function DownloadButton({
    url,
    kind,
    format,
    locale,
    ui,
    onFailure,
}: {
    url: string;
    kind: WorksheetKind;
    format: Format;
    locale: Locale;
    ui: IslandStrings;
    /** Called with the message on failure, `undefined` on a new attempt,
     * and the URL it was for (a late failure may belong to an old config). */
    onFailure: (message: string | undefined, url: string) => void;
}) {
    const [busy, setBusy] = useState(false);

    const onClick = async () => {
        if (busy) return;
        window.umami?.track("download", { kind, format, locale });
        onFailure(undefined, url);
        setBusy(true);
        const file = await fetchWorksheet(url, ui);
        setBusy(false);
        if (!file.ok) {
            onFailure(file.message, url);
            return;
        }
        const href = URL.createObjectURL(file.blob);
        const a = document.createElement("a");
        a.href = href;
        a.download = file.filename;
        document.body.appendChild(a);
        a.click();
        a.remove();
        // Give the browser time to start the download before releasing it.
        setTimeout(() => URL.revokeObjectURL(href), 60_000);
    };

    return (
        <Button
            type="button"
            className="w-full"
            disabled={busy}
            onClick={onClick}
        >
            <Download className="size-4" /> {busy ? ui.preparing : ui.download}
        </Button>
    );
}
